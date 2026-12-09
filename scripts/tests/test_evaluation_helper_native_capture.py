"""Check that the evaluation helper observes native calls whose transcript output is large."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

REPOSITORY = Path(__file__).resolve().parents[2]
EVALUATOR = REPOSITORY / "package/harness-src/resources/session/improvement.py"
CAPTURE_LIMIT = 256 * 1024
EVENT_LIMIT = 8 * 1024 * 1024
OUTPUT_LIMIT = 64 * 1024 * 1024
RUNAWAY_CHUNKS = OUTPUT_LIMIT // (1024 * 1024) + 2

# Shared stub prologue. It logs each call's prompt size and tail. MODE selects a variation:
# "fail" exits 2 after a complete transcript, "huge" makes the terminal event larger than the event
# limit, and "runaway" writes past the output limit and then waits.
PROLOGUE = """
import json
import os
from pathlib import Path
import subprocess
import sys
import time
MODE = {mode!r}
arguments = sys.argv[1:]
"""
LOG_PROMPT = """
prompt = sys.stdin.buffer.read()
with Path({log!r}).open("a", encoding="utf-8") as log:
    log.write(json.dumps({{"argv": arguments, "prompt_bytes": len(prompt),
                          "prompt_tail": prompt[-40:].decode("utf-8", "replace")}}) + "\\n")
text = prompt.decode("utf-8")
if MODE == "runaway":
    chunk = "r" * (1024 * 1024) + "\\n"
    for _ in range({runaway_chunks}):
        sys.stdout.write(chunk)
    sys.stdout.flush()
    time.sleep(60)
if text.startswith("Assess"):
    data = json.loads(text.rsplit("\\n", 1)[1])
    reply = json.dumps({{"judgments": [{{"status": "pass", "evidence": "Observed."}}
                                       for _ in data["criteria"]]}})
else:
    reply = "Fixture observed ] }} [ {{ with brackets."
files = [(str(path), path.read_text(encoding="utf-8"))
         for path in sorted(Path.cwd().rglob("*")) if path.is_file()]
"""

# Claude Code in its transcript-array form: a system event, then for each fixture file an
# assistant tool call and a user tool result holding the file twice, as the native transcript
# does, then one result event.
CLAUDE_STUB = PROLOGUE + LOG_PROMPT + """
events = [{{"type": "system", "subtype": "init", "model": "fixture-model"}}]
for path, content in files:
    events.append({{"type": "assistant", "message": {{"content": [
        {{"type": "tool_use", "name": "Read", "input": {{"file_path": path}}}}]}}}})
    events.append({{"type": "user", "message": {{"content": [
        {{"type": "tool_result", "content": content}}]}},
                    "tool_use_result": {{"file": {{"content": content}}}}}})
events.append({{"type": "rate_limit_event", "status": "allowed"}})
result = {{"type": "result", "subtype": "success", "is_error": MODE == "fail", "result": reply,
          "session_id": "fixture-session", "total_cost_usd": 0.25,
          "modelUsage": {{"fixture-model": {{"costUSD": 0.25}}}}}}
if MODE == "huge":
    result["permission_denials"] = [{{"tool_input": {{"content": "d" * ({event_limit} + 1)}}}}]
events.append(result)
sys.stdout.write(json.dumps(events, ensure_ascii=False, indent=1))
sys.exit(2 if MODE == "fail" else 0)
"""

# Codex. For `sandbox` it simulates the evaluation profile on the probe's public fixture file and
# stands in absent paths for the denied plan, report and assessment directory. `exec` answers like
# `codex exec --json`: for each fixture file a `cat` command whose aggregated output is the file,
# then the final agent message and the completed turn's usage.
CODEX_STUB = PROLOGUE + """
if arguments[0] == "sandbox":
    profile = next(item for item in arguments if item.startswith("permissions."))
    command = arguments[arguments.index("--") + 1:]
    if '":workspace_roots" = "read"' in profile:
        os.chmod(command[4], 0o444)
    denied = [os.path.join(os.getcwd(), "absent-" + name) for name in ("plan", "report", "assessment")]
    sys.exit(subprocess.run([*command[:5], *denied]).returncode)
""" + LOG_PROMPT + """
events = [{{"type": "thread.started", "thread_id": "fixture-thread"}}, {{"type": "turn.started"}},
          {{"type": "item.completed", "item": {{"type": "agent_message", "text": "Reading."}}}}]
for index, (path, content) in enumerate(files):
    item = {{"id": f"item_{{index}}", "type": "command_execution", "command": f"cat {{path}}"}}
    events.append({{"type": "item.started", "item": {{**item, "aggregated_output": "",
                                                     "status": "in_progress"}}}})
    events.append({{"type": "item.completed", "item": {{**item, "aggregated_output": content,
                                                       "exit_code": 0, "status": "completed"}}}})
if MODE == "huge":
    reply = "m" * ({event_limit} + 1)
events.append({{"type": "item.completed", "item": {{"type": "agent_message", "text": reply}}}})
events.append({{"type": "turn.completed", "usage": {{"input_tokens": 1000, "cached_input_tokens": 400,
                                                   "output_tokens": 50}}}})
for event in events:
    print(json.dumps(event, ensure_ascii=False))
sys.exit(2 if MODE == "fail" else 0)
"""

STUBS = {"claude-code": ("claude", CLAUDE_STUB), "codex": ("codex", CODEX_STUB)}
USAGE = {"input_tokens": 1000, "cached_input_tokens": 400, "output_tokens": 50}


class EvaluationHelperNativeCapture(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix="centimane-native-capture-")
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name).resolve()
        self.log = self.root / "native-calls.jsonl"
        self.environment = {**os.environ, "PATH": os.pathsep.join((str(self.root), os.environ["PATH"]))}
        # Shadow both native CLIs so no test can reach a real model; tests replace these stubs.
        for name in ("claude", "codex"):
            self.host(name, "import sys\nsys.exit(9)\n")

    def host(self, name, source):
        path = self.root / name
        path.write_text("#!/usr/bin/env python3\n" + source, encoding="utf-8")
        path.chmod(0o755)

    def stub(self, host, mode="normal"):
        name, source = STUBS[host]
        self.host(name, source.format(log=str(self.log), mode=mode, event_limit=EVENT_LIMIT,
                                      runaway_chunks=RUNAWAY_CHUNKS))

    def calls(self):
        return [json.loads(line) for line in self.log.read_text(encoding="utf-8").splitlines()]

    def plan(self, **fields):
        # Each fixture file holds JSON-like text with quotes, escapes, brackets and non-ASCII, so
        # the native output carries bracket characters inside strings.
        content = '{"rule": "Keep \\"quoted\\" [brackets] and {braces}", "note": "café"}\n' * 800
        fixture = {f"references/part-{index}.md": content for index in range(4)}
        return {"baseline": "Read every fixture file before answering.", "max_revisions": 0,
                "cases": [{"id": "dev", "turns": ["Summarize the fixture."], "criteria": ["Read."],
                           "fixture": fixture},
                          {"id": "sentinel", "turns": ["Summarize again."], "criteria": ["Read."],
                           "fixture": fixture, "fresh": True}], **fields}

    def evaluate(self, plan, host, *, seconds=60):
        plan_file = self.root / f"{host}-plan.json"
        plan_file.write_text(json.dumps(plan), encoding="utf-8")
        output = self.root / f"{host}-run"
        result = subprocess.run(
            [sys.executable, EVALUATOR, "evaluate", "--host", host, "--model", "fixture-model",
             "--effort", "low", "--seconds", str(seconds), "--plan", plan_file, "--output", output],
            cwd=self.root, env=self.environment, capture_output=True, text=True, timeout=120,
        )
        report = output / "report.json"
        return result, json.loads(report.read_text(encoding="utf-8")) if report.exists() else None

    def assert_observed(self, host, attempt):
        if host == "claude-code":
            self.assertEqual(attempt["effective_model"], "fixture-model")
            self.assertEqual(attempt["reported_cost_usd"], 0.25)
            self.assertEqual(attempt["run"], "fixture-session")
        else:
            self.assertEqual(attempt["usage"], USAGE)
            self.assertEqual(attempt["run"], "fixture-thread")

    def test_large_output_yields_response_and_usage_for_every_call(self):
        for host in STUBS:
            with self.subTest(host=host):
                self.stub(host)
                result, report = self.evaluate(self.plan(), host)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(report["state"], "criteria passed", report["stop"])
                attempts = report["attempts"]
                self.assertEqual([attempt["purpose"].split(" / ")[0] for attempt in attempts],
                                 ["produce baseline", "assess baseline"] * 2)
                for attempt in attempts:
                    self.assertEqual(attempt["state"], "observed")
                    self.assert_observed(host, attempt)
                    if attempt["purpose"].startswith("produce"):
                        self.assertGreater(attempt["native_output_bytes"], CAPTURE_LIMIT)
                        self.assertEqual(attempt["response"], "Fixture observed ] } [ { with brackets.")
                if host == "claude-code":
                    self.assertEqual(report["measurements"]["reported_cost_usd"], 1.0)
                else:
                    self.assertEqual([attempt.get("rubric_isolation") for attempt in attempts],
                                     ["native access probe passed", None] * 2)

    def test_failed_call_with_large_output_keeps_its_usage_and_category(self):
        for host in STUBS:
            with self.subTest(host=host):
                self.stub(host, "fail")
                result, report = self.evaluate(self.plan(), host)
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertEqual(report["stop"], "native call exited 2 (unclassified_native_failure)")
                [attempt] = report["attempts"]
                self.assertGreater(attempt["native_output_bytes"], CAPTURE_LIMIT)
                self.assertEqual(attempt["exit_code"], 2)
                self.assertEqual(attempt["failure_category"], "unclassified_native_failure")
                self.assertEqual(attempt["state"], "unverified")
                self.assert_observed(host, attempt)

    def test_oversized_terminal_event_is_reported_without_a_response(self):
        stops = {"claude-code": "Claude Code's terminal event exceeded the capture limit",
                 "codex": "Codex's final message exceeded the capture limit"}
        for host in STUBS:
            with self.subTest(host=host):
                self.stub(host, "huge")
                result, report = self.evaluate(self.plan(), host)
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertEqual(report["stop"], stops[host])
                [attempt] = report["attempts"]
                self.assertGreater(attempt["native_output_bytes"], EVENT_LIMIT)
                self.assertEqual(attempt["state"], "unverified")
                self.assertNotIn("response", attempt)
                if host == "codex":
                    # The completed turn follows the oversized message, so its usage is kept.
                    self.assertEqual(attempt["usage"], USAGE)

    def test_runaway_output_is_stopped_at_the_output_limit(self):
        for host in STUBS:
            with self.subTest(host=host):
                self.stub(host, "runaway")
                result, report = self.evaluate(self.plan(), host, seconds=50)
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertEqual(report["stop"], "native observation exceeded the capture limit")
                [attempt] = report["attempts"]
                self.assertEqual(attempt["failure_category"], "capture_limit_exceeded")
                self.assertGreater(attempt["native_output_bytes"], OUTPUT_LIMIT)
                self.assertLess(attempt["elapsed_seconds"], 30, "the stub was not stopped at the limit")

    def test_prompt_larger_than_a_pipe_buffer_reaches_the_host_whole(self):
        for host in STUBS:
            with self.subTest(host=host):
                self.log.unlink(missing_ok=True)
                self.stub(host)
                result, report = self.evaluate(self.plan(baseline="é" * 64000), host)
                self.assertEqual(result.returncode, 0, result.stderr)
                producer = self.calls()[0]
                self.assertGreater(producer["prompt_bytes"], 128000)
                self.assertTrue(producer["prompt_tail"].endswith('"user": "Summarize the fixture."}'))


if __name__ == "__main__":
    unittest.main()
