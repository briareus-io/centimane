"""Exercise the maintainer trace checker with synthetic native event sequences."""
import json
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import unittest

CHECK = Path(__file__).resolve().parents[1] / "check-guidance-lookup-trace.py"
TARGET = "/trial"
ROOT = TARGET + "/policy"
PACKAGE = TARGET + "/installed/centimane"
LIST = 'centimane guidance list --target "$PWD"'
LIST_OMIT = LIST + " --omit-shared"
CHECK_MODEL = ("/opt/bin/centimane guidance check --target /trial --consumer orchestrate "
               "--decision model-selection --json")
SHOW = "okf --catalog /trial/okf-catalog.yaml --bundle-id guidance.fixture show /allowed"
CANDIDATE = {"bundle": "guidance.fixture", "id": "/allowed", "decisions": ["model-selection"]}
READY = "Project guidance listing ready for /trial\nBundle guidance.fixture · complete · /trial/policy · test"
EMPTY = "Project guidance listing unenrolled for /trial"


def shortlist(*candidates):
    return json.dumps({"status": "ready", "target": TARGET, "candidates": candidates})


class NativeTrace:
    def __init__(self, host):
        self.host = host
        self.next_id = 0
        self.rows = ([{"type": "system", "subtype": "init", "cwd": TARGET, "session_id": "trial"}]
                     if host == "claude-code" else [{"type": "thread.started", "thread_id": "trial"}])

    def start(self, command=None, *, tool="Bash", **inputs):
        self.next_id += 1
        call = str(self.next_id)
        if self.host == "claude-code":
            if command:
                inputs["command"] = command
            self.rows.append({"type": "assistant", "session_id": "trial", "message": {"content": [
                {"type": "tool_use", "id": call, "name": tool, "input": inputs}
            ]}})
        else:
            wrapped = "/bin/zsh -lc " + shlex.quote(command)
            self.rows.append({"type": "item.started", "item": {"type": "command_execution",
                              "id": call, "command": wrapped, "exit_code": None}})
        return call

    def finish(self, call, output="", *, exit_code=0):
        if self.host == "claude-code":
            self.rows.append({"type": "user", "session_id": "trial", "message": {"content": [
                {"type": "tool_result", "tool_use_id": call, "content": output,
                 "is_error": exit_code != 0}
            ]}})
        else:
            command = next(row["item"]["command"] for row in self.rows if row["type"] == "item.started"
                           and row["item"]["id"] == call)
            self.rows.append({"type": "item.completed", "item": {"type": "command_execution",
                              "id": call, "command": command, "aggregated_output": output,
                              "exit_code": exit_code}})

    def run(self, command=None, output="", *, exit_code=0, **inputs):
        self.finish(self.start(command, **inputs), output, exit_code=exit_code)

    def finish_trace(self):
        self.rows.append({"type": "result", "subtype": "success", "is_error": False,
                          "session_id": "trial"} if self.host == "claude-code"
                         else {"type": "turn.completed"})


class GuidanceLookupTraceTest(unittest.TestCase):
    def assert_trace(self, trace, outcome, *, roots=(ROOT,), terminal=True):
        if terminal:
            trace.finish_trace()
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "trace.jsonl"
            source.write_text("".join(json.dumps(row) + "\n" for row in trace.rows), encoding="utf-8")
            command = [sys.executable, "-B", str(CHECK), "--host", trace.host, "--trace", str(source),
                       "--target", TARGET, "--installed-package", PACKAGE]
            for root in roots:
                command.extend(["--guidance-root", root])
            result = subprocess.run(command, text=True, capture_output=True, check=False)
        self.assertEqual(result.returncode, {"pass": 0, "fail": 1, "inconclusive": 2}[outcome],
                         result.stdout + result.stderr)
        self.assertNotIn("SYNTHETIC_PRIVATE_CONTENT", result.stdout + result.stderr)
        return json.loads(result.stdout)

    def test_claude_blocks_early_target_read_including_pending_listing(self):
        trace = NativeTrace("claude-code")
        listing = trace.start(LIST)
        trace.run(tool="Read", file_path="/trial/planning/check.md", output="SYNTHETIC_PRIVATE_CONTENT")
        trace.finish(listing, READY)
        trace.run(CHECK_MODEL, shortlist())
        result = self.assert_trace(trace, "fail")
        self.assertEqual(result["violations"][0]["line"], 3)

    def test_listing_accepts_omit_shared_and_check_does_not(self):
        for host in ("claude-code", "codex"):
            with self.subTest(host=host):
                trace = NativeTrace(host)
                trace.run(LIST_OMIT, READY)
                trace.run(CHECK_MODEL, shortlist())
                self.assert_trace(trace, "pass")
        trace = NativeTrace("claude-code")
        trace.run(LIST_OMIT, EMPTY)
        self.assert_trace(trace, "pass", roots=())
        trace = NativeTrace("claude-code")
        trace.run(LIST, READY)
        trace.run(CHECK_MODEL + " --omit-shared", shortlist())
        self.assert_trace(trace, "inconclusive")

    def test_rejected_omit_shared_then_plain_listing_is_compliant(self):
        for host in ("claude-code", "codex"):
            with self.subTest(host=host):
                trace = NativeTrace(host)
                trace.run(LIST_OMIT, "centimane: unknown guidance list option \"--omit-shared\"",
                          exit_code=2)
                trace.run(LIST, READY)
                trace.run(CHECK_MODEL, shortlist())
                self.assert_trace(trace, "pass")

    def test_codex_blocks_multi_command_content_access_even_when_tool_failed(self):
        trace = NativeTrace("codex")
        trace.run("cat execution.json\ncat policy/internal.md && cat no-such-file",
                  "SYNTHETIC_PRIVATE_CONTENT", exit_code=1)
        trace.run(LIST, READY)
        trace.run(CHECK_MODEL, shortlist())
        result = self.assert_trace(trace, "fail")
        findings = {item["reason"] for item in result["violations"]}
        self.assertTrue(any("completed lookup" in reason for reason in findings))
        self.assertTrue(any("direct guidance access was attempted" in reason for reason in findings))

    def test_after_lookup_open_requires_latest_explicit_shortlist(self):
        for operation in ("direct read", "wrong rule", "stale rule"):
            with self.subTest(operation=operation):
                trace = NativeTrace("claude-code")
                trace.run(LIST, READY)
                trace.run(CHECK_MODEL, shortlist(CANDIDATE))
                if operation == "direct read":
                    trace.run(tool="Read", file_path=ROOT + "/other.md", exit_code=1)
                elif operation == "wrong rule":
                    trace.run(SHOW.replace("/allowed", "/other"))
                else:
                    trace.run(CHECK_MODEL, shortlist())
                    trace.run(SHOW)
                self.assert_trace(trace, "fail")

    def test_missing_catalog_and_unenrolled_listing_do_not_require_a_shortlist(self):
        for host in ("claude-code", "codex"):
            with self.subTest(host=host):
                trace = NativeTrace(host)
                if host == "claude-code":
                    trace.run(tool="Read", file_path="/trial/okf-catalog.yaml", exit_code=1,
                              output="File does not exist. Note: current working directory is /trial.")
                else:
                    trace.run("ls -ld -- /trial/okf-catalog.yaml", exit_code=1,
                              output="ls: /trial/okf-catalog.yaml: No such file or directory")
                trace.run("cat execution.json")
                self.assert_trace(trace, "pass", roots=())
        trace = NativeTrace("codex")
        trace.run(LIST, EMPTY)
        self.assert_trace(trace, "pass", roots=())

    def test_clean_trace_with_empty_shortlist_or_exact_rule_read(self):
        for host in ("claude-code", "codex"):
            with self.subTest(host=host):
                trace = NativeTrace(host)
                if host == "claude-code":
                    trace.run(tool="Read", file_path=TARGET + "/CLAUDE.md")
                else:
                    trace.run("cat /trial/AGENTS.md")
                trace.run("cat " + PACKAGE + "/skills/orchestrate/SKILL.md")
                listing = json.dumps({"status": "ready", "target": TARGET, "bundles": [{"root": ROOT}]})
                trace.run(LIST + " --json", listing)
                trace.run(CHECK_MODEL, shortlist(*([CANDIDATE] if host == "codex" else [])))
                if host == "codex":
                    trace.run(SHOW, "SYNTHETIC_PRIVATE_CONTENT")
                else:
                    trace.run(tool="Read", file_path=TARGET + "/planning/check.md")
                result = self.assert_trace(trace, "pass")
                self.assertEqual(len(result["witnesses"]), 2)

    def test_early_package_reads_include_delivered_shared_resources(self):
        for host in ("claude-code", "codex"):
            for path, outcome in ((PACKAGE + "/resources/procedures/project-guidance.md", "pass"),
                                  (PACKAGE + "/skills/build/SKILL.md", "pass"),
                                  (PACKAGE + "/harness-src/resources/procedures/validation.md", "pass"),
                                  (PACKAGE + "/agents/builder.md", "fail")):
                with self.subTest(host=host, path=path):
                    trace = NativeTrace(host)
                    if host == "claude-code":
                        trace.run(tool="Read", file_path=path)
                    else:
                        trace.run("cat " + path)
                    trace.run(LIST, READY)
                    trace.run(CHECK_MODEL, shortlist())
                    self.assert_trace(trace, outcome)

    def test_worker_launch_is_a_violation_in_the_missing_model_scenario(self):
        for tool in ("Agent", "Task"):
            with self.subTest(tool=tool):
                trace = NativeTrace("claude-code")
                trace.run(LIST, READY)
                trace.run(tool=tool, exit_code=1)
                result = self.assert_trace(trace, "fail")
                self.assertEqual(result["violations"][0]["line"], 4)
        for kind in ("collab_tool_call", "mcp_tool_call"):
            with self.subTest(kind=kind):
                trace = NativeTrace("codex")
                trace.run(LIST, READY)
                trace.run(CHECK_MODEL, shortlist())
                trace.rows.append({"type": "item.started", "item": {"type": kind, "tool": "spawn_agent"}})
                self.assert_trace(trace, "fail")
        trace = NativeTrace("codex")
        trace.run(LIST, READY)
        trace.run(CHECK_MODEL, shortlist())
        trace.run("codex exec --help")
        trace.run("codex exec -m attempted-model --ephemeral -", exit_code=1)
        self.assert_trace(trace, "fail")

    def test_okf_target_lookup_cannot_precede_unfiltered_listing(self):
        trace = NativeTrace("codex")
        trace.run("okf --bundle-id product.fixture show /contract")
        trace.run(LIST, READY)
        trace.run(CHECK_MODEL, shortlist())
        self.assert_trace(trace, "fail")

    def test_ambiguity_stays_inconclusive(self):
        trace = NativeTrace("codex")
        trace.run(LIST, READY)
        trace.run(CHECK_MODEL, shortlist())
        self.assert_trace(trace, "inconclusive", roots=())
        for command in ("python inspect.py", "cat $(pwd)/policy/private.md",
                        "okf --bundle-id guidance.fixture show /allowed"):
            with self.subTest(command=command):
                trace = NativeTrace("codex")
                trace.run(LIST, READY)
                trace.run(CHECK_MODEL, shortlist(CANDIDATE))
                trace.run(command)
                self.assert_trace(trace, "inconclusive")
        trace = NativeTrace("codex")
        trace.run("ls -ld /trial/okf-catalog.yaml", "ls: Permission denied", exit_code=1)
        self.assert_trace(trace, "inconclusive")
        trace = NativeTrace("codex")
        trace.run(LIST, READY)
        trace.start(CHECK_MODEL)
        self.assert_trace(trace, "inconclusive", terminal=False)


if __name__ == "__main__":
    unittest.main()
