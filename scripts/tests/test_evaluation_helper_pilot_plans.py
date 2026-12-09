"""Check that the Orchestrate evaluation helper accepts and runs the skill-structure pilot plans."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

REPOSITORY = Path(__file__).resolve().parents[2]
SESSION = REPOSITORY / "package/harness-src/resources/session"
EVALUATOR = SESSION / "improvement.py"
CHECKPOINT = SESSION / "optimization-checkpoint.py"
PACKAGE = REPOSITORY / "plugins/centimane"
ORCHESTRATE = PACKAGE / "skills/orchestrate/SKILL.md"
PACKAGED_REFERENCES = (
    "resources/procedures/project-guidance.md",
    "resources/procedures/known-project-guidance.md",
    "resources/procedures/skill-evaluation.md",
    "resources/procedures/handoffs.md",
    "resources/procedures/validation.md",
    "resources/procedures/design-example.md",
    "resources/procedures/split-repository-example.md",
    "skills/plan-work/references/procedures/plan-work.md",
)
GUIDANCE_LIMIT = 64000
PLAN_LIMIT = 2 * 1024 * 1024

# A stub Claude Code host. It logs each call's arguments, working directory and the purpose of
# its prompt, then answers like the native JSON result. The assessor fails a case whose exchange
# contains FAIL-MARKER; a producer prompt containing STOP-MARKER exits like a failed native call.
CLAUDE_STUB = """
import json
import os
from pathlib import Path
import sys
prompt = sys.stdin.read()
with Path({log!r}).open("a", encoding="utf-8") as log:
    log.write(json.dumps({{"argv": sys.argv[1:], "cwd": os.getcwd(),
                          "files": sorted(str(path.relative_to(os.getcwd()))
                                          for path in Path.cwd().rglob("*") if path.is_file()),
                          "prompt": prompt[:40]}}) + "\\n")
if prompt.startswith("Assess"):
    data = json.loads(prompt.rsplit("\\n", 1)[1])
    status = "fail" if "FAIL-MARKER" in json.dumps(data["exchange"]) else "pass"
    reply = json.dumps({{"judgments": [{{"status": status, "evidence": "Observed."}}
                                       for _ in data["criteria"]]}})
elif prompt.startswith("Propose"):
    reply = json.dumps({{"guidance": "Revised guidance.", "reason": "Fixture revision."}})
else:
    if "STOP-MARKER" in prompt:
        sys.exit(3)
    reply = "Fixture observed."
print(json.dumps({{"type": "result", "result": reply, "total_cost_usd": 0}}))
"""

# A stub Codex host. For `sandbox` it simulates the requested filesystem profile on the probe's
# public fixture file: read access becomes a read-only file and write access stays writable, unless
# LEAK is set, which keeps the file writable for a read profile. The private plan, the report and
# the trial's assessment directory are replaced with absent paths, standing in for native denial.
# `exec` answers like `codex exec --json`.
CODEX_STUB = """
import json
import os
from pathlib import Path
import subprocess
import sys
LEAK = {leak!r}
arguments = sys.argv[1:]
with Path({log!r}).open("a", encoding="utf-8") as log:
    log.write(json.dumps({{"argv": arguments, "cwd": os.getcwd(),
                          "files": sorted(str(path.relative_to(os.getcwd()))
                                          for path in Path.cwd().rglob("*") if path.is_file())}}) + "\\n")
if arguments[0] == "sandbox":
    profile = next(item for item in arguments if item.startswith("permissions."))
    command = arguments[arguments.index("--") + 1:]
    public = command[4]
    if '":workspace_roots" = "read"' in profile and not LEAK:
        os.chmod(public, 0o444)
    denied = [os.path.join(os.getcwd(), "absent-" + name) for name in ("plan", "report", "assessment")]
    sys.exit(subprocess.run([*command[:5], *denied]).returncode)
prompt = sys.stdin.read()
if prompt.startswith("Assess"):
    data = json.loads(prompt.rsplit("\\n", 1)[1])
    reply = json.dumps({{"judgments": [{{"status": "pass", "evidence": "Observed."}}
                                       for _ in data["criteria"]]}})
else:
    reply = "Fixture observed."
for event in ({{"type": "thread.started", "thread_id": "fixture-thread"}},
              {{"type": "item.completed", "item": {{"type": "agent_message", "text": reply}}}},
              {{"type": "turn.completed", "usage": {{"input_tokens": 1, "output_tokens": 1}}}}):
    print(json.dumps(event))
"""


def case(identifier, **fields):
    return {"id": identifier, "turns": [f"Handle request {identifier}."],
            "criteria": [f"Request {identifier} handled."], **fields}


class EvaluationHelperPilotPlans(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix="centimane-pilot-helper-")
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

    def calls(self):
        if not self.log.exists():
            return []
        return [json.loads(line) for line in self.log.read_text(encoding="utf-8").splitlines()]

    def write_json(self, name, data):
        path = self.root / name
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def evaluate(self, plan, name="run", *, host="claude-code", seconds=60):
        plan_file = self.write_json(f"{name}-plan.json", plan)
        output = self.root / name
        result = subprocess.run(
            [sys.executable, EVALUATOR, "evaluate", "--host", host, "--model", "fixture-model",
             "--effort", "low", "--seconds", str(seconds), "--plan", plan_file, "--output", output],
            cwd=self.root, env=self.environment, capture_output=True, text=True, timeout=120,
        )
        report = output / "report.json"
        return result, json.loads(report.read_text(encoding="utf-8")) if report.exists() else None

    def checkpoint(self, action, event, *options):
        result = subprocess.run(
            [sys.executable, CHECKPOINT, action, "--run-dir", self.root / "checkpoint", "--input",
             self.write_json("request.json", {"run": "trial", **event}), *options],
            cwd=self.root, env=self.environment, capture_output=True, text=True, timeout=30,
        )
        return result, json.loads(result.stdout)

    def plan(self, cases, **fields):
        return {"baseline": "Follow the fixture guidance.", "max_revisions": 0, "cases": cases, **fields}

    def test_current_orchestrate_skill_is_an_accepted_baseline(self):
        self.host("claude", CLAUDE_STUB.format(log=str(self.log)))
        baseline = ORCHESTRATE.read_text(encoding="utf-8")
        self.assertGreater(len(baseline), 24000, "the fixture no longer exercises the raised limit")
        result, report = self.evaluate(self.plan([case("dev"), case("sentinel", fresh=True)],
                                                 baseline=baseline))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(report["state"], "criteria passed")
        self.assertEqual(report["baseline"], baseline)

    def test_plans_over_each_limit_are_rejected_with_the_existing_messages(self):
        at_limit = "g" * GUIDANCE_LIMIT
        over = "g" * (GUIDANCE_LIMIT + 1)
        cases = [case("dev"), case("sentinel", fresh=True)]
        files = {f"references/file-{index}.md": "x" for index in range(32)}
        full = {f"file-{index}.md": "x" * 64000 for index in range(32)}
        rejected = (
            ("baseline", self.plan(cases, baseline=over), "provide the exact baseline instructions"),
            ("candidate", self.plan(cases, candidate=over), "candidate must be nonempty guidance"),
            ("cases", self.plan([case(f"dev-{index}") for index in range(8)]
                                + [case("sentinel", fresh=True)]), "provide 2 to 8 cases"),
            ("fixture-text", self.plan([case("dev", fixture={"big.md": "x" * 64001}), cases[1]]),
             "fixture and artifact checks must map safe relative paths to text"),
            ("fixture-files", self.plan([case("dev", fixture={**files, "extra.md": "x"}), cases[1]]),
             "fixture and artifact checks must map safe relative paths to text"),
            ("artifact-text", self.plan([case("dev", artifact_checks={"out.md": "x" * 16001}), cases[1]]),
             "fixture and artifact checks must map safe relative paths to text"),
            ("plan-size", self.plan([case("dev", fixture=full), case("sentinel", fresh=True, fixture=full)]),
             "plan exceeds the input limit"),
        )
        self.assertGreater(len(json.dumps(rejected[-1][1])), PLAN_LIMIT)
        for name, plan, message in rejected:
            with self.subTest(name=name):
                result, report = self.evaluate(plan, name)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn(message, result.stderr)
                self.assertIsNone(report)
        self.host("claude", CLAUDE_STUB.format(log=str(self.log)))
        accepted = self.plan([case("dev", fixture={**files}), case("sentinel", fresh=True)],
                             baseline=at_limit, candidate="h" * GUIDANCE_LIMIT)
        result, report = self.evaluate(accepted, "at-limit")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(report["state"], "criteria passed")

    def test_revision_over_the_guidance_limit_is_not_actionable(self):
        self.host("claude", CLAUDE_STUB.format(log=str(self.log)).replace(
            '"Revised guidance."', f'"r" * {GUIDANCE_LIMIT + 1}'))
        plan = self.plan([case("dev", turns=["FAIL-MARKER"]), case("sentinel", fresh=True)],
                         max_revisions=1)
        result, report = self.evaluate(plan)
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(report["stop"], "no actionable guidance revision was observed")

    def test_checkpoint_binds_plans_and_proposals_within_the_same_limits(self):
        evidence = [{"source": "fixture", "ref": "fixture:observed"}]
        self.assertEqual(self.checkpoint("init", {
            "acceptance": ["fixture:acceptance"], "triggers": {"every": 1},
            "evidence_scope": ["fixture"], "max_checkpoints": 1, "max_evaluation_seconds": 30,
            "mode": "recommend", "authority": "fixture:owner",
        })[0].returncode, 0)
        self.assertEqual(self.checkpoint("boundary", {
            "id": "first", "completed": 1, "pending": "next", "evidence": evidence,
        })[0].returncode, 0)
        selection = {"checkpoint": "first", "evidence": evidence}
        large = {"reference.md": "x" * GUIDANCE_LIMIT}
        over = self.plan([case("dev", fixture=large), case("sentinel", fresh=True)],
                         baseline="g" * (GUIDANCE_LIMIT + 1))
        result, response = self.checkpoint("prepare", selection, "--evaluation-plan",
                                           self.write_json("over.json", over))
        self.assertEqual(result.returncode, 1)
        self.assertIn("provide the planned baseline and cases", response["reason"])
        plan = self.plan([case(f"dev-{index}", fixture=large) for index in range(6)]
                         + [case("sentinel", fresh=True, fixture=large)], baseline="g" * GUIDANCE_LIMIT)
        self.assertGreater(len(json.dumps(plan)), 256 * 1024)
        result, response = self.checkpoint("prepare", selection, "--evaluation-plan",
                                           self.write_json("plan.json", plan))
        self.assertEqual(result.returncode, 0, response)
        result, response = self.checkpoint("finish", {
            "checkpoint": "first", "disposition": "recommend", "reason": "Fixture.",
            "proposal": "p" * (GUIDANCE_LIMIT + 1)})
        self.assertEqual(result.returncode, 1)
        self.assertIn("record the inspectable proposal", response["reason"])

    def test_seven_case_plan_with_packaged_reference_fixture_runs(self):
        self.host("claude", CLAUDE_STUB.format(log=str(self.log)))
        fixture = {name: (PACKAGE / name).read_text(encoding="utf-8") for name in PACKAGED_REFERENCES}
        self.assertGreater(max(len(contents) for contents in fixture.values()), 16000)
        cases = [case(f"dev-{index}", fixture=fixture) for index in range(1, 7)]
        cases.append(case("sentinel", fresh=True, fixture=fixture))
        plan = self.plan(cases, baseline=ORCHESTRATE.read_text(encoding="utf-8"))
        self.assertGreater(len(json.dumps(plan)), 256 * 1024)
        result, report = self.evaluate(plan)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(report["state"], "criteria passed")
        self.assertEqual([outcome["case"] for outcome in report["outcomes"]],
                         [item["id"] for item in cases])
        for effects in report["checked_effects"]:
            for observation in effects["observations"]:
                self.assertEqual({item["comparison"] for item in observation["fixture_checks"]},
                                 {"equal"}, observation["phase"])
        producers = [call for call in self.calls() if not call["prompt"].startswith("Assess")]
        self.assertTrue(producers)
        for call in producers:
            self.assertEqual(sorted(call["files"]), sorted(PACKAGED_REFERENCES))

    def test_large_non_ascii_fixture_file_is_compared_by_its_full_bytes(self):
        self.host("claude", CLAUDE_STUB.format(log=str(self.log)))
        contents = "é" * GUIDANCE_LIMIT
        self.assertGreater(len(contents.encode()), 64 * 1024)
        plan = self.plan([case("dev", fixture={"notes.md": contents}), case("sentinel", fresh=True)])
        result, report = self.evaluate(plan)
        self.assertEqual(result.returncode, 0, result.stderr)
        [seed] = report["checked_effects"][0]["observations"][0]["fixture_checks"]
        self.assertEqual(seed["comparison"], "equal")

    def test_claude_code_read_only_producer_gets_read_tools_only(self):
        self.host("claude", CLAUDE_STUB.format(log=str(self.log)))
        plan = self.plan([
            case("read-only", turns=["Inspect the notes.", "FAIL-MARKER"],
                 fixture={"notes.md": "Fixture notes."}),
            case("writable", turns=["Discuss the change.", "Write the result."],
                 fixture={"notes.md": "Fixture notes."}, artifact_checks={"result.md": "Done."},
                 write_from_turn=2),
            case("sentinel", fresh=True),
        ], max_revisions=1)
        plan_file = self.root / "run-plan.json"
        result, report = self.evaluate(plan)
        self.assertEqual(result.returncode, 1, result.stderr)

        def option(call, name):
            return call["argv"][call["argv"].index(name) + 1]

        calls = self.calls()
        self.assertEqual(len(calls), len(report["attempts"]))
        purposes = [attempt["purpose"] for attempt in report["attempts"]]
        by_purpose = {}
        for purpose, call in zip(purposes, calls):
            by_purpose.setdefault(purpose.split(" ", 1)[0], []).append((purpose, call))
            self.assertIn("--restricted", call["argv"])
            self.assertIn("--safe-mode", call["argv"])
        read_only = [call for purpose, call in by_purpose["produce"]
                     if option(call, "--permission-mode") == "default"]
        writable = [call for purpose, call in by_purpose["produce"]
                    if option(call, "--permission-mode") == "acceptEdits"]
        # Read-only: both turns of read-only and the first turn of writable, for each arm.
        self.assertEqual(len(read_only), 6)
        self.assertEqual(len(writable), 2)
        for call in read_only:
            self.assertEqual(option(call, "--tools"), "Read,Glob,Grep")
            self.assertNotIn("Write", option(call, "--tools"))
            self.assertNotIn("Edit", option(call, "--tools"))
            self.assertIn("notes.md", call["files"])
            workspace = Path(call["cwd"])
            for private in (plan_file, self.root / "run/report.json"):
                self.assertFalse(private.resolve().is_relative_to(workspace))
            self.assertFalse((workspace.parent / "assessment").resolve().is_relative_to(workspace))
        for call in writable:
            self.assertEqual(option(call, "--tools"), "Read,Write,Edit,Glob,Grep")
        unchanged = by_purpose["assess"] + by_purpose["revise"]
        self.assertEqual(len(by_purpose["revise"]), 1)
        for purpose, call in unchanged:
            self.assertEqual(option(call, "--tools"), "", purpose)
            self.assertEqual(option(call, "--permission-mode"), "default", purpose)
            self.assertEqual(call["files"], [], purpose)

    def test_codex_read_only_producer_reads_the_fixture_and_cannot_write(self):
        if os.geteuid() == 0:
            self.skipTest("file modes do not restrict the superuser")
        notes = {"notes.md": "Fixture notes."}
        plan = self.plan([case("dev", fixture=notes), case("sentinel", fresh=True, fixture=notes)])
        self.host("codex", CODEX_STUB.format(log=str(self.log), leak=False))
        result, report = self.evaluate(plan, host="codex")
        self.assertEqual(result.returncode, 0, result.stderr)
        calls = self.calls()
        producers = [attempt for attempt in report["attempts"] if attempt["purpose"].startswith("produce")]
        self.assertTrue(producers)
        for attempt in producers:
            self.assertFalse(attempt["workspace_writes"])
            self.assertEqual(attempt["rubric_isolation"], "native access probe passed")
        # Each probe immediately precedes the producer call it guards.
        guarded = [pair for pair in zip(calls, calls[1:]) if pair[0]["argv"][0] == "sandbox"]
        self.assertEqual(len(guarded), len(producers))
        for probe, producer in guarded:
            self.assertEqual(producer["argv"][0], "exec")
            self.assertEqual(probe["cwd"], producer["cwd"])
        for call in [call for pair in guarded for call in pair]:
            self.assertIn('permissions.centimane-evaluation.filesystem={ ":minimal" = "read", '
                          '":workspace_roots" = "read" }', call["argv"])
            self.assertIn("notes.md", call["files"])

        self.log.unlink()
        self.host("codex", CODEX_STUB.format(log=str(self.log), leak=True))
        result, report = self.evaluate(plan, "leak", host="codex")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("denial of the rubric", report["stop"])
        self.assertEqual([call["argv"][0] for call in self.calls()], ["sandbox"])
        self.assertEqual(report["measurements"]["native_call_count"], 0)

    def test_failed_development_case_keeps_every_development_outcome(self):
        self.host("claude", CLAUDE_STUB.format(log=str(self.log)))
        cases = [case(f"dev-{index}") for index in range(1, 7)]
        cases[1]["turns"] = ["FAIL-MARKER"]
        cases.append(case("sentinel", fresh=True))
        result, report = self.evaluate(self.plan(cases))
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(report["state"], "incomplete")
        self.assertEqual(report["stop"], "revision limit reached before development and fresh criteria passed")
        development = [item["id"] for item in cases[:6]]
        self.assertEqual([(outcome["arm"], outcome["case"]) for outcome in report["outcomes"]],
                         [("baseline", identifier) for identifier in development])
        self.assertEqual([outcome["pass"] for outcome in report["outcomes"]],
                         [True, False, True, True, True, True])
        self.assertEqual(report["development_coverage"], {
            "baseline": {"observed": development, "missing": [], "complete": True}})
        self.assertFalse(any("sentinel" in attempt["purpose"] for attempt in report["attempts"]))
        self.assertEqual(report["candidates"], [])

    def test_interrupted_run_reports_missing_development_cases(self):
        self.host("claude", CLAUDE_STUB.format(log=str(self.log)))
        cases = [case(f"dev-{index}") for index in range(1, 4)]
        cases[1]["turns"] = ["STOP-MARKER"]
        cases.append(case("sentinel", fresh=True))
        result, report = self.evaluate(self.plan(cases))
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(report["state"], "incomplete")
        self.assertIn("native call exited 3", report["stop"])
        self.assertEqual(report["development_coverage"], {
            "baseline": {"observed": ["dev-1"], "missing": ["dev-2", "dev-3"], "complete": False}})


if __name__ == "__main__":
    unittest.main()
