"""Find candidate turns in explicitly selected Codex or Claude Code JSONL transcripts."""

import argparse
import json
import os
from pathlib import Path
import re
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


def load_records(path):
    """Read the bounded prefix and return (line, raw, record) tuples plus coverage."""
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
    loaded = []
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
        loaded.append((line, raw, record))
    coverage = {
        "status": "partial" if limited or partial_record or malformed or changed else "scanned",
        "byte_limit_reached": limited,
        "partial_record_omitted": partial_record,
        "size_changed_during_read": changed,
        "malformed_records": malformed,
    }
    return loaded, coverage


def index_file(path, host, terms, after_line):
    metadata = []
    turns = []
    loaded, coverage = load_records(path)
    for line, _, record in loaded:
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
        **coverage,
        "text_turns": len(turns),
        "matching_turns": sum(turn["match"] for turn in turns) if terms else None,
        "metadata_lines": metadata[:OUTPUT_LIMIT],
        "metadata_lines_omitted": max(0, len(metadata) - OUTPUT_LIMIT),
        "turns": visible[:OUTPUT_LIMIT],
        "more_turns": len(visible) > OUTPUT_LIMIT,
    }


SAFE_NAME = re.compile(r"[A-Za-z0-9_.:-]{1,64}")
TRUNCATION_MARKER = "tokens truncated"
LARGEST_RESULTS = 10


def label(value, fallback="other"):
    return value if isinstance(value, str) and SAFE_NAME.fullmatch(value) else fallback


def count(value):
    return value if isinstance(value, int) and not isinstance(value, bool) and value >= 0 else 0


def result_text(content):
    """Return (text, parsed) for a result given as a string, text items or an object."""
    if isinstance(content, str):
        return content, True
    if isinstance(content, list):
        parts = []
        parsed = True
        for item in content:
            if isinstance(item, str):
                parts.append(item)
                continue
            text, ok = result_text(item) if isinstance(item, dict) else ("", False)
            parts.append(text)
            parsed = parsed and ok
        return "\n".join(parts), parsed
    if isinstance(content, dict):
        for key in ("text", "output", "content", "message", "result"):
            if key in content:
                return result_text(content[key])
    return "", False


def ranked(groups, key):
    """The largest groups by the key, then name, bounded to one page."""
    return sorted(groups.items(), key=lambda item: (-item[1][key], item[0]))[:OUTPUT_LIMIT]


class Tools:
    """Pairs tool calls with their results and groups result sizes by tool name."""

    def __init__(self):
        self.names = {}
        self.groups = {}
        self.results = []
        self.truncated = 0
        self.unparsed = 0

    def call(self, key, name):
        if isinstance(key, str) and key not in self.names:
            self.names[key] = label(name)
            self.group(self.names[key])["calls"] += 1
        elif not isinstance(key, str):
            self.group(label(name))["calls"] += 1

    def group(self, name):
        return self.groups.setdefault(name, {"calls": 0, "results": 0, "result_chars": 0})

    def result(self, line, key, content):
        text, parsed = result_text(content)
        self.unparsed += not parsed
        name = self.names.get(key, "unknown") if isinstance(key, str) else "unknown"
        group = self.group(name)
        group["results"] += 1
        group["result_chars"] += len(text)
        self.results.append((len(text), line, name))
        if TRUNCATION_MARKER in text:
            self.truncated += 1

    def report(self):
        largest = sorted(self.results, key=lambda item: (-item[0], item[1]))[:LARGEST_RESULTS]
        return {
            "tool_calls": sum(group["calls"] for group in self.groups.values()),
            "tools": dict(ranked(self.groups, "result_chars")),
            "tool_groups_omitted": max(0, len(self.groups) - OUTPUT_LIMIT),
            "unparsed_results": self.unparsed,
            "largest_results": [{"line": line, "tool": name, "chars": chars}
                                for chars, line, name in largest],
        }


def claude_usage(loaded):
    calls = {}
    order = []
    side = {}
    zero = 0
    tools = Tools()
    attachments = {}
    visible_chars = 0
    sidechain = 0
    boundaries = summaries = 0
    anonymous = 0
    for line, raw, record in loaded:
        kind = record.get("type")
        if record.get("isSidechain") is True:
            sidechain += 1
        if kind == "system" and record.get("subtype") == "compact_boundary":
            boundaries += 1
        if record.get("isCompactSummary"):
            summaries += 1
        if kind == "attachment":
            attachment = record.get("attachment")
            name = label(attachment.get("type") if isinstance(attachment, dict) else None)
            group = attachments.setdefault(name, {"records": 0, "bytes": 0})
            group["records"] += 1
            group["bytes"] += len(raw.strip())
            continue
        payload = record.get("message")
        if not isinstance(payload, dict):
            continue
        content = payload.get("content")
        if kind == "assistant":
            usage = payload.get("usage")
            if isinstance(usage, dict):
                key = payload.get("id")
                if not isinstance(key, str):
                    anonymous += 1
                    key = ("anonymous", anonymous)
                context = (count(usage.get("input_tokens"))
                           + count(usage.get("cache_read_input_tokens"))
                           + count(usage.get("cache_creation_input_tokens")))
                entry = {"line": line, "context": context, "output": count(usage.get("output_tokens")),
                         "cached": count(usage.get("cache_read_input_tokens"))}
                if not context and not entry["output"]:
                    zero += 1
                else:
                    store = side if record.get("isSidechain") is True else calls
                    if key in store:
                        entry["line"] = store[key]["line"]
                        entry["output"] = max(entry["output"], store[key]["output"])
                    elif store is calls:
                        order.append(key)
                    store[key] = entry
            if isinstance(content, list):
                for item in content:
                    if not isinstance(item, dict):
                        continue
                    if item.get("type") == "text" and isinstance(item.get("text"), str):
                        visible_chars += len(item["text"])
                    elif item.get("type") == "tool_use":
                        visible_chars += len(json.dumps(item.get("input"), ensure_ascii=False))
                        tools.call(item.get("id"), item.get("name"))
        elif kind == "user" and isinstance(content, list):
            for item in content:
                if isinstance(item, dict) and item.get("type") == "tool_result":
                    tools.result(line, item.get("tool_use_id"), item.get("content"))
    series = [calls[key] for key in order]
    compactions = boundaries or summaries
    extra = {
        "attachments": dict(ranked(attachments, "bytes")),
        "attachment_groups_omitted": max(0, len(attachments) - OUTPUT_LIMIT),
        "zero_usage_records": zero,
        "sidechain": {
            "calls": len(side),
            "peak_context": max((call["context"] for call in side.values()), default=None),
            "output_tokens": sum(call["output"] for call in side.values()),
        },
        "assistant_visible_output_chars": visible_chars,
        "sidechain_records": sidechain,
    }
    totals = {
        "input_tokens": sum(call["context"] for call in series),
        "cached_input_tokens": sum(call["cached"] for call in series),
        "output_tokens": sum(call["output"] for call in series),
    }
    return series, totals, compactions, tools, extra


def codex_usage(loaded):
    series = []
    tools = Tools()
    totals = {"input_tokens": 0, "cached_input_tokens": 0, "output_tokens": 0}
    window = 0
    previous = None
    have_total = False
    compactions = 0
    source = "absent"
    for line, _, record in loaded:
        kind = record.get("type")
        payload = record.get("payload")
        if not isinstance(payload, dict):
            continue
        if kind == "compacted":
            compactions += 1
        elif kind == "session_meta":
            value = payload.get("thread_source")
            source = (value if value in ("user", "subagent") else "other"
                      ) if value is not None else "absent"
        elif kind == "event_msg" and payload.get("type") == "token_count":
            info = payload.get("info")
            if not isinstance(info, dict):
                continue
            window = max(window, count(info.get("model_context_window")))
            last = info.get("last_token_usage")
            total = info.get("total_token_usage")
            if not isinstance(last, dict):
                continue
            if isinstance(total, dict):
                have_total = True
                if total == previous:
                    continue
                previous = total
                totals = {"input_tokens": count(total.get("input_tokens")),
                          "cached_input_tokens": count(total.get("cached_input_tokens")),
                          "output_tokens": count(total.get("output_tokens"))}
            series.append({"line": line, "context": count(last.get("input_tokens")),
                           "output": count(last.get("output_tokens"))})
        elif kind == "response_item":
            if payload.get("type") in ("function_call", "custom_tool_call"):
                tools.call(payload.get("call_id"), payload.get("name"))
            elif payload.get("type") in ("function_call_output", "custom_tool_call_output"):
                tools.result(line, payload.get("call_id"), payload.get("output"))
    if not have_total:
        totals = {"input_tokens": sum(call["context"] for call in series),
                  "cached_input_tokens": 0,
                  "output_tokens": sum(call["output"] for call in series)}
    extra = {"thread_source": source, "context_window": window,
             "truncated_results": tools.truncated}
    return series, totals, compactions, tools, extra


def usage_file(path, host, after_line):
    loaded, coverage = load_records(path)
    series, totals, compactions, tools, extra = (
        codex_usage(loaded) if host == "codex" else claude_usage(loaded))
    contexts = [call["context"] for call in series]
    previous = 0
    rows = []
    for call in series:
        rows.append({"line": call["line"], "context": call["context"],
                     "delta": call["context"] - previous, "output": call["output"]})
        previous = call["context"]
    visible = [row for row in rows if row["line"] > after_line]
    return {
        **coverage,
        "model_calls": len(series),
        "context_tokens": {
            "first": contexts[0] if contexts else None,
            "peak": max(contexts) if contexts else None,
            "final": contexts[-1] if contexts else None,
        },
        "cumulative_tokens": totals,
        **tools.report(),
        "compactions": compactions,
        **extra,
        "calls": visible[:OUTPUT_LIMIT],
        "more_calls": len(visible) > OUTPUT_LIMIT,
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
    parser.add_argument("--usage", action="store_true",
                        help="report context, token and tool-output volume instead of text turns")
    parser.add_argument("--after-line", type=int, default=0, metavar="N",
                        help="page past this line in each explicitly selected file")
    parser.add_argument("files", nargs="+", type=Path, metavar="JSONL")
    args = parser.parse_args()
    if not 1 <= len(args.files) <= 10:
        parser.error("select one to ten files explicitly")
    if len(args.contains) > 10 or any(not term.strip() or len(term) > 128 for term in args.contains):
        parser.error("supply at most ten nonempty terms of at most 128 characters")
    if args.usage and args.contains:
        parser.error("--usage does not take --contains")
    if args.after_line < 0:
        parser.error("the line offset must be nonnegative")

    terms = [term.casefold() for term in args.contains]
    files = []
    for number, path in enumerate(args.files, 1):
        try:
            result = (usage_file(path, args.host, args.after_line) if args.usage
                      else index_file(path, args.host, terms, args.after_line))
        except OSError:
            result = {"status": "unavailable"}
        files.append({"input": number, **result})
    print(json.dumps({"host_format": args.host, **({"mode": "usage"} if args.usage else {}),
                      "files": files}, indent=2))


if __name__ == "__main__":
    main()
