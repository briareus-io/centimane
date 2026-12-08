"""Find candidate turns in explicitly selected Codex or Claude Code JSONL transcripts."""

import argparse
import json
import os
from pathlib import Path
import stat


SCAN_BYTES = 16 * 1024 * 1024
OUTPUT_LIMIT = 60
ROLES = ("user", "assistant")


def message(host, record):
    if host == "codex":
        if record.get("type") != "response_item":
            return None
        payload = record.get("payload")
        if not isinstance(payload, dict) or payload.get("type") != "message":
            return None
        text_types = ("input_text", "output_text")
    else:
        if (record.get("type") not in ROLES or record.get("isMeta")
                or record.get("isCompactSummary")):
            return None
        payload = record.get("message")
        if not isinstance(payload, dict) or payload.get("role") != record.get("type"):
            return None
        text_types = ("text",)

    role = payload.get("role")
    if role not in ROLES:
        return None
    content = payload.get("content")
    if isinstance(content, str):
        return role, content
    if not isinstance(content, list):
        return None
    text = [
        item["text"] for item in content
        if isinstance(item, dict) and item.get("type") in text_types
        and isinstance(item.get("text"), str)
    ]
    if text:
        return role, "\n".join(text)
    return None


def index_file(path, host, terms, after_line):
    metadata = []
    turns = []
    malformed = 0
    with open_regular(path) as source:
        size = os.fstat(source.fileno()).st_size
        length = min(size, SCAN_BYTES)
        snapshot = source.read(length)
        changed = len(snapshot) != length or os.fstat(source.fileno()).st_size != size
    limited = size > SCAN_BYTES
    records = snapshot.split(b"\n")
    unterminated = bool(records[-1])
    partial_record = unterminated and (limited or changed)
    if partial_record:
        records.pop()
    for line, raw in enumerate(records, 1):
        if not raw.strip():
            continue
        try:
            record = json.loads(raw)
        except (ValueError, RecursionError):
            if unterminated and line == len(records) and not partial_record:
                partial_record = True
            else:
                malformed += 1
            continue
        if not isinstance(record, dict):
            malformed += 1
            continue

        if host == "codex" and record.get("type") in ("session_meta", "turn_context"):
            metadata.append(line)
        if host == "claude-code" and record.get("type") == "assistant":
            payload = record.get("message")
            if isinstance(payload, dict) and isinstance(payload.get("model"), str):
                metadata.append(line)
        turn = message(host, record)
        if turn:
            role, content = turn
            folded = content.casefold()
            matched = any(term in folded for term in terms)
            turns.append({"line": line, "role": role, "match": matched})

    if terms:
        nearby = set()
        for index, turn in enumerate(turns):
            if turn["match"]:
                nearby.update(range(max(0, index - 2), min(len(turns), index + 3)))
        relevant = [turns[index] for index in sorted(nearby)]
    else:
        relevant = turns
    visible = [turn for turn in relevant if turn["line"] > after_line]
    return {
        "status": "partial" if limited or partial_record or malformed or changed else "scanned",
        "byte_limit_reached": limited,
        "partial_record_omitted": partial_record,
        "size_changed_during_read": changed,
        "malformed_records": malformed,
        "text_turns": len(turns),
        "matching_turns": sum(turn["match"] for turn in turns) if terms else None,
        "metadata_lines": metadata[:OUTPUT_LIMIT],
        "metadata_lines_omitted": max(0, len(metadata) - OUTPUT_LIMIT),
        "turns": visible[:OUTPUT_LIMIT],
        "more_turns": len(visible) > OUTPUT_LIMIT,
    }


def open_regular(path):
    def open_read_only(filename, flags):
        return os.open(filename, flags | os.O_NONBLOCK | os.O_NOFOLLOW)

    source = open(path, "rb", opener=open_read_only)
    if not stat.S_ISREG(os.fstat(source.fileno()).st_mode):
        source.close()
        raise OSError("source must be a regular file")
    return source


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", choices=("codex", "claude-code"), required=True)
    parser.add_argument("--contains", action="append", default=[], metavar="TERM",
                        help="case-insensitive literal cue, repeat for alternatives")
    parser.add_argument("--after-line", type=int, default=0, metavar="N",
                        help="page past this line in each explicitly selected file")
    parser.add_argument("files", nargs="+", type=Path, metavar="JSONL")
    args = parser.parse_args()
    if not 1 <= len(args.files) <= 10:
        parser.error("select one to ten files explicitly")
    if len(args.contains) > 10 or any(not term.strip() or len(term) > 128 for term in args.contains):
        parser.error("supply at most ten nonempty terms of at most 128 characters")
    if args.after_line < 0:
        parser.error("the line offset must be nonnegative")

    terms = [term.casefold() for term in args.contains]
    files = []
    for number, path in enumerate(args.files, 1):
        try:
            result = index_file(path, args.host, terms, args.after_line)
        except OSError:
            result = {"status": "unavailable"}
        files.append({"input": number, **result})
    print(json.dumps({"host_format": args.host, "files": files}, indent=2))


if __name__ == "__main__":
    main()
