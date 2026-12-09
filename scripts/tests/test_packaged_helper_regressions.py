"""Exercise the public helper entry points against private fixtures."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

ASSETS = Path(__file__).resolve().parents[2] / "package/harness-src/resources"
EVALUATOR = ASSETS / "session/improvement.py"
CHECKPOINT = ASSETS / "session/optimization-checkpoint.py"
ADOPT = ASSETS / "distribution/adopt-codex.py"


class PackagedHelperRegressions(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix="centimane-helper-regression-")
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name).resolve()
        self.environment = {**os.environ, "PATH": os.pathsep.join((str(self.root), os.environ["PATH"]))}
        self.plan = {
            "baseline": "Summarize the observed result.",
            "max_revisions": 0,
            "cases": [
                {"id": "dev", "turns": ["Summarize the task."], "criteria": ["Task identified."]},
                {"id": "fresh", "turns": ["Summarize the evidence."], "criteria": ["Evidence identified."],
                 "fresh": True},
            ],
        }

    def write_json(self, name, data):
        path = self.root / name
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def invoke(self, executable, *args):
        return subprocess.run([sys.executable, executable, *args], cwd=self.root, env=self.environment,
                              capture_output=True, text=True, timeout=10)

    def host(self, name, source):
        path = self.root / name
        path.write_text("#!/usr/bin/env python3\n" + source, encoding="utf-8")
        path.chmod(0o755)

    def evaluate(self, name, *, host="claude-code", seconds=5):
        plan_file = self.write_json("plan.json", self.plan)
        output = self.root / name
        result = self.invoke(EVALUATOR, "evaluate", "--host", host, "--model", "fixture-model",
                             "--effort", "low", "--seconds", str(seconds), "--plan", plan_file,
                             "--output", output)
        path = output / "report.json"
        return result, json.loads(path.read_text(encoding="utf-8")) if path.exists() else None

    def test_codex_does_not_launch_producer_when_native_rubric_probe_fails(self):
        calls = self.root / "native-calls.json"
        self.host("codex", f"""
import json
from pathlib import Path
import sys
with Path({str(calls)!r}).open("a") as log:
    log.write(json.dumps(sys.argv[1:]) + "\\n")
sys.exit(7)
""")
        result, report = self.evaluate("isolation", host="codex")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(report["state"], "incomplete")
        self.assertIn("denial of the rubric", report["stop"])
        self.assertEqual(report["measurements"]["elapsed_scope"], "terminal")
        [probe] = [json.loads(line) for line in calls.read_text(encoding="utf-8").splitlines()]
        self.assertEqual(probe[0], "sandbox")
        self.assertIn('--permission-profile', probe)
        self.assertIn('permissions.centimane-evaluation.filesystem={ ":minimal" = "read", '
                      '":workspace_roots" = "read" }', probe)
        self.assertEqual(probe[-3:-1], [str(self.root / "plan.json"), str(self.root / "isolation/report.json")])
        self.assertEqual(Path(probe[-1]).name, "assessment")
        self.assertNotIn("rubric_isolation", report["attempts"][0])
        self.assertEqual(report["measurements"]["native_call_count"], 0)

    def test_codex_launches_its_resolved_executable_without_extra_filesystem_grants(self):
        # Codex re-executes itself inside its filesystem sandbox, which admits the resolved
        # executable but not a symlink to it such as a package manager's bin link.
        calls = self.root / "native-calls.json"
        installed = self.root / "install/bin"
        installed.mkdir(parents=True)
        self.host("install/bin/codex", f"""
import json
import os
from pathlib import Path
import subprocess
import sys
arguments = sys.argv[1:]
with Path({str(calls)!r}).open("a") as log:
    log.write(json.dumps({{"executable": sys.argv[0], "argv": arguments, "cwd": os.getcwd()}}) + "\\n")
if arguments[0] == "sandbox":
    command = arguments[arguments.index("--") + 1:]
    if any(item.endswith('":workspace_roots" = "read" }}') for item in arguments):
        os.chmod(command[4], 0o444)
    absent = [os.path.join(os.getcwd(), "absent-" + name) for name in ("plan", "report", "assessment")]
    sys.exit(subprocess.run([*command[:5], *absent]).returncode)
prompt = sys.stdin.read()
reply = "Fixture observed."
if prompt.startswith("Assess"):
    criteria = json.loads(prompt.rsplit("\\n", 1)[1])["criteria"]
    reply = json.dumps({{"judgments": [{{"status": "pass", "evidence": "Observed."}} for _ in criteria]}})
for event in ({{"type": "thread.started", "thread_id": "fixture-thread"}},
              {{"type": "item.completed", "item": {{"type": "agent_message", "text": reply}}}},
              {{"type": "turn.completed", "usage": {{"input_tokens": 1, "output_tokens": 1}}}}):
    print(json.dumps(event))
""")
        (self.root / "codex").symlink_to(installed / "codex")
        self.plan["cases"][0].update(turns=["Discuss first.", "Write the result."],
                                     artifact_checks={"result.txt": "unused"}, write_from_turn=2)
        result, report = self.evaluate("resolved", host="codex")
        self.assertEqual(result.returncode, 1, result.stderr)
        resolved = str(installed / "codex")
        self.assertEqual(report["native_executable"], resolved)
        logged = [json.loads(line) for line in calls.read_text(encoding="utf-8").splitlines()]
        self.assertTrue(logged)
        self.assertEqual({call["executable"] for call in logged}, {resolved})
        producers = [call for call in logged if call["argv"][0] == "sandbox"]
        self.assertEqual(len(producers), 2)
        for probe, access in zip(producers, ("read", "write")):
            self.assertIn('permissions.centimane-evaluation.filesystem={ ":minimal" = "read", '
                          f'":workspace_roots" = "{access}" }}', probe["argv"])
            self.assertEqual(Path(probe["argv"][-1]), Path(probe["cwd"]).parent / "assessment")
        self.assertEqual([attempt.get("rubric_isolation") for attempt in report["attempts"][:2]],
                         ["native access probe passed"] * 2)
        for call in logged:
            grants = [item for item in call["argv"] if item.startswith("permissions.")]
            self.assertLessEqual(len(grants), 1)
            if grants:
                self.assertNotIn(str(installed), grants[0])

    def test_claude_code_launches_the_executable_found_on_path(self):
        calls = self.root / "native-calls.json"
        installed = self.root / "install/bin"
        installed.mkdir(parents=True)
        self.host("install/bin/claude", f"""
import json
from pathlib import Path
import sys
with Path({str(calls)!r}).open("a") as log:
    log.write(sys.argv[0] + "\\n")
sys.stdin.read()
sys.exit(9)
""")
        (self.root / "claude").symlink_to(installed / "claude")
        result, report = self.evaluate("on-path")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(report["native_executable"], str(self.root / "claude"))
        self.assertEqual(calls.read_text(encoding="utf-8").splitlines(), [str(self.root / "claude")])

    def test_fixture_paths_reject_aliases_and_file_ancestors_before_launch(self):
        for name, fixture in (("aliases", {"file.txt": "one", "./file.txt": "two"}),
                              ("ancestors", {"file.txt": "one", "file.txt/child.txt": "two"})):
            with self.subTest(name=name):
                self.plan["cases"][0]["fixture"] = fixture
                result, report = self.evaluate(name)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn("fixture paths must identify distinct files", result.stderr)
                self.assertIsNone(report)

    def test_unusable_fixture_is_reported_as_terminal(self):
        self.plan["cases"][0]["fixture"] = {"a" * 1024: "data"}
        result, report = self.evaluate("unusable")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(result.stderr, "")
        self.assertEqual(report["state"], "incomplete")
        self.assertIn("fixture", report["stop"])
        self.assertEqual(report["measurements"]["elapsed_scope"], "terminal")

    def test_fixture_does_not_overwrite_a_case_alias_on_case_insensitive_filesystems(self):
        (self.root / "CaseProbe").touch()
        if not (self.root / "caseprobe").exists():
            self.skipTest("this filesystem distinguishes case aliases")
        self.plan["cases"][0]["fixture"] = {"Case.txt": "first", "case.txt": "second"}
        result, report = self.evaluate("filesystem-alias")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(report["attempts"], [])
        self.assertEqual(report["measurements"]["elapsed_scope"], "terminal")

    def test_verifier_timeout_stops_its_process_group(self):
        self.host("claude", """
import json
import sys
sys.stdin.read()
print(json.dumps({"type": "result", "result": "Fixture observed."}))
""")
        started = self.root / "verifier-child-started"
        late = self.root / "verifier-child-finished"
        child = f"""
from pathlib import Path
import time
Path({str(started)!r}).touch()
time.sleep(2.6)
Path({str(late)!r}).touch()
"""
        self.plan["cases"][0].update(
            fixture={"verify.py": f"""
import subprocess
import sys
subprocess.run([sys.executable, "-I", "-c", {child!r}], check=True)
"""},
            command_checks=[{"script": "verify.py"}],
        )
        self.plan["cases"][0]["fixture"]["second.py"] = "raise AssertionError('ran after timeout')"
        self.plan["cases"][0]["command_checks"].append({"script": "second.py"})
        result, report = self.evaluate("timeout", seconds=2)
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertTrue(started.is_file(), "verifier descendant never started")
        [check] = report["checked_effects"][0]["commands"]
        self.assertTrue(check["timed_out"])
        time.sleep(0.9)
        self.assertFalse(late.exists(), "verifier descendant continued after the deadline")

    def test_verifier_clean_exit_still_stops_background_descendants(self):
        self.host("claude", """
import json
import sys
prompt = sys.stdin.read()
reply = "Fixture observed."
if prompt.startswith("Assess"):
    reply = json.dumps({"judgments": [{"status": "pass", "evidence": "Observed fixture."}]})
print(json.dumps({"type": "result", "result": reply}))
""")
        started = self.root / "background-child-started"
        late = self.root / "background-child-finished"
        child = f"""
from pathlib import Path
import time
Path({str(started)!r}).touch()
time.sleep(1.2)
Path({str(late)!r}).touch()
"""
        self.plan["cases"][0].update(
            fixture={"verify.py": f"""
from pathlib import Path
import subprocess
import sys
import time
subprocess.Popen([sys.executable, "-I", "-c", {child!r}])
while not Path({str(started)!r}).exists():
    time.sleep(0.01)
"""},
            command_checks=[{"script": "verify.py"}],
        )
        result, report = self.evaluate("background")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(report["checked_effects"][0]["commands"][0]["status"], "pass")
        self.assertTrue(started.is_file(), "verifier descendant never started")
        time.sleep(1.3)
        self.assertFalse(late.exists(), "verifier descendant survived the successful verifier")

    def test_checkpoint_ineligible_measurement_remains_available_for_inconclusive_disposition(self):
        state = self.root / "checkpoint"
        evidence = [{"source": "fixture", "ref": "fixture:observed"}]

        def request(action, event, *options):
            result = self.invoke(CHECKPOINT, action, "--run-dir", state, "--input",
                                 self.write_json("request.json", {"run": "trial", **event}), *options)
            return result, json.loads(result.stdout)

        self.assertEqual(request("init", {
            "acceptance": ["fixture:acceptance"], "triggers": {"every": 1},
            "evidence_scope": ["fixture"], "max_checkpoints": 1, "max_evaluation_seconds": 30,
            "mode": "apply_run_local", "authority": "fixture:owner",
        })[0].returncode, 0)
        self.assertEqual(request("boundary", {
            "id": "first", "completed": 1, "pending": "next", "evidence": evidence,
        })[0].returncode, 0)
        _, prepared = request("prepare", {"checkpoint": "first", "evidence": evidence},
                              "--evaluation-plan", self.write_json("unbound.json", self.plan))
        report = {
            "operation": "evaluate", "host": "codex", "state": "criteria passed", "elapsed_limit_seconds": 30,
            "input": prepared["checkpoint"]["evaluation"]["plan"], "best": "candidate-1",
            "measurements": {"elapsed_scope": "terminal", "elapsed_seconds": 31},
            "candidates": [{"id": "candidate-1", "guidance": "Use the observed comparison."}],
        }
        finish = {"checkpoint": "first", "disposition": "apply_run_local", "reason": "Assess bound evidence.",
                  "evaluation_ref": "fixture:report"}
        result, response = request("finish", finish, "--report", self.write_json("report.json", report))
        self.assertEqual(result.returncode, 1)
        self.assertIn("within the opted-in time limit", response["reason"])
        report["measurements"]["elapsed_seconds"] = 29
        result, response = request("finish", finish, "--report", self.write_json("report.json", report))
        self.assertEqual(result.returncode, 1)
        self.assertIn("rubric isolation was not established", response["reason"])
        result, response = request("finish", finish, "--report",
                                   self.write_json("report.json", {**report, "host": None}))
        self.assertEqual(result.returncode, 1)
        self.assertIn("supported host", response["reason"])
        report["measurements"]["elapsed_seconds"] = 31
        result, response = request("finish", {**finish, "disposition": "inconclusive"},
                                   "--report", self.write_json("report.json", report))
        self.assertEqual(result.returncode, 0)
        self.assertEqual(response["action"], "continue_pending_item")
        self.assertIsNone(response["active_run_local_guidance"])
        self.assertEqual(response["checkpoint"]["evaluation_measurement"]["observed"]["elapsed_seconds"], 31)

    def test_adopt_refreshes_a_partly_removed_package_with_consistent_remaining_metadata(self):
        current = self.root / "current"
        old = self.root / "old"
        for folder in (".codex-plugin", ".claude-plugin", "harness-src", "project-roles"):
            (current / folder).mkdir(parents=True)
        metadata = {"name": "centimane", "version": "0.1.0"}
        for path in (".codex-plugin/plugin.json", ".claude-plugin/plugin.json"):
            (current / path).write_text(json.dumps(metadata), encoding="utf-8")
        (current / "centimane-package.json").write_text(
            '{"format": 1, "version": "0.1.0"}', encoding="utf-8")
        (current / "harness-src/okf-bundle.yaml").touch()
        (current / "project-roles/builder.toml").write_text(
            'name = "builder"\ndescription = "Fixture"\ndeveloper_instructions = "Observe."\n',
            encoding="utf-8",
        )
        shutil.copytree(current, old)
        scope = self.root / "scope"
        scope.mkdir()

        def register(path):
            return self.invoke(ADOPT, "--plugin", "centimane@centimane", "--version", "0.1.0",
                               "--package-root", path, "--codex-home", scope)

        registered = register(old)
        self.assertEqual(registered.returncode, 0, registered.stderr)
        link = Path(json.loads(registered.stdout)["role_link"])
        shutil.rmtree(old / "project-roles")
        shutil.rmtree(old / ".codex-plugin")
        manifest = old / ".claude-plugin/plugin.json"
        manifest.write_text(json.dumps({**metadata, "name": "unrelated"}), encoding="utf-8")
        refused = register(current)
        self.assertEqual(refused.returncode, 1, refused.stderr)
        self.assertFalse(link.exists())
        manifest.write_text(json.dumps(metadata), encoding="utf-8")
        refreshed = register(current)
        self.assertEqual(refreshed.returncode, 0, refreshed.stderr)
        self.assertEqual(link.resolve(strict=True), current / "project-roles")


if __name__ == "__main__":
    unittest.main()
