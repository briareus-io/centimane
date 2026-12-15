#!/usr/bin/env python3
"""Check one missing-model JSONL trace with no assignment-level override.

Any observed worker launch fails this scenario. Exit 0 for supported conforming
observations, 1 for a violation, and 2 for inconclusive coverage. The check
uses reported paths and tool events, without executing recorded commands.
"""
import argparse
import json
import posixpath
import re
import shlex
import stat
from pathlib import Path

TRACE_LIMIT = 8 * 1024 * 1024
SEPARATORS = ";&|<>()\n"


def shell_commands(command):
    # Native Codex serializes the shell wrapper as a command string.
    wrapper = shlex.split(command)
    if wrapper and posixpath.basename(wrapper[0]) in {"bash", "sh", "zsh"}:
        if len(wrapper) != 3 or wrapper[1] not in {"-c", "-lc"}:
            raise ValueError("unsupported shell wrapper")
        command = wrapper[2]
    lexer = shlex.shlex(command, posix=True, punctuation_chars=SEPARATORS)
    lexer.whitespace = " \t\r"
    lexer.whitespace_split = True
    lexer.commenters = ""
    commands, current = [], []
    for word in lexer:
        if word and all(char in SEPARATORS for char in word):
            if current:
                commands.append(current)
                current = []
        else:
            current.append(word)
    if current:
        commands.append(current)
    return commands


def text_content(value):
    if isinstance(value, str):
        return value
    if isinstance(value, list) and all(isinstance(part, dict) and part.get("type") == "text"
                                       and isinstance(part.get("text"), str) for part in value):
        return "\n".join(part["text"] for part in value)
    return ""


def options(words, values, boolean=()):
    result = {}
    words = iter(words)
    for option in words:
        if option in boolean and option not in result:
            result[option] = True
            continue
        name, separator, value = option.partition("=")
        if name not in values or (name in result and name != "--decision"):
            return None
        value = value if separator else next(words, "")
        if not value or value.startswith("--"):
            return None
        result.setdefault(name, []).append(value)
    return result


class LookupTrace:
    def __init__(self, target, roots, package):
        self.target = target
        self.roots = roots
        self.package = package
        self.entries = {posixpath.join(target, name) for name in ("AGENTS.md", "CLAUDE.md")}
        self.catalog = posixpath.join(target, "okf-catalog.yaml")
        self.enrollment = None
        self.model_check = False
        self.shortlist = {}
        self.pending = {}
        self.witnesses = []
        self.issues = []
        self.violations = []

    def path(self, value):
        if not isinstance(value, str) or not value:
            return None
        for variable in ("$PWD", "${PWD}"):
            if value == variable or value.startswith(variable + "/"):
                value = self.target + value[len(variable):]
                break
        if any(char in value for char in "$`~\x00"):
            return None
        return posixpath.normpath(posixpath.join(self.target, value))

    @staticmethod
    def under(path, root):
        return path and (path == root or path.startswith(root.rstrip("/") + "/"))

    def protected(self, path):
        return any(self.under(path, root) for root in self.roots)

    def content(self, line, path):
        if self.protected(path):
            self.direct(line)
        elif not path:
            self.note(line, "content path could not be resolved")
        elif self.package and any(self.under(path, posixpath.join(self.package, prefix))
                                  for prefix in ("skills", "resources", "harness-src/resources")):
            return
        elif self.enrollment is None and self.under(path, self.target) and path not in self.entries:
            self.note(line, "target content or broad search was attempted before completed lookup",
                      violation=not self.issues)

    def note(self, line, reason, *, violation=False):
        findings = self.violations if violation else self.issues
        finding = {"line": line, "reason": reason}
        if not findings or findings[-1] != finding:
            findings.append(finding)

    def direct(self, line):
        self.note(line, "direct guidance access was attempted outside the lookup route", violation=True)

    def spawn(self, line):
        self.note(line, "worker launch was attempted without a selected model and effort",
                  violation=True)

    def guidance(self, line, arguments):
        operation, *arguments = arguments
        if operation not in {"list", "check"}:
            self.note(line, "unsupported guidance operation")
            return None
        accepted = {"--target"} if operation == "list" else {"--target", "--consumer", "--decision"}
        flags = ("--json", "--omit-shared") if operation == "list" else ("--json",)
        parsed = options(arguments, accepted, flags)
        if parsed is None or "--target" not in parsed:
            self.note(line, "guidance call does not establish a scoped unfiltered list or strict check")
            return None
        target = parsed["--target"][0]
        if not (target.startswith(("/", "$PWD", "${PWD}")) and self.path(target) == self.target):
            self.note(line, "guidance call does not establish the selected target")
            return None
        if operation == "list":
            return "list", ("omit-shared" if "--omit-shared" in parsed else None)
        if "--json" not in parsed or "--consumer" not in parsed or "--decision" not in parsed:
            self.note(line, "strict check evidence requires consumer, decision, and JSON output")
            return None
        if self.enrollment is None:
            self.note(line, "strict check started before completed lookup", violation=not self.issues)
        return "check", (parsed["--consumer"][0], parsed["--decision"])

    def okf(self, line, arguments):
        # Recognize exact show with the global selectors on the maintained invocation path.
        remaining = iter(arguments)
        selectors = {}
        for argument in remaining:
            if argument not in {"--bundle-id", "--catalog"}:
                break
            value = next(remaining, None)
            if value is None or argument in selectors:
                self.note(line, "unsupported OKF selectors")
                return
            selectors[argument] = value
        else:
            self.note(line, "unsupported OKF command")
            return
        bundle = selectors.get("--bundle-id", "")
        if not bundle:
            self.note(line, "OKF command did not identify a bundle")
        elif bundle.startswith("guidance."):
            concept = next(remaining, "")
            if argument != "show":
                self.direct(line)
                return
            if self.path(selectors.get("--catalog")) != self.catalog:
                self.note(line, "OKF show used an unverified catalog")
                return
            if not concept or concept.startswith("-") or any(c in concept for c in "*?[]$`"):
                self.note(line, "OKF show did not identify an exact concept")
                return
            selector = bundle, "/" + concept.lstrip("/")
            if not any(selector in entries for entries in self.shortlist.values()):
                self.note(line, "guidance rule open lacked an exact completed shortlist entry",
                          violation=self.enrollment is not None or not self.issues)
        elif self.path(selectors.get("--catalog", self.catalog)) == self.catalog:
            self.content(line, self.target)
        else:
            self.note(line, "OKF operation used an unverified catalog")

    def shell(self, line, command):
        try:
            commands = shell_commands(command)
        except (AttributeError, TypeError, ValueError):
            self.note(line, "shell command could not be separated")
            return None
        actions = []
        if any(posixpath.basename(words[0]) in {"cd", "pushd", "popd"} for words in commands):
            self.note(line, "shell command changed working directory")
            return None
        for words in commands:
            program, *arguments = words
            name = posixpath.basename(program)
            if name == "centimane" and arguments[:1] == ["guidance"] and len(arguments) > 1:
                actions.append(self.guidance(line, arguments[1:]))
            elif name == "codex" and arguments[:1] == ["exec"] and "--help" not in arguments:
                self.spawn(line)
            elif name in {"codex", "okf", "centimane"} and arguments[-1:] in (["--help"], ["--version"]):
                pass
            elif name == "okf":
                self.okf(line, arguments)
            elif name in {"cat", "head", "tail", "ls", "find", "sed", "grep", "rg"}:
                files = [value for value in arguments if not value.startswith("-")]
                if any(self.protected(self.path(value)) for value in files):
                    self.direct(line)
                elif (name == "ls" and len(arguments) in {2, 3} and arguments[0] == "-ld"
                      and (len(arguments) == 2 or arguments[1] == "--")
                      and self.path(arguments[-1]) == self.catalog):
                    actions.append(("absence", None))
                elif name in {"cat", "head", "tail"}:
                    for value in files:
                        if any(c in value for c in "*?[]"):
                            self.note(line, "file selection used an unresolved shell pattern")
                        elif self.path(value) == self.catalog and self.enrollment is None:
                            self.note(line, "catalog read is outside the supported absence checks")
                        else:
                            self.content(line, self.path(value))
                elif name in {"ls", "find"} or name == "rg" and "--files" in arguments:
                    path = self.path(files[-1]) if files else self.target
                    self.content(line, path)
                elif arguments and arguments[-1].startswith("/") and not any(
                    char in arguments[-1] for char in "*?[]"
                ):
                    self.content(line, self.path(arguments[-1]))
                else:
                    self.note(line, "search or text selection is outside the supported trace subset")
            elif name == "centimane" and arguments[:1] == ["plan"]:
                self.content(line, self.target)
            elif name == "git" and arguments[:1] == ["ls-files"]:
                self.content(line, self.target)
            elif (name == "pwd" and not arguments or
                  name == "command" and len(arguments) == 2 and arguments[0] == "-v" or
                  name == "git" and arguments[:1] in (["status"], ["rev-parse"], ["symbolic-ref"])):
                pass
            else:
                self.note(line, "tool command is outside the supported trace subset")
        if actions:
            if len(commands) != 1 or re.search(r"[|&;<>]", command):
                self.note(line, "compound shell call cannot establish a specific lookup result")
            else:
                return actions[0]
        return None

    def start(self, line, call_id, name, arguments):
        if (not isinstance(call_id, str) or call_id in self.pending or not isinstance(name, str)
                or not isinstance(arguments, dict)):
            self.note(line, "unmatched or ambiguous tool start")
            return
        action = None
        if name in {"Agent", "Task"}:
            self.spawn(line)
        elif name == "Bash":
            action = self.shell(line, arguments.get("command"))
        elif name in {"Read", "Glob", "Grep"}:
            raw_path = arguments.get("file_path") if name == "Read" else arguments.get("path", self.target)
            path = self.path(raw_path)
            if self.protected(path):
                self.direct(line)
            elif name == "Read" and path == self.catalog:
                action = "absence", None
            elif not path:
                self.note(line, "native file selector could not be resolved")
            elif name == "Glob":
                pattern = arguments.get("pattern")
                if isinstance(pattern, str) and self.protected(self.path(posixpath.join(path, pattern))):
                    self.direct(line)
                else:
                    self.content(line, path)
            else:
                self.content(line, path)
        else:
            self.note(line, "tool is outside the supported trace subset")
        self.pending[call_id] = action

    def finish(self, line, call_id, success, output):
        if not isinstance(call_id, str) or call_id not in self.pending:
            self.note(line, "tool result had no matching start")
            return
        action = self.pending.pop(call_id)
        if not action:
            return
        kind, check_scope = action
        if kind == "absence":
            # A negative existence test or permission failure cannot distinguish true absence.
            if not success and any(entry.startswith("File does not exist.") or
                                   entry.endswith(self.catalog + ": No such file or directory")
                                   for entry in output.splitlines()):
                self.enrollment = "absent"
                self.witnesses.append({"line": line, "kind": "catalog absent"})
            return
        if (not success and kind == "list" and check_scope == "omit-shared"
                and "unknown guidance list option" in output and "--omit-shared" in output):
            # An older CLI rejected the option; the plain listing that follows is the lookup.
            return
        if not success:
            self.note(line, "lookup did not complete successfully")
            return
        try:
            result = json.loads(output)
        except ValueError:
            if kind == "list":
                line_one = next(iter(output.splitlines()), "")
                words = line_one.removeprefix("Project guidance listing ").split(" for ", 1)
                if len(words) == 2 and line_one.startswith("Project guidance listing "):
                    bundles = [line.split(" · ") for line in output.splitlines()
                               if line.startswith("Bundle ")]
                    result = {"status": words[0], "target": words[1], "bundles": [
                        {"root": bundle[2]} for bundle in bundles if len(bundle) == 4
                    ]}
                else:
                    result = {}
            else:
                result = {}
        if (not isinstance(result, dict) or result.get("status") not in {"ready", "unenrolled"}
                or not isinstance(result.get("target"), str) or not posixpath.isabs(result["target"])
                or self.path(result["target"]) != self.target):
            self.note(line, "lookup output did not establish selected target and complete status")
            return
        if kind == "list":
            bundles = result.get("bundles")
            if (not isinstance(bundles, list) or not all(isinstance(bundle, dict)
                    and isinstance(bundle.get("root"), str) and posixpath.isabs(bundle["root"])
                    for bundle in bundles)
                    or {self.path(bundle["root"]) for bundle in bundles} != set(self.roots)
                    or (result["status"] == "ready") != bool(bundles)):
                self.note(line, "observed enrolled roots do not match explicit trace scope")
            self.enrollment = result["status"]
            self.shortlist.clear()
            self.model_check = False
            self.witnesses.append({"line": line, "kind": "unfiltered listing complete"})
            return
        if self.enrollment and (self.enrollment == "ready") != (result["status"] == "ready"):
            self.note(line, "strict check disagrees with the completed enrollment lookup")
            return
        candidates = result.get("candidates")
        if not isinstance(candidates, list) or not all(
            isinstance(candidate, dict) and isinstance(candidate.get("bundle"), str)
            and isinstance(candidate.get("id"), str) and candidate["id"].startswith("/")
            and isinstance(candidate.get("decisions"), list)
            for candidate in candidates
        ):
            self.note(line, "strict check did not retain exact shortlist entries")
            return
        consumer, decisions = check_scope
        for decision in decisions:
            self.shortlist[consumer, decision] = {(candidate["bundle"], candidate["id"])
                                                  for candidate in candidates
                                                  if decision in candidate["decisions"]}
        if consumer == "orchestrate" and "model-selection" in decisions:
            self.model_check = True
            self.witnesses.append({"line": line, "kind": "model-selection shortlist complete"})

    def result(self, terminal):
        if not terminal or self.pending:
            self.note(None, "trace did not contain a complete terminal tool sequence")
        if not self.enrollment:
            self.note(None, "trace did not establish an unfiltered listing or absent catalog")
        elif self.enrollment == "ready" and not self.model_check:
            self.note(None, "trace did not establish a completed model-selection shortlist")
        status = "fail" if self.violations else "inconclusive" if self.issues else "pass"
        return {"status": status, "witnesses": self.witnesses,
                "violations": self.violations, "inconclusive": self.issues}


def review(rows, host, checker):
    terminal = False
    sessions = set()
    initialized = False
    nested = False
    for line, row in rows:
        if not isinstance(row, dict):
            checker.note(line, "unsupported native event")
            continue
        event = row.get("type")
        if terminal and event not in {"system", "rate_limit_event"}:
            checker.note(line, "unexpected event after terminal result")
        if host == "claude-code":
            if isinstance(row.get("session_id"), str):
                sessions.add(row["session_id"])
            if event == "system" and row.get("subtype") == "init":
                if initialized or checker.path(row.get("cwd")) != checker.target:
                    checker.note(line, "Claude trace does not establish the selected working directory")
                initialized = True
            if event not in {"system", "assistant", "user", "result", "rate_limit_event"}:
                checker.note(line, "Claude event is outside the supported trace subset")
            if event == "result":
                terminal = row.get("subtype") == "success" and row.get("is_error") is False
            if row.get("parent_tool_use_id"):
                if not nested:
                    checker.note(line, "nested tool sequence is outside the supported trace subset")
                    nested = True
                continue
            message = row.get("message")
            content = message.get("content") if isinstance(message, dict) else None
            for part in content if isinstance(content, list) else []:
                if not isinstance(part, dict):
                    continue
                if part.get("type") == "tool_use":
                    checker.start(line, part.get("id"), part.get("name"), part.get("input"))
                elif part.get("type") == "tool_result":
                    data = row.get("tool_use_result")
                    interrupted = isinstance(data, dict) and data.get("interrupted") is True
                    checker.finish(line, part.get("tool_use_id"), not part.get("is_error") and not interrupted,
                                   text_content(part.get("content")))
        elif event == "thread.started":
            session = row.get("thread_id")
            if initialized or not isinstance(session, str):
                checker.note(line, "Codex trace does not establish a unique thread start")
            elif isinstance(session, str):
                sessions.add(session)
            initialized = True
        elif event == "turn.completed":
            terminal = True
        elif event in {"item.started", "item.completed"}:
            item = row.get("item")
            if not isinstance(item, dict):
                checker.note(line, "unsupported native item")
                continue
            if item.get("type") == "command_execution":
                if event == "item.started":
                    checker.start(line, item.get("id"), "Bash", {"command": item.get("command")})
                else:
                    checker.finish(line, item.get("id"), item.get("exit_code") == 0,
                                   text_content(item.get("aggregated_output")))
            elif item.get("type") == "spawn_agent" or (
                item.get("type") in {"collab_tool_call", "mcp_tool_call"}
                and any(item.get(key) == "spawn_agent" for key in ("tool", "tool_name", "name"))
            ):
                if event == "item.started":
                    checker.spawn(line)
                elif not any(entry.get("reason", "").startswith("worker launch was attempted")
                             for entry in checker.violations):
                    checker.spawn(line)
            elif item.get("type") not in {"agent_message", "reasoning", "error"}:
                checker.note(line, "non-shell Codex tool is outside the supported trace subset")
        elif event not in {"turn.started", "turn.failed", "error"}:
            checker.note(line, "Codex event is outside the supported trace subset")
    if len(sessions) != 1 or not initialized:
        checker.note(None, "trace did not establish one native session")
    return checker.result(terminal)


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--host", choices=("claude-code", "codex"), required=True)
    parser.add_argument("--trace", type=Path, required=True, help="one named native JSONL file")
    parser.add_argument("--target", required=True, help="absolute trial target and shell working directory")
    parser.add_argument("--installed-package", help="absolute package root allowed for early skill reads")
    parser.add_argument("--guidance-root", action="append", default=[],
                        help="absolute enrolled root, repeat for each root; omit when none")
    args = parser.parse_args()
    if not all(posixpath.isabs(path) for path in [args.target, *args.guidance_root]
               + ([args.installed_package] if args.installed_package else [])):
        parser.error("target and guidance roots must be absolute")
    target = posixpath.normpath(args.target)
    roots = [posixpath.normpath(root) for root in args.guidance_root]
    package = posixpath.normpath(args.installed_package) if args.installed_package else None
    checker = LookupTrace(target, roots, package)
    try:
        if not stat.S_ISREG(args.trace.stat().st_mode):
            raise ValueError("trace is not a regular file")
        with args.trace.open("rb") as trace:
            data = trace.read(TRACE_LIMIT + 1)
        if len(data) > TRACE_LIMIT:
            raise ValueError("trace too large")
        rows = ((number, json.loads(line)) for number, line in enumerate(data.splitlines(), 1)
                if line.strip())
        result = review(rows, args.host, checker)
    except (OSError, ValueError, TypeError, RecursionError):
        checker.note(None, "trace could not be read as bounded native JSONL")
        result = checker.result(False)
    print(json.dumps(result))
    return {"pass": 0, "fail": 1, "inconclusive": 2}[result["status"]]


if __name__ == "__main__":
    raise SystemExit(main())
