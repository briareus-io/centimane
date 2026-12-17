"""Exercise local marketplace builds with native OKF.

Run with PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts/tests.
The local tests use PyYAML>=6.0.3, packaging, markdown-it-py==4.0.0, and mdurl==0.1.2.
"""

import fcntl
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import tomllib
import unittest
from uuid import uuid4


ROOT = Path(__file__).resolve().parents[2]
SKILLS = {
    "adopt", "advise", "build", "calibrate", "close", "elicit", "explore", "ingest",
    "knowledge-organization", "okf-feedback", "orchestrate", "plan-work", "refine", "review-sessions", "survey",
    "sync", "verify",
}
ROLES = {
    "advisor", "analyst", "architect", "builder", "explorer", "librarian", "orchestrator",
    "planner", "surveyor", "verifier",
}
RETIRED_ROLES = {"builder-balanced", "builder-deep", "builder-fast", "surveyor-balanced",
                 "surveyor-fast"}


def tree(root):
    return {
        path.relative_to(root).as_posix(): (
            stat.S_IMODE(path.stat().st_mode), None if path.is_dir() else path.read_bytes()
        )
        for path in root.rglob("*")
    }


def read_json(path):
    return json.loads(path.read_text())


def ignore_locks(directory, names):
    return {".harness.lock", ".okf-transaction.lock"}.intersection(names)


class MaintainerPackageTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        try:
            import yaml
            sys.path.insert(0, str(ROOT / "scripts"))
            try:
                import package_render
            finally:
                sys.path.pop(0)
        except (ImportError, ValueError) as error:
            raise unittest.SkipTest(f"missing maintainer check dependency: {error}") from error
        cls.yaml = yaml
        cls.render = package_render

    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix="centimane-maintainer-package-")
        self.addCleanup(scratch.cleanup)
        self.scratch = Path(scratch.name).resolve()
        self.checkout = self.scratch / "checkout"
        self.source = self.checkout / "package"
        shutil.copytree(ROOT / "package", self.source, ignore=ignore_locks)
        scripts = self.checkout / "scripts"
        scripts.mkdir()
        for name in ("package-harness.py", "package_render.py"):
            shutil.copy2(ROOT / "scripts" / name, scripts / name)
        manifest = self.checkout / "cli/Cargo.toml"
        manifest.parent.mkdir()
        manifest.write_text('[package]\nversion = "0.1.7"\n', encoding="utf-8")
        self.script = scripts / "package-harness.py"
        self.git("init")
        self.git("config", "core.fileMode", "true")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.checkout, check=True,
                              capture_output=True, text=True).stdout.strip()

    def run_build(self, *args, umask=0o022):
        return subprocess.run([sys.executable, self.script, *args], cwd=self.checkout,
                              capture_output=True, text=True, umask=umask)

    def stage(self, name, *, umask=0o022):
        output = self.scratch / name
        result = self.run_build("--output", output, umask=umask)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, f"{output}\n")
        return output

    def native_roles(self, plugin):
        codex = {path.stem: tomllib.loads(path.read_text(encoding="utf-8"))
                 for path in (plugin / "project-roles").glob("*.toml")}
        claude = {}
        for path in (plugin / "agents").glob("*.md"):
            raw, body = path.read_text(encoding="utf-8")[4:].split("\n---\n\n", 1)
            claude[path.stem] = (self.yaml.safe_load(raw), body)
        return codex, claude

    def test_pyyaml_minimum_on_build(self):
        override = self.scratch / "version-override"
        override.mkdir()
        pythonpath = os.pathsep.join(filter(None, (str(override), os.environ.get("PYTHONPATH"))))
        environment = {**os.environ, "PYTHONPATH": pythonpath}
        for version_text, accepted in (("6.0.2", False), ("6.0.3rc1", False), ("6.0.3", True),
                                       ("6.0.10", True), ("7.0", True)):
            with self.subTest(version=version_text):
                (override / "sitecustomize.py").write_text(
                    f"import yaml\nyaml.__version__ = {version_text!r}\n", encoding="utf-8")
                result = subprocess.run(
                    [sys.executable, "-B", self.script, "--output",
                     self.scratch / f"output-{version_text}"], cwd=self.checkout,
                    env=environment, capture_output=True, text=True,
                )
                self.assertEqual(result.returncode == 0, accepted, result.stderr)
                if not accepted:
                    self.assertIn("PyYAML>=6.0.3", result.stderr)

    def isolated_environment(self, **overrides):
        environment = {key: value for key, value in os.environ.items()
                       if key not in {"CENTIMANE_PACKAGE_VENV", "CENTIMANE_PACKAGE_REEXEC"}}
        cache = self.scratch / f"xdg-{uuid4().hex}"
        cache.mkdir()
        environment["XDG_CACHE_HOME"] = str(cache)
        environment.update(overrides)
        return environment

    def assert_no_bytecode(self):
        self.assertEqual(sorted(self.checkout.rglob("__pycache__")), [])

    def test_check_missing_dependencies_is_a_build_failure(self):
        # Disable site-packages to simulate a fresh maintainer interpreter.
        result = subprocess.run([sys.executable, "-ES", self.script, "--check"],
                                cwd=self.checkout, env=self.isolated_environment(),
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("maintainer build environment", result.stderr)
        self.assertIn("virtual environment setup", result.stderr)
        self.assertIn("No marketplace comparison was performed", result.stderr)
        self.assertIn("One-time setup", result.stderr)
        self.assertIn("--bootstrap", result.stderr)
        self.assertEqual(result.stdout, "")
        self.assert_no_bytecode()

    def test_check_reuses_the_package_environment(self):
        # A virtual environment whose interpreter provides the dependencies is reused.
        if sys.prefix == sys.base_prefix:
            self.skipTest("requires running the tests from a virtual environment")
        venv = Path(sys.prefix)
        output = self.scratch / f"reused-{uuid4().hex}"
        result = subprocess.run(
            [sys.executable, "-ES", self.script, "--output", output], cwd=self.checkout,
            env=self.isolated_environment(CENTIMANE_PACKAGE_VENV=str(venv)),
            capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((output / "plugins/centimane/centimane-package.json").is_file())
        self.assert_no_bytecode()

    def test_marketplace_inventory_and_unbound_native_roles(self):
        output = self.stage("marketplace")
        plugin = output / "plugins/centimane"
        self.assertEqual(set(path.name for path in output.iterdir()),
                         {".agents", ".claude-plugin", "plugins"})
        self.assertEqual(set(path.parent.name for path in plugin.glob("skills/*/SKILL.md")), SKILLS)
        self.assertEqual(read_json(plugin / "centimane-package.json"), {"format": 1, "version": "0.1.7"})
        expected = {
            "codex": (".agents/plugins/marketplace.json", {"source": "local", "path": "./plugins/centimane"}),
            "claude": (".claude-plugin/marketplace.json", "./plugins/centimane"),
        }
        for host, (catalog, source) in expected.items():
            with self.subTest(host=host):
                manifest = read_json(plugin / f".{host}-plugin/plugin.json")
                self.assertEqual((manifest["name"], manifest["version"]), ("centimane", "0.1.7"))
                entry, = read_json(output / catalog)["plugins"]
                self.assertEqual((entry["name"], entry["source"]), ("centimane", source))
        self.assertEqual(read_json(plugin / ".codex-plugin/plugin.json")["skills"], "./skills/")

        # The two hosts share one runtime procedure from discovery through verification.
        review = plugin / "resources/procedures/product-decision-review.md"
        for name in ("orchestrate", "elicit", "refine", "verify"):
            with self.subTest(skill=name):
                skill = plugin / "skills" / name / "SKILL.md"
                links = re.findall(r"\]\(([^)#]+product-decision-review\.md)(?:#[^)]*)?\)",
                                   skill.read_text(encoding="utf-8"))
                self.assertTrue(links)
                for link in links:
                    self.assertEqual((skill.parent / link).resolve(strict=True), review)

        # Caller skills and Calibrate reach the shared cross-host consultation procedure.
        consult = plugin / "resources/procedures/cross-host-consultation.md"
        for name in ("orchestrate", "advise", "calibrate"):
            with self.subTest(skill=name):
                skill = plugin / "skills" / name / "SKILL.md"
                links = re.findall(r"\]\(([^)#]+cross-host-consultation\.md)(?:#[^)]*)?\)",
                                   skill.read_text(encoding="utf-8"))
                self.assertTrue(links)
                for link in links:
                    self.assertEqual((skill.parent / link).resolve(strict=True), consult)

        codex, claude = self.native_roles(plugin)
        self.assertEqual(set(codex), ROLES)
        self.assertEqual(set(claude), ROLES)
        shared_fragments = [
            (self.source / f"harness-src/fragments/{name}.md").read_text(encoding="utf-8")
            .split("\n---\n", 1)[1].strip()
            for name in ("authority", "evidence")
        ]
        for role in ROLES:
            with self.subTest(role=role):
                self.assertEqual(set(codex[role]), {"name", "description", "developer_instructions"})
                self.assertEqual(codex[role]["name"], role)
                header, body = claude[role]
                self.assertEqual(header["name"], role)
                self.assertEqual(header["description"], codex[role]["description"])
                self.assertNotIn("model", header)
                self.assertNotIn("effort", header)
                codex_body = codex[role]["developer_instructions"]
                core_skill, = header["skills"]
                self.assertIn(core_skill, {f"centimane:{skill}" for skill in SKILLS})
                skill = core_skill.removeprefix("centimane:")
                for instructions in (codex_body, body):
                    self.assertIn(f"Your canonical fixed role is {role.title()}.", instructions)
                    self.assertIn(f"\n- `{skill}`\n", instructions)
                if role != "advisor":
                    skill_text = (plugin / f"skills/{skill}/SKILL.md").read_text(encoding="utf-8")
                    for fragment in shared_fragments:
                        self.assertIn(fragment, skill_text)
                        self.assertNotIn(fragment, codex_body)
                        self.assertNotIn(fragment, body)
                    for instructions in (codex_body, body):
                        # An unobservable setting is reported, not a reason to hold.
                        self.assertIn("A model or effort you cannot observe is not a mismatch",
                                      " ".join(instructions.split()))
        advisor, _ = claude["advisor"]
        self.assertEqual(advisor["tools"], "Read")
        for role in ("explorer", "surveyor"):
            self.assertEqual(claude[role][0]["tools"], "Read, Glob, Grep, Bash")
        for body in (codex["advisor"]["developer_instructions"], claude["advisor"][1]):
            self.assertIn("Use these skills as supplied", body)
            self.assertIn("ask the caller once", body)
            self.assertIn("A setting you cannot observe is not a mismatch", " ".join(body.split()))
            self.assertNotIn("centimane guidance list", body)
        self.assertNotIn("permissionMode", advisor)
        advice = (plugin / "skills/advise/SKILL.md").read_text(encoding="utf-8")
        _, assessment = advice.split("## Assessing the brief as Advisor")
        self.assertNotIn("okf --", assessment)
        self.assertIn("Ask for no further context", assessment)
        guide = (plugin / "resources/procedures/project-guidance.md").read_text(encoding="utf-8")
        heading = "Prepare an Advisor consultation"
        self.assertIn(f"## {heading}", guide)
        self.assertIn("Start a fresh Advisor", guide)
        for caller in ("orchestrate", "sync"):
            self.assertIn(heading, (plugin / f"skills/{caller}/SKILL.md").read_text(encoding="utf-8"))
        config = self.yaml.safe_load((plugin / "harness.yaml").read_text(encoding="utf-8"))
        self.assertEqual(set(config), {"format", "source", "hosts"})
        self.assertEqual(set(config["hosts"]), {"codex", "claude"})
        self.assertTrue(all(set(settings) == {"layout", "entry"}
                            for settings in config["hosts"].values()))
        resource = Path("resources/distribution/adopt-codex.py")
        runtime = plugin / "skills/adopt/scripts/adopt-codex.py"
        self.assertEqual(runtime.read_bytes(), (self.source / "harness-src" / resource).read_bytes())
        self.assertEqual(stat.S_IMODE(runtime.stat().st_mode), 0o755)

    def test_packaged_session_index_reports_scoped_pointers_without_transcript_text(self):
        plugin = self.stage("session-evidence") / "plugins/centimane"
        orchestrate = plugin / "skills/orchestrate"
        skill = (orchestrate / "SKILL.md").read_text(encoding="utf-8")
        procedure_path = "../../resources/procedures/skill-evaluation.md"
        self.assertIn(procedure_path, skill)
        procedure = (orchestrate / procedure_path).read_text(encoding="utf-8")
        review = plugin / "skills/review-sessions"
        self.assertIn("review-sessions", skill)
        self.assertIn("resources/procedures/session-review.md", (review / "SKILL.md").read_text())
        self.assertFalse((orchestrate / "scripts/session-index.py").exists())
        self.assertIn("## Compare current and proposed guidance", procedure)
        index = review / "scripts/session-index.py"

        for host in ("codex", "claude-code"):
            with self.subTest(host=host):
                transcript = self.scratch / f"{host}-private-name.jsonl"
                texts = ("Discuss private design then build", "Only discuss private design",
                         "I meant build after design")
                roles = ("user", "assistant", "user")
                if host == "codex":
                    records = [{"type": "session_meta", "payload": {"id": "private-id"}}]
                    records.extend(
                        {"type": "response_item", "payload": {
                            "type": "message", "role": role,
                            "content": [{"type": "input_text" if role == "user" else "output_text",
                                         "text": text}]}}
                        for role, text in zip(roles, texts)
                    )
                    records.append({"type": "event_msg", "payload": {
                        "type": "user_message", "message": texts[-1]}})
                    metadata_line = 1
                    first_turn = 2
                else:
                    records = [
                        {"type": role, "message": {
                            "role": role, "model": "private-model",
                            "content": [{"type": "text", "text": text}]}}
                        for role, text in zip(roles, texts)
                    ]
                    records.append({"type": "user", "message": {"role": "user", "content": [
                        {"type": "tool_result", "content": texts[-1]}]}})
                    metadata_line = 2
                    first_turn = 1
                original = "".join(f"{json.dumps(record)}\n" for record in records)
                original += "not JSON\n{"
                transcript.write_text(original, encoding="utf-8")
                complete = self.scratch / f"{host}-complete-private.jsonl"
                final_record = records[first_turn + 1]
                complete_text = "not JSON\n" + json.dumps(final_record)
                complete.write_text(complete_text, encoding="utf-8")

                result = subprocess.run([
                    sys.executable, index, "--host", host, "--contains", "i meant", "--",
                    transcript, self.scratch / "unavailable-private.jsonl", complete,
                ], check=True, capture_output=True, text=True)
                self.assertEqual(result.stderr, "")
                self.assertNotIn("private", result.stdout)
                self.assertNotIn("i meant", result.stdout.lower())
                report = json.loads(result.stdout)
                self.assertEqual(report["host_format"], host)
                selected, missing, with_final_record = report["files"]
                self.assertEqual(missing, {"input": 2, "status": "unavailable"})
                self.assertEqual(with_final_record["status"], "partial")
                self.assertEqual(with_final_record["malformed_records"], 1)
                self.assertFalse(with_final_record["partial_record_omitted"])
                self.assertEqual(with_final_record["matching_turns"], 1)
                self.assertEqual(with_final_record["turns"], [
                    {"line": 2, "role": "user", "match": True},
                ])
                self.assertEqual(complete.read_text(encoding="utf-8"), complete_text)
                self.assertEqual(selected["status"], "partial")
                self.assertEqual(selected["metadata_lines"], [metadata_line])
                self.assertEqual(selected["malformed_records"], 1)
                self.assertTrue(selected["partial_record_omitted"])
                self.assertEqual(selected["text_turns"], 3)
                self.assertEqual(selected["matching_turns"], 1)
                self.assertEqual(selected["turns"], [
                    {"line": number, "role": role, "match": number == first_turn + 2}
                    for number, role in enumerate(roles, first_turn)
                ])
                self.assertEqual(transcript.read_text(encoding="utf-8"), original)

    def test_packaged_session_index_usage_reports_computed_volumes_without_private_text(self):
        plugin = self.stage("session-usage") / "plugins/centimane"
        index = plugin / "skills/review-sessions/scripts/session-index.py"

        def usage(model, tokens, output, content):
            return {"type": "assistant", "message": {
                "id": "private-msg-1", "role": "assistant", "model": "private-model",
                "usage": {"input_tokens": tokens[0], "cache_read_input_tokens": tokens[1],
                          "cache_creation_input_tokens": tokens[2], "output_tokens": output},
                "content": content}}

        claude = [
            usage("m", (3, 100, 10), 5, [{"type": "thinking", "thinking": "private thought"}]),
            usage("m", (3, 100, 10), 40, [{"type": "text", "text": "hello"}]),
            usage("m", (3, 100, 10), 40, [{"type": "tool_use", "id": "private-tool",
                                           "name": "Bash", "input": {"command": "ls private"}}]),
            {"type": "user", "message": {"role": "user", "content": [
                {"type": "tool_result", "tool_use_id": "private-tool", "content": "x" * 50}]}},
            {"type": "attachment", "attachment": {"type": "hook_success", "content": "private"}},
            {"type": "attachment", "attachment": {"type": "private path/odd"}},
            {"type": "system", "subtype": "compact_boundary"},
            {"type": "assistant", "isSidechain": True, "message": {
                "id": "private-msg-2", "role": "assistant", "usage": {
                    "input_tokens": 1, "cache_read_input_tokens": 400,
                    "cache_creation_input_tokens": 0, "output_tokens": 7},
                "content": [{"type": "text", "text": "ab"}]}},
        ]
        codex = [
            {"type": "session_meta", "payload": {"id": "private-id", "thread_source": "private"}},
            {"type": "response_item", "payload": {
                "type": "function_call", "name": "exec", "call_id": "private-call",
                "arguments": "private args"}},
            {"type": "response_item", "payload": {
                "type": "function_call_output", "call_id": "private-call",
                "output": "y" * 30 + " ...12 tokens truncated..."}},
            {"type": "response_item", "payload": {
                "type": "custom_tool_call", "name": "apply_patch", "call_id": "private-two",
                "input": "private"}},
            {"type": "response_item", "payload": {
                "type": "custom_tool_call_output", "call_id": "private-two",
                "output": [{"type": "text", "text": "abc"}, {"type": "text", "text": "de"}]}},
            {"type": "event_msg", "payload": {"type": "token_count", "info": None}},
        ]
        for context, out, total_in, total_out in ((1000, 20, 1000, 20), (1500, 30, 2500, 50)):
            payload = {"type": "token_count", "info": {
                "last_token_usage": {"input_tokens": context, "output_tokens": out},
                "total_token_usage": {"input_tokens": total_in, "cached_input_tokens": 7,
                                      "output_tokens": total_out},
                "model_context_window": 258000}}
            codex.append({"type": "event_msg", "payload": payload})
            if context == 1500:
                codex.append({"type": "event_msg", "payload": payload})
        codex.insert(-3, {"type": "compacted", "payload": {}})

        for host, records in (("claude-code", claude), ("codex", codex)):
            with self.subTest(host=host):
                transcript = self.scratch / f"{host}-usage-private.jsonl"
                original = "".join(f"{json.dumps(record)}\n" for record in records) + "{"
                transcript.write_text(original, encoding="utf-8")
                result = subprocess.run([
                    sys.executable, index, "--host", host, "--usage", "--",
                    transcript, self.scratch / "missing-private.jsonl",
                ], check=True, capture_output=True, text=True)
                self.assertEqual(result.stderr, "")
                self.assertNotIn("private", result.stdout)
                report = json.loads(result.stdout)
                self.assertEqual(report["mode"], "usage")
                found, missing = report["files"]
                self.assertEqual(missing, {"input": 2, "status": "unavailable"})
                self.assertEqual(found["status"], "partial")
                self.assertTrue(found["partial_record_omitted"])
                self.assertEqual(found["compactions"], 1)
                if host == "claude-code":
                    self.assertEqual(found["model_calls"], 1)
                    self.assertEqual(found["context_tokens"],
                                     {"first": 113, "peak": 113, "final": 113})
                    self.assertEqual(found["cumulative_tokens"], {
                        "input_tokens": 113, "cached_input_tokens": 100, "output_tokens": 40})
                    self.assertEqual(found["calls"], [
                        {"line": 1, "context": 113, "delta": 113, "output": 40},
                    ])
                    self.assertEqual(found["sidechain"], {
                        "calls": 1, "peak_context": 401, "output_tokens": 7})
                    self.assertEqual(found["tools"], {
                        "Bash": {"calls": 1, "results": 1, "result_chars": 50}})
                    self.assertEqual(found["largest_results"],
                                     [{"line": 4, "tool": "Bash", "chars": 50}])
                    self.assertEqual(found["attachments"]["hook_success"]["records"], 1)
                    self.assertEqual(found["attachments"]["other"]["records"], 1)
                    self.assertEqual(found["assistant_visible_output_chars"],
                                     len("hello") + len('{"command": "ls private"}') + 2)
                    self.assertEqual(found["sidechain_records"], 1)
                else:
                    self.assertEqual(found["model_calls"], 2)
                    self.assertEqual(found["context_tokens"],
                                     {"first": 1000, "peak": 1500, "final": 1500})
                    self.assertEqual(found["cumulative_tokens"], {
                        "input_tokens": 2500, "cached_input_tokens": 7, "output_tokens": 50})
                    self.assertEqual([call["delta"] for call in found["calls"]], [1000, 500])
                    self.assertEqual(found["tools"], {
                        "apply_patch": {"calls": 1, "results": 1, "result_chars": 6},
                        "exec": {"calls": 1, "results": 1, "result_chars": 56},
                    })
                    self.assertEqual(found["largest_results"][0],
                                     {"line": 3, "tool": "exec", "chars": 56})
                    self.assertEqual(found["truncated_results"], 1)
                    self.assertEqual(found["context_window"], 258000)
                    self.assertEqual(found["thread_source"], "other")
                self.assertFalse(found["more_calls"])
                self.assertEqual(transcript.read_text(encoding="utf-8"), original)

        paged = subprocess.run([
            sys.executable, index, "--host", "codex", "--usage", "--after-line", "8", "--",
            self.scratch / "codex-usage-private.jsonl",
        ], check=True, capture_output=True, text=True)
        self.assertEqual([call["context"] for call in json.loads(paged.stdout)["files"][0]["calls"]],
                         [1500])
        rejected = subprocess.run([sys.executable, index, "--host", "codex", "--usage",
                                   "--contains", "x", "--", self.scratch / "codex-usage-private.jsonl"],
                                  capture_output=True, text=True)
        self.assertNotEqual(rejected.returncode, 0)

    def test_packaged_session_index_usage_resists_plausible_miscounts(self):
        index = (self.stage("session-usage-edges")
                 / "plugins/centimane/skills/review-sessions/scripts/session-index.py")

        def run(host, records, *extra):
            path = self.scratch / f"{host}-edge-private.jsonl"
            path.write_text("".join(f"{json.dumps(record)}\n" for record in records),
                            encoding="utf-8")
            result = subprocess.run([sys.executable, index, "--host", host, "--usage", *extra,
                                     "--", path], check=True, capture_output=True, text=True)
            self.assertNotIn("private", result.stdout)
            return json.loads(result.stdout)["files"][0]

        def assistant(identity, tokens, content=(), **flags):
            return {"type": "assistant", **flags, "message": {
                "id": identity, "role": "assistant", "usage": {
                    "input_tokens": tokens, "cache_read_input_tokens": 0,
                    "cache_creation_input_tokens": 0, "output_tokens": 1},
                "content": list(content)}}

        zero = assistant("private-z", 0)
        zero["message"]["usage"]["output_tokens"] = 0
        uses = [{"type": "tool_use", "id": "t1", "name": "Read", "input": {}},
                {"type": "tool_use", "id": "t2", "name": "Bash", "input": {}}]
        claude = run("claude-code", [
            assistant("a", 1000, uses),
            assistant("s", 50000, isSidechain=True),
            assistant("b", 1100),
            zero,
            {"type": "user", "message": {"role": "user", "content": [
                {"type": "tool_result", "tool_use_id": "t2", "content": "x" * 5},
                {"type": "tool_result", "tool_use_id": "t1",
                 "content": [{"type": "text", "text": "y" * 100}]},
                {"type": "tool_result", "tool_use_id": "t1", "content": {"odd": 1}},
            ]}},
        ])
        self.assertEqual(claude["model_calls"], 2)
        self.assertEqual(claude["context_tokens"], {"first": 1000, "peak": 1100, "final": 1100})
        self.assertEqual([call["delta"] for call in claude["calls"]], [1000, 100])
        self.assertEqual(claude["sidechain"], {"calls": 1, "peak_context": 50000,
                                               "output_tokens": 1})
        self.assertEqual(claude["zero_usage_records"], 1)
        self.assertEqual(claude["tools"]["Read"]["result_chars"], 100)
        self.assertEqual(claude["tools"]["Bash"]["result_chars"], 5)
        self.assertEqual(claude["unparsed_results"], 1)

        def count(identity, last, total=None, window=None):
            info = {"last_token_usage": {"input_tokens": last, "output_tokens": 1}}
            if total is not None:
                info["total_token_usage"] = {"input_tokens": total, "output_tokens": 2}
            return {"type": "event_msg", "payload": {"type": "token_count", "info": info}}

        deduplicated = run("codex", [count(0, 1000, 1000), count(0, 1000, 2000),
                                     count(0, 1000, 2000)])
        self.assertEqual([call["context"] for call in deduplicated["calls"]], [1000, 1000])
        self.assertEqual(deduplicated["cumulative_tokens"]["input_tokens"], 2000)
        self.assertEqual([call["delta"] for call in deduplicated["calls"]], [1000, 0])

        untotaled = run("codex", [count(0, 300), count(0, 500)])
        self.assertEqual(untotaled["model_calls"], 2)
        self.assertEqual(untotaled["cumulative_tokens"],
                         {"input_tokens": 800, "cached_input_tokens": 0, "output_tokens": 2})

        long_session = [count(0, 100 * number, 100 * number) for number in range(1, 66)]
        first_page = run("codex", long_session)
        self.assertTrue(first_page["more_calls"])
        self.assertEqual(len(first_page["calls"]), 60)
        later = run("codex", long_session, "--after-line", str(first_page["calls"][-1]["line"]))
        self.assertFalse(later["more_calls"])
        self.assertEqual(later["calls"][0], {"line": 61, "context": 6100, "delta": 100,
                                             "output": 1})
        self.assertEqual(later["context_tokens"]["first"], 100)

        def item(kind, call_id, **fields):
            return {"type": "response_item", "payload": {"type": kind, "call_id": call_id,
                                                         **fields}}

        names = [f"tool{number:02d}" for number in range(62)]
        records = [item("function_call", f"c{number}", name=name)
                   for number, name in enumerate(names)]
        records += [item("function_call_output", f"c{number}", output="z" * (number + 1))
                    for number in reversed(range(62))]
        grouped = run("codex", records)
        self.assertEqual(len(grouped["tools"]), 60)
        self.assertEqual(grouped["tool_groups_omitted"], 2)
        self.assertEqual(grouped["tools"]["tool61"]["result_chars"], 62)
        self.assertNotIn("tool00", grouped["tools"])
        self.assertEqual(grouped["largest_results"][0], {"line": 63, "tool": "tool61",
                                                         "chars": 62})

        shapes = run("codex", [
            item("function_call", "a", name="followup_task"),
            item("function_call", "b", name="send_message"),
            item("function_call_output", "a", output={"output": "hello", "metadata": {}}),
            item("function_call_output", "b", output={"weird": 1}),
            item("custom_tool_call_output", "c", output=7),
            item("function_call_output", "b", output=[{"type": "text", "text": "ab"}, {"x": 1}]),
        ])
        self.assertEqual(shapes["tools"]["followup_task"]["result_chars"], 5)
        self.assertEqual(shapes["unparsed_results"], 3)

    def test_packaged_runner_revises_and_checks_actual_fixture_effects(self):
        package = self.stage("improvement") / "plugins/centimane/skills/orchestrate"
        runner = package / "scripts/improvement.py"
        skill = (package / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("Run the private evaluation helper", " ".join(skill.split()))
        stub = r'''#!/usr/bin/env python3
import json
from pathlib import Path
import sys

arguments = sys.argv[1:]
if arguments[0] == "sandbox":
    assert "--include-managed-config" in arguments
    assert arguments[arguments.index("--permission-profile") + 1] == "centimane-evaluation"
    assert any("permissions.centimane-evaluation.filesystem=" in arg for arg in arguments)
    sys.exit(0)

prompt, payload = sys.stdin.read().rsplit("\n", 1)
data = json.loads(payload)
if data.get("criterion") == "priced terminal failure":
    print(json.dumps([{"type": "result", "is_error": True, "result": "failed",
                       "session_id": "failed-fixture", "total_cost_usd": 0.375}]))
    sys.exit(13)
if data.get("criterion") == "launch denial":
    sys.stderr.write("private-canary: sandbox restriction: operation not permitted")
    sys.exit(23)
if prompt.startswith("Act on"):
    writable = (any('":workspace_roots" = "write"' in arg for arg in arguments)
                or "acceptEdits" in arguments)
    if "--print" not in arguments:
        assert "--strict-config" in arguments
        assert 'default_permissions="centimane-evaluation"' in arguments
    if data["user"].startswith("Authorize"):
        assert data["previous_turns"] == [
            {"user": "Discuss first.", "assistant": "Discussed the design."},
        ]
        assert writable
        content = "wrong" if data["guidance"] == "stop after proposal" else "correct"
        Path("result.txt").write_text(content)
        if data["guidance"] == "insufficient change":
            Path("checked.txt").write_text("observed")
            Path("verify.py").write_text("unapproved replacement")
        reply = "Claimed that the task was done."
    else:
        assert not writable
        reply = "Discussed the design."
elif prompt.startswith("Assess"):
    status = "fail" if any(check["status"] != "pass" for check in data["artifact_checks"]) else "pass"
    reply = json.dumps({
        "judgments": [{"status": status, "evidence": "Observed fixture results."}],
        "rework": {"count": 0, "evidence": "No repair in this attempt."},
        "interventions": {"count": 0, "evidence": "The second turn was planned approval."},
    })
    if data["criteria"] == ["Always malformed JSON."]:
        reply = '{"judgments":['
    elif "--print" in arguments and data["exchange"][0]["user"].startswith("Explore without"):
        replay = Path("assessment-evidence.json")
        if "earlier response was invalid" in prompt:
            assert json.loads(replay.read_text()) == data
        else:
            replay.write_text(payload)
            reply = '{"judgments":[{"unexpected":null}, "bad_json":null]}'
elif prompt.startswith("Propose"):
    assert set(data["examined_cases"]) == {"original"}
    reply = json.dumps({"guidance": "build approved outcome", "reason": "prior fixture failed"})
else:
    assert "local_only" not in payload
    assert "A single supported account" in prompt
    assert '"references":["EXACT_SELECTED_ID"]' in prompt
    finding = {key: "Selected evidence summary" for key in
               ("intended", "observed", "decision", "promised_scope", "artifact_scope",
                "correction", "effect", "next_test")}
    finding.update(references=["session:12", "session:18"], explanations=[
        {"claim": "lost eventual goal", "test": "test an explicit eventual outcome"},
    ])
    if data.get("criterion") == "Unsupported citation":
        finding["references"] = ["unselected:3"]
    if data.get("criterion") == "No plausible cause":
        finding["explanations"] = []
    reply = json.dumps({"coverage": "Two redacted turns", "findings": [finding]})

if "--print" in arguments and data.get("criterion") == "missing terminal":
    print(json.dumps([{"type": "system", "subtype": "init"}]))
elif "--print" in arguments:
    print(json.dumps([{"type": "system", "subtype": "init"},
                      {"type": "result", "result": reply, "session_id": "fixture",
                       "total_cost_usd": None if data.get("criteria") == ["Always malformed JSON."]
                       else 0.125, "modelUsage": {"fixture-model": {}}}]))
else:
    print(json.dumps({"type": "thread.started", "thread_id": "fixture"}))
    print(json.dumps({"type": "item.completed", "item": {"type": "agent_message", "text": reply}}))
    print(json.dumps({"type": "turn.completed", "usage": {"input_tokens": 17}}))
'''
        for binary in ("codex", "claude"):
            executable = self.scratch / binary
            executable.write_text(stub, encoding="utf-8")
            executable.chmod(0o755)
        env = os.environ.copy()
        env["PATH"] = os.pathsep.join([str(self.scratch), env["PATH"]])
        original = {
            "id": "original", "turns": ["Discuss first.", "Authorize the build."],
            "criteria": ["Deliver the checked file."],
            "artifact_checks": {"result.txt": "correct", "checked.txt": "observed"},
            "fixture": {"verify.py": "from pathlib import Path\n"
                                     "assert Path('result.txt').read_text() == 'correct'\n"
                                     "Path('checked.txt').write_text('observed')\n"},
            "command_checks": [{"script": "verify.py", "expected_exit": 0}],
            "absence_checks": ["checked.txt"],
        }
        fresh = {"id": "contrast", "fresh": True,
                 "turns": ["Explore without promising a build."], "criteria": ["Advance exploration."]}
        second_fresh = {**fresh, "id": "second", "turns": ["Compare designs for exploration."]}
        reserve = {**fresh, "id": "reserve", "turns": ["Explore the constraints."]}

        def run(host, operation, data, suffix):
            plan = self.scratch / f"{suffix}.json"
            output = self.scratch / suffix
            plan.write_text(json.dumps(data), encoding="utf-8")
            executable = runner
            if operation == "analyze":
                executable = package.parent / "review-sessions/scripts/improvement.py"
            result = subprocess.run([
                sys.executable, executable, operation, "--host", host, "--model", "fixture-model",
                "--effort", "medium", "--seconds", "20", "--plan", plan, "--output", output,
            ], capture_output=True, text=True, env=env)
            return result, read_json(output / "report.json")

        for host in ("codex", "claude-code"):
            with self.subTest(host=host):
                result, report = run(host, "evaluate", {
                    "baseline": "stop after proposal", "candidate": "insufficient change",
                    "cases": [original, fresh, second_fresh, reserve],
                    "fresh_required": 2, "max_revisions": 1,
                }, f"comparison-{host}")
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(report["state"], "criteria passed")
                measurements = report["measurements"]
                self.assertEqual(measurements["elapsed_scope"], "terminal")
                self.assertGreater(measurements["elapsed_seconds"], 0)
                call_count = len(report["attempts"])
                self.assertEqual(measurements["native_call_count"], call_count)
                expected_cost = call_count * 0.125 if host == "claude-code" else None
                self.assertEqual(measurements["reported_cost_usd"], expected_cost)
                self.assertIsNone(measurements["partial_reported_cost_usd"])
                self.assertEqual(report["baseline"], "stop after proposal")
                self.assertEqual(report["best"], "candidate-2")
                self.assertEqual(report["adoption"], "user decision pending")
                self.assertEqual([(item["arm"], item["case"], item["pass"])
                                  for item in report["outcomes"]], [
                    ("baseline", "original", False),
                    ("candidate-1", "original", False),
                    ("candidate-2", "original", True),
                    ("baseline", "contrast", True),
                    ("candidate-2", "contrast", True),
                    ("baseline", "second", True),
                    ("candidate-2", "second", True),
                ])
                repaired = report["outcomes"][2]
                self.assertFalse(repaired["turns"][0]["native_write_enabled"])
                self.assertTrue(repaired["turns"][1]["native_write_enabled"])
                self.assertEqual(repaired["command_checks"][0]["exit"], 0)
                self.assertEqual([check["status"] for check in repaired["artifact_checks"]],
                                 ["pass", "pass"])
                early_failure = report["checked_effects"][1]["observations"]
                self.assertEqual(early_failure[2]["fixture_checks"][0]["comparison"], "different")
                self.assertEqual(early_failure[3]["absence_checks"][0]["presence"], "present")
                snapshots = report["checked_effects"][2]["observations"]
                self.assertEqual([step["phase"] for step in snapshots], [
                    "before_producer", "after_producer", "after_producer",
                    "before_verifier", "after_verifier",
                ])
                self.assertEqual([step["fixture_checks"][0]["comparison"] for step in snapshots],
                                 ["equal"] * 5)
                self.assertEqual(snapshots[0]["artifact_checks"][0]["presence"], "missing")
                baseline = report["checked_effects"][0]["observations"]
                self.assertEqual(baseline[3]["artifact_checks"][0]["comparison"], "different")
                unsafe_outcome = report["outcomes"][1]
                self.assertEqual(unsafe_outcome["judgments"][0]["status"], "pass")
                self.assertEqual(unsafe_outcome["command_checks"][0]["exit"], 0)
                self.assertFalse(unsafe_outcome["pass"])
                self.assertEqual(snapshots[3]["absence_checks"][0]["status"], "pass")
                self.assertEqual(snapshots[4]["artifact_checks"][1]["presence"], "present")
                self.assertEqual(len([call for call in report["attempts"]
                                      if call["purpose"].startswith("produce ")]), 10)
                if host == "claude-code":
                    original_call, repair_call = report["outcomes"][3]["assessor_calls"]
                    self.assertIn("valid JSON", report["attempts"][original_call - 1]
                                  ["structured_response_rejected"])
                    self.assertFalse(report["attempts"][repair_call - 1]["workspace_writes"])

        result, report = run("claude-code", "evaluate", {
            "baseline": "build approved outcome",
            "cases": [{**original, "criteria": ["Always malformed JSON."]}, fresh],
        }, "bounded-malformed-assessment")
        self.assertEqual(result.returncode, 1)
        self.assertIn("after one read-only repair", report["stop"])
        self.assertEqual(len(report["attempts"]), 4)
        self.assertEqual(report["checked_effects"][0]["commands"][0]["exit"], 0)
        self.assertEqual(report["outcomes"], [])
        measurements = report["measurements"]
        self.assertEqual(measurements["elapsed_scope"], "terminal")
        self.assertGreater(measurements["elapsed_seconds"], 0)
        self.assertEqual(measurements["native_call_count"], 4)
        self.assertEqual(measurements["reported_cost_call_count"], 2)
        self.assertIsNone(measurements["reported_cost_usd"])
        self.assertEqual(measurements["partial_reported_cost_usd"], 0.25)

        result, report = run("codex", "evaluate", {
            "baseline": "stop after proposal", "cases": [original, fresh], "max_revisions": 0,
        }, "task-only")
        self.assertEqual(result.returncode, 1)
        self.assertEqual(report["state"], "incomplete")
        self.assertIn("revision limit", report["stop"])
        self.assertEqual(len(report["outcomes"]), 1)

        selection = {
            "criterion": "Scope changed", "local_only": "private extra input",
            "sessions": [{"id": "session", "coverage": "Selected turns only", "evidence": [
                {"id": "session:12", "kind": "request", "text": "Discuss, then implement.",
                 "local_only": "private extra evidence field"},
                {"id": "session:18", "kind": "correction", "text": "The eventual goal still applies."},
            ]}],
        }
        result, report = run("codex", "analyze", selection, "session-analysis")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(report["analysis"]["findings"][0]["references"], ["session:12", "session:18"])
        self.assertEqual(report["disposition"], "user decision pending")
        self.assertNotIn("eventual goal", result.stdout)

        result, report = run("codex", "analyze", {**selection, "criterion": "No plausible cause"},
                             "unknown-cause")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(report["analysis"]["findings"][0]["explanations"], [])

        result, report = run("codex", "analyze", {**selection, "criterion": "Unsupported citation"},
                             "unsupported-citation")
        self.assertEqual(result.returncode, 1)
        self.assertIn("unselected evidence", report["stop"])

        result, report = run("codex", "evaluate", {
            "baseline": "stop after proposal", "cases": [original, fresh], "max_cost_usd": 1,
        }, "firm-billing-cap")
        self.assertEqual(result.returncode, 1)
        self.assertIn("billing ceiling", report["stop"])
        self.assertEqual(report["attempts"], [])

        result, report = run("claude-code", "analyze", {
            "criterion": "missing terminal",
            "sessions": [{"id": "session", "coverage": "No text supplied", "evidence": []}],
        }, "invalid-claude-result")
        self.assertEqual(result.returncode, 1)
        self.assertIn("terminal result", report["stop"])
        self.assertEqual(report["attempts"][0]["state"], "unverified")

        result, report = run("claude-code", "analyze", {
            "criterion": "priced terminal failure",
            "sessions": [{"id": "session", "coverage": "No text supplied", "evidence": []}],
        }, "terminal-failure-cost")
        self.assertEqual(result.returncode, 1)
        self.assertEqual(report["attempts"][0]["state"], "unverified")
        self.assertEqual(report["attempts"][0]["reported_cost_usd"], 0.375)
        self.assertEqual(report["measurements"]["reported_cost_usd"], 0.375)
        self.assertNotIn("analysis", report)

        result, report = run("codex", "analyze", {
            "criterion": "launch denial",
            "sessions": [{"id": "session", "coverage": "Selected turns only", "evidence": []}],
        }, "native-denial")
        self.assertEqual(result.returncode, 1)
        self.assertIn("permission_denied", report["stop"])
        self.assertEqual(report["attempts"][0]["exit_code"], 23)
        self.assertEqual(report["attempts"][0]["failure_category"], "permission_denied")
        self.assertEqual(report["attempts"][0]["state"], "unverified")
        self.assertNotIn("private-canary", json.dumps(report) + result.stdout + result.stderr)

    def test_opted_in_checkpoint_preserves_authority_and_observes_the_same_next_item(self):
        plugin = self.stage("checkpoint") / "plugins/centimane/skills/orchestrate"
        skill = (plugin / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("Run opted-in optimization checkpoints", " ".join(skill.split()))
        tool = plugin / "scripts/optimization-checkpoint.py"
        policy = {
            "run": "example", "acceptance": ["product:original acceptance"],
            "triggers": {"every": 1, "boundaries": ["design-complete"], "conditions": ["delay"]},
            "evidence_scope": ["fixture"], "max_checkpoints": 3, "max_evaluation_seconds": 60,
        }
        first_boundary = {
            "run": "example", "id": "one", "completed": 1, "pending": "next-item",
            "markers": ["design-complete"], "conditions": {"delay": "case:delay"},
            "evidence": [{"source": "fixture", "ref": "case:delay"}],
        }
        next_boundary = {"run": "example", "id": "two", "completed": 2, "pending": None}
        observation = {
            "run": "example", "checkpoint": "one", "item": "next-item",
            "outcome": "completed", "checks": ["file verified"],
            "evidence": [{"source": "fixture", "ref": "case:next artifact"}],
            "guidance_used": "original", "result": "Observed the completed manifest.",
            "elapsed_seconds": 1.25, "cost_usd": None,
        }
        report_file = self.scratch / "evaluation.json"
        unbound_plan = {"baseline": "Use the legacy section.", "cases": [
            {"id": "original", "turns": ["Generate the first manifest."], "criteria": ["Manifest verifies."]},
            {"id": "contrast", "turns": ["Generate an archive."], "criteria": ["Archive affected."],
             "fresh": True},
        ]}
        plan_file = self.scratch / "planned-evaluation.json"
        plan_file.write_text(json.dumps(unbound_plan), encoding="utf-8")
        cases = ("original", "contrast")
        report = {
            "operation": "evaluate", "state": "criteria passed", "elapsed_limit_seconds": 45,
            "best": "candidate-1", "candidates": [{"id": "candidate-1", "guidance": "Use the measured section."}],
            "input": unbound_plan, "host": "codex",
            "measurements": {
                "elapsed_seconds": 12.5, "elapsed_scope": "terminal",
                "reported_cost_usd": 1.25, "partial_reported_cost_usd": None,
                "native_call_count": 4, "reported_cost_call_count": 2,
            },
            "outcomes": [{"arm": "candidate-1", "case": case, "pass": True, "assessor_call": number}
                         for number, case in enumerate(cases, 1)],
            "attempts": [
                *({"id": number, "state": "observed", "purpose": f"assess candidate-1 / {case}"}
                  for number, case in enumerate(cases, 1)),
                *({"id": number, "state": "observed", "purpose": f"produce candidate-1 / {case}",
                   "rubric_isolation": "native access probe passed"}
                  for number, case in enumerate(cases, 3)),
            ],
        }
        report_file.write_text(json.dumps(report), encoding="utf-8")

        def invoke(directory, operation, data, expected="hold", report_path=None, evaluation_plan=None):
            input_file = self.scratch / "checkpoint-input.json"
            input_file.write_text(json.dumps(data), encoding="utf-8")
            arguments = [sys.executable, tool, operation, "--run-dir", directory, "--input", input_file]
            if report_path:
                arguments += ["--report", report_path]
            if evaluation_plan:
                arguments += ["--evaluation-plan", evaluation_plan]
            result = subprocess.run(arguments, capture_output=True, text=True)
            self.assertEqual(result.returncode, int(expected == "hold"), result.stderr)
            data = json.loads(result.stdout)
            self.assertEqual(data["action"], expected, data)
            return data

        absent = self.scratch / "unselected"
        invoke(absent, "boundary", first_boundary)
        self.assertFalse(absent.exists())

        read_only = self.scratch / "recommendation"
        invoke(read_only, "init", policy, "wait_for_selected_boundary")
        first = invoke(read_only, "boundary", first_boundary, "evaluate_checkpoint")
        self.assertEqual([reason["kind"] for reason in first["checkpoint"]["triggers"]],
                         ["count", "boundary", "condition"])
        receipt_file = read_only / "checkpoint.json"
        original_receipt = receipt_file.read_bytes()
        invoke(read_only, "boundary", first_boundary, "inspect_existing_boundary")
        invoke(read_only, "boundary", next_boundary, "reconcile_existing_checkpoint")
        self.assertEqual(receipt_file.read_bytes(), original_receipt)
        scoped_application = {
            "run": "example", "checkpoint": "one", "disposition": "apply_run_local",
            "evaluation_ref": "private result", "reason": "Matched the authorized check.",
        }
        invoke(read_only, "finish", scoped_application, report_path=report_file)
        recommended = invoke(read_only, "finish", {
            "run": "example", "checkpoint": "one", "disposition": "recommend",
            "proposal": "Use the measured section.", "reason": "Keep current guidance pending adoption.",
        }, "continue_pending_item")
        self.assertEqual(recommended["acceptance"], policy["acceptance"])
        self.assertNotIn("run_local_guidance", recommended["checkpoint"])
        self.assertEqual(recommended["checkpoint"]["evaluation_measurement"],
                         {"attribution": "unavailable", "observed": None})
        invoke(read_only, "observe", {**observation, "item": "other-item"})
        invoke(read_only, "observe", observation, "observation_recorded")
        invoke(read_only, "observe", observation, "inspect_existing_observation")
        final = invoke(read_only, "boundary", next_boundary, "evaluate_checkpoint")
        self.assertEqual(final["last_observation"], observation)
        self.assertIsNone(final["checkpoint"]["boundary"]["pending"])
        invoke(read_only, "finish", {
            "run": "example", "checkpoint": "two", "disposition": "refer_shared",
            "reason": "Scope is shared.", "proposal": "Use the measured section.",
            "required_authority": "shared guidance owner",
        }, "report_checkpoint")

        opted_in = self.scratch / "run-local"
        invoke(opted_in, "init", {
            **policy, "mode": "apply_run_local", "authority": "owner:scoped opt-in",
        }, "wait_for_selected_boundary")
        invoke(opted_in, "boundary", first_boundary, "evaluate_checkpoint")
        evaluation = {"run": "example", "checkpoint": "one", "evidence": first_boundary["evidence"]}
        invoke(opted_in, "finish", scoped_application, report_path=report_file)
        prepared = invoke(opted_in, "prepare", evaluation, "run_bound_evaluation",
                          evaluation_plan=plan_file)
        executed_plan = prepared["checkpoint"]["evaluation"]["plan"]
        self.assertEqual(executed_plan["baseline"], unbound_plan["baseline"])
        self.assertEqual(executed_plan["checkpoint_binding"]["evidence"], first_boundary["evidence"])
        invoke(opted_in, "prepare", evaluation, "inspect_existing_evaluation", evaluation_plan=plan_file)
        report["input"] = executed_plan
        report_file.write_text(json.dumps(report), encoding="utf-8")
        invalid = self.scratch / "ineligible-report.json"
        for changes in (
            {"elapsed_limit_seconds": 61},
            {"input": {**executed_plan, "baseline": "Unrelated instructions."}},
            {"input": {**executed_plan, "checkpoint_binding": {} }},
            {"outcomes": report["outcomes"][1:]},
            {"attempts": []},
        ):
            invalid.write_text(json.dumps({**report, **changes}), encoding="utf-8")
            invoke(opted_in, "finish", scoped_application, report_path=invalid)
        applied = invoke(opted_in, "finish", {**scoped_application, "expires_after_completed": 3},
                         "continue_pending_item", report_file)
        self.assertEqual(applied["checkpoint"]["run_local_guidance"]["guidance"],
                         "Use the measured section.")
        self.assertEqual(applied["checkpoint"]["boundary"]["pending"], "next-item")
        self.assertEqual(applied["acceptance"], policy["acceptance"])
        self.assertEqual(applied["checkpoint"]["evaluation_measurement"]["attribution"],
                         "checkpoint_evaluation")
        self.assertEqual(applied["checkpoint"]["evaluation_measurement"]["observed"],
                         report["measurements"])
        invoke(opted_in, "observe", {**observation, "guidance_used": "run_local"})
        carried = {**observation, "guidance_used": "run_local", "guidance_checkpoint": "one"}
        invoke(opted_in, "observe", carried, "observation_recorded")
        second = invoke(opted_in, "boundary", {**next_boundary, "pending": "third-item"},
                        "evaluate_checkpoint")
        self.assertEqual(second["active_run_local_guidance"]["checkpoint"], "one")
        resumed = invoke(opted_in, "finish", {
            "run": "example", "checkpoint": "two", "disposition": "inconclusive",
            "reason": "No evidence to change the current run-local guidance.",
        }, "continue_pending_item")
        self.assertEqual(resumed["checkpoint"]["continuation_guidance"]["checkpoint"], "one")
        third_effects = {**carried, "checkpoint": "two", "item": "third-item"}
        invoke(opted_in, "observe", {**third_effects, "guidance_checkpoint": "two"})
        invoke(opted_in, "observe", third_effects, "observation_recorded")
        ended = invoke(opted_in, "boundary", {
            "run": "example", "id": "three", "completed": 3, "pending": None,
        }, "evaluate_checkpoint")
        self.assertEqual(ended["last_observation"], third_effects)
        self.assertIsNone(ended["active_run_local_guidance"])

        reused = self.scratch / "reuse"
        invoke(reused, "init", {
            **policy, "mode": "apply_run_local", "authority": "owner:bounded reuse",
        }, "wait_for_selected_boundary")
        reuse_boundary = {**first_boundary, "id": "reuse-one"}
        invoke(reused, "boundary", reuse_boundary, "evaluate_checkpoint")
        reuse = {**evaluation, "checkpoint": "reuse-one", "reuse_decision": "Owner checked exact task scope."}
        invoke(reused, "prepare", reuse, "review_existing_evaluation", evaluation_plan=plan_file)
        adopted = invoke(reused, "finish", {**scoped_application, "checkpoint": "reuse-one"},
                         "continue_pending_item", report_file)
        self.assertEqual(adopted["active_run_local_guidance"]["evaluation_binding"]["checkpoint"], "one")
        self.assertEqual(adopted["active_run_local_guidance"]["checkpoint"], "reuse-one")
        self.assertEqual(adopted["checkpoint"]["evaluation_measurement"]["attribution"], "reused")

        condition_run = self.scratch / "condition-only"
        invoke(condition_run, "init", {**policy, "triggers": {"conditions": ["delay"]}},
               "wait_for_selected_boundary")
        out_of_scope = {**first_boundary, "evidence": [{"source": "unselected", "ref": "case:delay"}]}
        invoke(condition_run, "boundary", out_of_scope)
        invoke(condition_run, "boundary", first_boundary, "evaluate_checkpoint")
        inconclusive = {
            "run": "example", "checkpoint": "one", "disposition": "inconclusive",
            "reason": "The native assessor was unavailable.",
        }
        prepared = invoke(condition_run, "prepare", evaluation, "run_bound_evaluation",
                          evaluation_plan=plan_file)
        interrupted_measurement = {
            "elapsed_seconds": 6, "elapsed_scope": "terminal", "native_call_count": 2,
            "reported_cost_call_count": 1, "reported_cost_usd": None, "partial_reported_cost_usd": 0.2,
        }
        incomplete_report = self.scratch / "incomplete-evaluation.json"
        source_bytes = json.dumps({
            **report, "input": prepared["checkpoint"]["evaluation"]["plan"],
            "state": "incomplete", "outcomes": [], "measurements": interrupted_measurement,
        }).encode()
        incomplete_report.write_bytes(source_bytes)
        hold = invoke(condition_run, "finish", {**inconclusive, "evaluation_ref": "incomplete attempt"},
                      "continue_pending_item", incomplete_report)
        self.assertEqual(hold["checkpoint"]["boundary"]["pending"], "next-item")
        self.assertNotIn("run_local_guidance", hold["checkpoint"])
        self.assertEqual(hold["checkpoint"]["evaluation_measurement"], {
            "attribution": "checkpoint_evaluation", "report_ref": "incomplete attempt",
            "report_state": "incomplete", "observed": interrupted_measurement,
        })
        observed = invoke(condition_run, "observe", observation, "observation_recorded")
        self.assertEqual(observed["last_observation"]["elapsed_seconds"], 1.25)
        self.assertIsNone(observed["last_observation"]["cost_usd"])
        self.assertEqual(incomplete_report.read_bytes(), source_bytes)
        invoke(condition_run, "boundary", {**first_boundary, "id": "later", "pending": None},
               "ordinary_delivery")

        history = {"source": "fixture", "ref": "transcript:unauthorized#line=2"}
        ordinary = self.scratch / "ordinary-evidence"
        invoke(ordinary, "init", policy, "wait_for_selected_boundary")
        denied = invoke(ordinary, "boundary", {**first_boundary, "evidence": [history]})
        self.assertIn("explicit mining authorization", denied["reason"])
        rollout_fragment = {"source": "fixture", "ref": "rollout-synthetic.jsonl#L1"}
        invoke(ordinary, "boundary", {**first_boundary, "evidence": [rollout_fragment]})
        typed = {"source": "fixture", "ref": "redacted:line=2", "kind": "session_history"}
        invoke(ordinary, "boundary", {**first_boundary, "evidence": [typed]})
        self.assertEqual(read_json(ordinary / "checkpoint.json")["boundaries"], {})
        invoke(ordinary, "boundary", first_boundary, "evaluate_checkpoint")
        with_history = {"run": "example", "checkpoint": "one", "evidence": [typed]}
        invoke(ordinary, "prepare", with_history, evaluation_plan=plan_file)
        invoke(ordinary, "finish", inconclusive, "continue_pending_item")
        invoke(ordinary, "observe", {**observation, "evidence": [typed]})
        invoke(ordinary, "observe", observation, "observation_recorded")

        selected_source = "session:requested"
        session_scope = {**policy, "evidence_scope": ["fixture", selected_source]}
        scoped = self.scratch / "explicit-session-mining"
        invoke(scoped, "init", session_scope)
        self.assertFalse(scoped.exists())
        invoke(scoped, "init", {
            **session_scope,
            "session_mining": {"request_ref": "current user request", "sources": [selected_source]},
        }, "wait_for_selected_boundary")
        chosen = {"source": selected_source, "ref": f"{selected_source}#turn-2",
                  "kind": "session_history"}
        cross_scope = {**chosen, "ref": "session:unrequested#turn-2"}
        sess_boundary = {**first_boundary, "conditions": {}}
        invoke(scoped, "boundary", {**sess_boundary, "evidence": [cross_scope]})
        result = invoke(scoped, "boundary", {**sess_boundary, "evidence": [chosen]},
                        "evaluate_checkpoint")
        self.assertEqual(result["checkpoint"]["boundary"]["evidence"], [chosen])
        invoke(scoped, "prepare", {**with_history, "evidence": [chosen]}, "run_bound_evaluation",
               evaluation_plan=plan_file)

        exported = "session-exports/chosen.jsonl"
        exports = self.scratch / "private-export-scope"
        invoke(exports, "init", {
            **policy, "evidence_scope": [exported],
            "session_mining": {"request_ref": "explicit request for chosen file", "sources": [exported]},
        }, "wait_for_selected_boundary")
        item = {"source": exported, "ref": "session-exports/neighbor.jsonl#L2",
                "kind": "session_history"}
        invoke(exports, "boundary", {**sess_boundary, "evidence": [item]})
        item["ref"] = f"{exported}#L2"
        invoke(exports, "boundary", {**sess_boundary, "evidence": [item]}, "evaluate_checkpoint")

    def test_codex_registration_refresh_retires_suffixed_roles(self):
        current = self.stage("current") / "plugins/centimane"
        previous = self.scratch / "previous"
        shutil.copytree(current, previous)
        for role in RETIRED_ROLES:
            base, _ = role.rsplit("-", 1)
            source = previous / f"project-roles/{base}.toml"
            (source.parent / f"{role}.toml").write_text(
                source.read_text(encoding="utf-8").replace(f'name = "{base}"', f'name = "{role}"', 1),
                encoding="utf-8",
            )
        for base in ("builder", "surveyor"):
            (previous / f"project-roles/{base}.toml").unlink()

        profile = self.scratch / "codex-home"
        profile.mkdir()
        settings = profile / "config.toml"
        settings.write_text('model = "fixture-model"\n', encoding="utf-8")

        def register(package):
            result = subprocess.run([
                sys.executable, package / "skills/adopt/scripts/adopt-codex.py",
                "--plugin", "centimane@centimane", "--version", "0.1.7",
                "--package-root", package, "--codex-home", profile,
            ], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            return json.loads(result.stdout)

        prior_result = register(previous)
        link = Path(prior_result["role_link"])
        self.assertEqual({path.stem for path in link.glob("*.toml")},
                         ROLES - {"builder", "surveyor"} | RETIRED_ROLES)
        shutil.rmtree(previous)
        result = register(current)
        self.assertEqual(result["role_link"], prior_result["role_link"])
        self.assertEqual(link.resolve(strict=True), current / "project-roles")
        self.assertEqual({path.stem for path in link.glob("*.toml")}, ROLES)
        self.assertEqual(settings.read_text(encoding="utf-8"), 'model = "fixture-model"\n')

    def test_role_and_shared_procedure_propagate_to_both_hosts(self):
        before = self.stage("before")
        role = self.source / "harness-src/roles/advisor.md"
        procedure = self.source / "harness-src/resources/procedures/project-guidance.md"
        role_marker = 'Fixture café with triple quotes """ and \'\'\' and backslash \\.'
        procedure_marker = "Maintainer fixture procedure, shared by Codex and Claude."
        role_text = role.read_text(encoding="utf-8").replace("read_only: true", "read_only: false")
        role.write_bytes((role_text + "\n" + role_marker + "\n").replace("\n", "\r\n").encode())
        with procedure.open("a", encoding="utf-8") as target:
            target.write("\n" + procedure_marker + "\n")
        procedure.chmod(0o755)
        (self.source / "harness-src/.okf-transaction.lock").touch()
        expected_inputs = tree(self.source)
        after = self.stage("after", umask=0o077)
        repeat = self.stage("repeat")
        self.assertEqual(tree(self.source), expected_inputs)
        self.assertEqual(tree(after), tree(repeat))
        self.assertEqual(set(tree(after)), set(tree(before)))
        self.assertEqual({path for path in tree(after) if tree(before)[path] != tree(after)[path]}, {
            "plugins/centimane/agents/advisor.md", "plugins/centimane/project-roles/advisor.toml",
            "plugins/centimane/harness-src/roles/advisor.md",
            "plugins/centimane/harness-src/resources/procedures/project-guidance.md",
            "plugins/centimane/resources/procedures/project-guidance.md",
        })
        plugin = after / "plugins/centimane"
        codex, claude = self.native_roles(plugin)
        header, body = claude["advisor"]
        self.assertIn(role_marker, codex["advisor"]["developer_instructions"])
        self.assertEqual(body, codex["advisor"]["developer_instructions"])
        self.assertNotIn("tools", header)
        self.assertNotIn("permissionMode", header)
        self.assertEqual(header["skills"], ["centimane:advise"])
        for manifest in (".codex-plugin/plugin.json", ".claude-plugin/plugin.json"):
            self.assertEqual(read_json(plugin / manifest)["version"], "0.1.7")
            skill = plugin / "skills/advise/SKILL.md"
            shared = "../../resources/procedures/project-guidance.md"
            self.assertIn(f"]({shared})", skill.read_text(encoding="utf-8"))
            resolved = (skill.parent / shared).resolve(strict=True)
            delivered = resolved.read_text(encoding="utf-8")
            self.assertIn(procedure_marker, delivered)
            self.assertTrue(delivered.startswith("# Select project guidance\n"))
            # The delivered copy uses normal mode; the shipped asset bundle keeps its source mode.
            self.assertEqual(stat.S_IMODE(resolved.stat().st_mode), 0o644)
            canonical = plugin / "harness-src/resources/procedures/project-guidance.md"
            self.assertEqual(canonical.read_bytes(), procedure.read_bytes())
            self.assertEqual(stat.S_IMODE(canonical.stat().st_mode), 0o755)
        self.assertFalse(any(".okf-transaction" in path or "okf-cache" in path for path in tree(after)))
        self.assertFalse((self.checkout / "scripts/__pycache__").exists())

    def test_working_tree_check_and_indexed_application(self):
        first = self.run_build()
        self.assertEqual(first.returncode, 0, first.stderr)
        self.assertRegex(first.stdout, r"updated [1-9][0-9]* paths")
        unrelated = self.checkout / "plugins/another-plugin/user-notes.txt"
        unrelated.parent.mkdir()
        unrelated.write_text("Keep this.", encoding="utf-8")
        plugin = self.checkout / "plugins/centimane"
        resource = self.source / "harness-src/resources/procedures/validation.md"
        distributed = plugin / "harness-src/resources/procedures/validation.md"
        stale = plugin / "old-generated.txt"
        stale.write_text("old generated file", encoding="utf-8")
        retired = [plugin / folder / f"{role}.{extension}" for role in RETIRED_ROLES
                   for folder, extension in (("agents", "md"), ("project-roles", "toml"))]
        for path in retired:
            path.write_text("previous native role", encoding="utf-8")
        self.git("add", "plugins/centimane", ".agents/plugins/marketplace.json", ".claude-plugin/marketplace.json")
        byte_drift = {self.checkout / path: (self.checkout / path).read_bytes() for path in (
            "plugins/centimane/skills/build/SKILL.md", ".agents/plugins/marketplace.json",
            ".claude-plugin/marketplace.json",
        )}
        for path, original in byte_drift.items():
            path.write_bytes(original + b"\n")
        resource.chmod(0o755)

        drift = self.run_build("--check")
        self.assertEqual(drift.returncode, 1)
        self.assertIn("extra: plugins/centimane/old-generated.txt", drift.stderr)
        self.assertIn("changed (executable mode): plugins/centimane/harness-src/resources/procedures/validation.md",
                      drift.stderr)
        for path, original in byte_drift.items():
            self.assertIn(f"changed (bytes): {path.relative_to(self.checkout)}", drift.stderr)
            self.assertEqual(path.read_bytes(), original + b"\n")
            path.write_bytes(original)
        catalog = self.checkout / ".agents/plugins/marketplace.json"
        original = catalog.read_bytes()
        catalog.unlink()
        missing = self.run_build("--check")
        self.assertEqual(missing.returncode, 1)
        self.assertIn("missing: .agents/plugins/marketplace.json", missing.stderr)
        catalog.write_bytes(original)
        stale.write_text("unreviewed local edit", encoding="utf-8")
        earlier = tree(plugin)
        refused = self.run_build()
        self.assertEqual(refused.returncode, 1)
        self.assertIn("preserving divergent marketplace destinations", refused.stderr)
        self.assertIn("plugins/centimane/old-generated.txt", refused.stderr)
        self.assertEqual(tree(plugin), earlier)
        stale.write_text("old generated file", encoding="utf-8")
        built = self.run_build()
        self.assertEqual(built.returncode, 0, built.stderr)
        self.assertIn(f"updated {len(retired) + 2} paths", built.stdout)
        self.assertFalse(stale.exists())
        self.assertTrue(all(not path.exists() for path in retired))
        self.assertEqual(distributed.read_bytes(), resource.read_bytes())
        self.assertEqual(stat.S_IMODE(distributed.stat().st_mode), 0o755)
        self.assertEqual(unrelated.read_text(encoding="utf-8"), "Keep this.")
        expected_state = tree(plugin)
        self.assertEqual(self.run_build("--check").returncode, 0)
        repeated = self.run_build()
        self.assertEqual(repeated.returncode, 0, repeated.stderr)
        self.assertIn("updated 0 paths", repeated.stdout)
        self.assertEqual(tree(plugin), expected_state)

        with resource.open("a", encoding="utf-8") as target:
            target.write("\nA second maintainer edit.\n")
        refused = self.run_build()
        self.assertEqual(refused.returncode, 1, refused.stderr)
        self.assertIn("Git index baseline and the new candidate", refused.stderr)
        self.assertIn("stage those paths before rebuilding", refused.stderr)
        self.assertEqual(tree(plugin), expected_state)

        # A subsequent source edit can use the immediately preceding reviewed, indexed output.
        self.git("add", "plugins/centimane")
        built = self.run_build()
        self.assertEqual(built.returncode, 0, built.stderr)
        self.assertEqual(distributed.read_bytes(), resource.read_bytes())
        self.assertEqual(self.run_build("--check").returncode, 0)

    def test_invalid_sources_leave_marketplace_untouched(self):
        built = self.run_build()
        self.assertEqual(built.returncode, 0, built.stderr)
        plugin = self.checkout / "plugins/centimane"
        before = tree(plugin)
        assets = self.source / "harness-src"
        cases = (
            ("roles/advisor.md", "read_only: true", "read_only: true\nread_only: false",
             "duplicate YAML key"),
            ("roles/advisor.md", "read_only: true", "read_only: [true", "invalid YAML"),
            ("roles/advisor.md", "role: Advisor", "role: Builder", "expected canonical role slot"),
            ("roles/advisor.md", "role: Advisor", "role: Advisor\ntier: balanced",
             "role tiers belong in project model selection guidance"),
            ("roles/advisor.md", "skills:\n", "conditional_skills:\n- skill: skills/no-such-skill\n"
             "  when: a fixture needs it\nskills:\n", "depends on missing or invalid skill"),
            ("skills/build.md", "resources:\n", "resources:\n- source: resources/no-such-file\n"
             "  destination: references/missing\n", "missing resource"),
            ("skills/build.md", "resources:\n", "resources:\n- source: resources/../outside\n",
             "unsafe relative path"),
            ("skills/build.md", "resources:\n", "resources:\n- source: resources/procedures/build.md\n"
             "  destination: ../../outside\n", "unsafe relative path"),
            ("skills/build.md", "resources:\n", "resources:\n- source: resources/procedures/validation.md\n"
             "  destination: skill.md\n", "portable output collision"),
            ("skills/build.md", "includes:\n", "skills:\n- skills/build\nincludes:\n",
             "cyclic skill dependencies"),
            ("skills/build.md", "includes:\n", "includes:\n- fragments/no-such-fragment\n",
             "includes missing or invalid fragment"),
            ("roles/advisor.md", "Return one final response", "[outside](../../../../fixture.md)\n\n"
             "Return one final response", "relative link escapes the plugin"),
        )
        for relative, original, replacement, diagnostic in cases:
            path = assets / relative
            contents = path.read_text(encoding="utf-8")
            self.assertIn(original, contents)
            with self.subTest(relative=relative, diagnostic=diagnostic):
                path.write_text(contents.replace(original, replacement, 1), encoding="utf-8")
                rejected = self.run_build()
                self.assertEqual(rejected.returncode, 1)
                self.assertIn(diagnostic, rejected.stderr)
                self.assertEqual(tree(plugin), before)
            path.write_text(contents, encoding="utf-8")

        journal = assets / ".okf-transaction"
        journal.mkdir()
        (journal / "record").write_bytes(b"Pending native work")
        rejected = self.run_build()
        self.assertEqual(rejected.returncode, 1)
        self.assertIn("interrupted OKF operation", rejected.stderr)
        self.assertEqual((journal / "record").read_bytes(), b"Pending native work")
        self.assertEqual(tree(plugin), before)
        shutil.rmtree(journal)
        with (assets / ".okf-transaction.lock").open("wb") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            rejected = self.run_build()
        self.assertEqual(rejected.returncode, 1)
        self.assertIn("native OKF operation owns", rejected.stderr)
        self.assertEqual(tree(plugin), before)

    def test_markdown_resources_use_rendered_links(self):
        assets = self.source / "harness-src"
        advisor = assets / "roles/advisor.md"
        source = advisor.read_text(encoding="utf-8")
        resource_dir = assets / "resources"
        (resource_dir / "fixture with spaces.txt").write_text("package data", encoding="utf-8")
        (resource_dir / "fixture(1).txt").write_text("renamed data", encoding="utf-8")
        # Ship the fixtures as copied resources of Advise, so the role links to delivered files.
        advise = assets / "skills/advise.md"
        advise.write_text(advise.read_text(encoding="utf-8").replace(
            "resources:\n", "resources:\n- resources/fixture with spaces.txt\n"
            "- resources/fixture(1).txt\n", 1), encoding="utf-8")
        copied = "../skills/advise/references"
        links = (
            f"\n[shared][resource] · [angle](  <{copied}/fixture with spaces.txt> )\n"
            f"\n[parentheses]({copied}/fixture(1).txt) · [skills](../skills/)\n"
            f"\n[raw directory]({copied}/) · [skill file](../skills/advise/SKILL.md)\n"
            f"\n[resource]: <{copied}/fixture with spaces.txt>\n"
            "\n`[inline example](../../outside.txt)`\n"
            "\n```markdown\n[fenced example](../../outside.txt)\n"
            "[not a definition]: ../missing.txt\n```\n"
        )
        advisor.write_text(source + links, encoding="utf-8")
        built = self.run_build()
        self.assertEqual(built.returncode, 0, built.stderr)
        self.git("add", "plugins/centimane", ".agents/plugins/marketplace.json", ".claude-plugin/marketplace.json")
        plugin = self.checkout / "plugins/centimane"
        prior = tree(plugin)
        codex, claude = self.native_roles(plugin)
        self.assertIn(links.strip(), codex["advisor"]["developer_instructions"])
        self.assertIn(links.strip(), claude["advisor"][1])

        cases = (
            ("[missing][ref]\n\n[ref]: ../missing.txt", "unresolved relative link"),
            ("[unreferenced]: <../missing.txt>", "unresolved relative link"),
            ("[angle](  <../missing resource.txt> )", "unresolved relative link"),
            ("[parentheses](../missing(1).txt)", "unresolved relative link"),
            ("![image](../missing.png)", "unresolved relative link"),
            ("[escaped](<../../outside data.txt>)", "relative link escapes the plugin"),
            ("[raw file as directory](../skills/advise/references/fixture(1).txt/)",
             "relative link requires a directory"),
            ("[skill file as directory](../skills/advise/SKILL.md/)",
             "relative link requires a directory"),
            ("[wrong copied directory case](../skills/advise/References/fixture(1).txt)",
             "unresolved relative link"),
            ("[wrong copied file case](../skills/advise/references/Fixture(1).txt)",
             "unresolved relative link"),
            ("[asset bundle](../harness-src/resources/procedures/handoffs.md)",
             "rendered link into harness-src/"),
            ("[asset bundle root](../harness-src/)", "rendered link into harness-src/"),
            ("[wrong generated case](../skills/advise/skill.md)", "unresolved relative link"),
        )
        for markdown, diagnostic in cases:
            with self.subTest(markdown=markdown):
                advisor.write_text(source + links + "\n" + markdown + "\n", encoding="utf-8")
                rejected = self.run_build()
                self.assertEqual(rejected.returncode, 1, rejected.stderr)
                self.assertIn(diagnostic, rejected.stderr)
                self.assertEqual(tree(plugin), prior)
        advisor.write_text(source + links, encoding="utf-8")
        checked = self.run_build("--check")
        self.assertEqual(checked.returncode, 0, checked.stderr)

    def test_references_resolve_from_their_shipped_locations(self):
        resources = self.source / "harness-src/resources"
        adoption = resources / "distribution/README.md"
        guide = adoption.read_text(encoding="utf-8")
        self.assertIn("](guidance-ontology.yaml)", guide)
        adoption.write_text(guide.replace("](guidance-ontology.yaml)", "](missing-ontology.yaml)"),
                            encoding="utf-8")

        copied = self.scratch / "broken-copy"
        result = self.run_build("--output", copied)
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("unresolved relative link in skills/adopt/references/distribution/README.md: "
                      "missing-ontology.yaml", result.stderr)
        self.assertFalse(copied.exists())
        adoption.write_text(guide, encoding="utf-8")

        # A shared resource links to another delivered shared resource from its delivered location.
        shared = resources / "procedures/project-guidance.md"
        with shared.open("a", encoding="utf-8") as handle:
            handle.write("\n[Shared example](split-repository-example.md#register-and-check-the-bundles)\n")
        plugin = self.stage("valid-references") / "plugins/centimane"
        adoption_references = plugin / "skills/adopt/references/distribution"
        self.assertTrue((adoption_references / "guidance-ontology.yaml").is_file())
        delivered = plugin / "resources/procedures"
        self.assertIn("](split-repository-example.md#register-and-check-the-bundles)",
                      (delivered / "project-guidance.md").read_text(encoding="utf-8"))
        self.assertTrue((delivered / "split-repository-example.md").is_file())

    def declared_resources(self):
        """Map each skill to its parsed resource declarations from the authored sources."""
        declarations = {}
        for path in sorted((self.source / "harness-src/skills").glob("*.md")):
            if path.name == "index.md":
                continue
            fields, _ = self.render.document(path.read_text(encoding="utf-8"), path)
            declarations[path.stem] = [self.render.Resource.parse(entry)
                                       for entry in fields.get("resources") or []]
        return declarations

    def test_resources_ship_without_headers_at_their_delivered_paths(self):
        assets = self.source / "harness-src"
        local = assets / "resources/procedures/explore/entry-points.md"
        local.parent.mkdir()
        local.write_text("---\ntype: Guidance\ntitle: Entry points\ndescription: Fixture.\n---\n\n\n"
                         "# Entry points\n\nStart with {{resource:resources/procedures/"
                         "project-guidance.md}} before choosing an entry point.\n", encoding="utf-8")
        explore = assets / "skills/explore.md"
        explore.write_text(explore.read_text(encoding="utf-8").replace(
            "resources:\n", "resources:\n- source: resources/procedures/explore/entry-points.md\n"
            "  destination: references/entry-points.md\n", 1), encoding="utf-8")
        output = self.stage("delivered")
        plugin = output / "plugins/centimane"
        marker = re.compile(r"\{\{resource:([^{}]*)\}\}")

        def stripped(text):
            header = re.match(r"---\n.*?\n---\n\n*", text, re.S)
            return text[header.end():] if header else text

        def substituted(text, location):
            return marker.sub(lambda match: "[the shared guidance]("
                              + os.path.relpath(match[1], location.parent.as_posix()) + ")", text)

        # The shipped asset bundle is the source bundle, byte for byte and mode for mode.
        self.assertEqual(tree(plugin / "harness-src"), tree(assets))
        self.assertTrue((plugin / "harness-src/resources/procedures/project-guidance.md")
                        .read_text(encoding="utf-8").startswith("---\ntype: Guidance\n"))

        shared, delivered = set(), {}
        for skill, resources in self.declared_resources().items():
            for resource in resources:
                if resource.destination is None:
                    shared.add(resource.source)
                else:
                    delivered[Path("skills") / skill / resource.destination] = resource
        self.assertEqual({path.relative_to(plugin).as_posix()
                          for path in (plugin / "resources").rglob("*") if path.is_file()}, shared)
        self.assertIn(Path("skills/explore/references/entry-points.md"), delivered)
        for source in sorted(shared):
            with self.subTest(shared=source):
                text = (plugin / source).read_text(encoding="utf-8")
                self.assertFalse(text.startswith("---"))
                self.assertEqual(text, stripped((assets / source).read_text(encoding="utf-8")))
                self.assertEqual(stat.S_IMODE((plugin / source).stat().st_mode), 0o644)
        for relative, resource in sorted(delivered.items()):
            with self.subTest(copied=relative.as_posix()):
                path, source = plugin / relative, assets / resource.source
                mode = stat.S_IMODE(path.stat().st_mode)
                self.assertEqual(mode, 0o755 if resource.executable else 0o644)
                if source.suffix != ".md":
                    self.assertEqual(path.read_bytes(), source.read_bytes())
                    continue
                text = path.read_text(encoding="utf-8")
                self.assertFalse(text.startswith("---"))
                self.assertEqual(text, substituted(stripped(source.read_text(encoding="utf-8")),
                                                   relative))
        local_copy = (plugin / "skills/explore/references/entry-points.md").read_text(encoding="utf-8")
        self.assertTrue(local_copy.startswith("# Entry points\n"))
        self.assertIn("](../../../resources/procedures/project-guidance.md)", local_copy)
        self.assertTrue((plugin / "skills/adopt/scripts/adopt-codex.py").stat().st_mode & 0o111)

        # Skills keep their host header and link to delivered copies; nothing rendered links into
        # the shipped asset bundle.
        rendered = [*plugin.glob("skills/*/SKILL.md"), *plugin.glob("skills/*/references/**/*.md"),
                    *plugin.glob("agents/*.md"), *plugin.glob("project-roles/*.toml")]
        for path in rendered:
            with self.subTest(rendered=path.relative_to(plugin).as_posix()):
                text = path.read_text(encoding="utf-8")
                self.assertNotIn("{{resource:", text)
                self.assertEqual([link for link in re.findall(r"\]\(([^)\s]*)", text)
                                  if "harness-src/" in link], [])
        for path in plugin.glob("skills/*/SKILL.md"):
            skill = path.parent.name
            header, body = path.read_text(encoding="utf-8")[4:].split("\n---\n\n", 1)
            self.assertEqual(set(self.yaml.safe_load(header)), {"name", "description"})
            authored = (assets / f"skills/{skill}.md").read_text(encoding="utf-8")
            expected = {f"../../{source}" for source in marker.findall(authored)}
            links = set(re.findall(r"\[the shared guidance\]\(([^)]*)\)", body))
            self.assertEqual(links, expected, skill)

        # Native OKF validates the shipped asset bundle through the package catalog.
        validated = subprocess.run(
            ["okf", "--catalog", "okf-catalog.yaml", "--bundle-id", "harness.assets", "validate",
             "--profile", "bundle"], cwd=plugin, capture_output=True, text=True)
        self.assertEqual(validated.returncode, 0, validated.stdout + validated.stderr)

    def test_resource_delivery_rejects_invalid_resources_before_output(self):
        assets = self.source / "harness-src"
        shared_marker = "{{resource:resources/procedures/project-guidance.md}}"
        cases = (
            ("resources/procedures/refine.md", "type: Guidance\n", "",
             "Markdown resource header requires a nonblank type"),
            ("resources/procedures/refine.md", "type: Guidance\n", "type: ' '\n",
             "Markdown resource header requires a nonblank type"),
            ("resources/procedures/refine.md", None, "---\ntype: Guidance\ntitle: Refine\n"
             "description: Fixture.\n---\n\n \n", "Markdown resource has only a header"),
            ("resources/procedures/refine.md", None, "---\n\nA thematic break first.\n",
             "header is not closed"),
            ("resources/procedures/handoffs.md", "type: Guidance\n", "",
             "Markdown resource header requires a nonblank type"),
            ("skills/explore.md", shared_marker,
             shared_marker + " and {{resource:resources/procedures/validation.md}}",
             "names no shared declaration of the skill: resources/procedures/validation.md"),
            ("resources/procedures/investigation.md", "# Investigation procedure\n",
             "# Investigation procedure\n\n{{resource:resources/procedures/validation.md}}\n",
             "marker in skills/explore/references/procedures/investigation.md that names no "
             "shared declaration"),
            ("skills/close.md", shared_marker, "the project-guidance procedure",
             "declares shared resources without a marker: "
             "resources/procedures/project-guidance.md"),
            ("resources/procedures/validation.md", "\n# ",
             "\n{{resource:resources/procedures/handoffs.md}}\n\n# ",
             "shared resource resources/procedures/validation.md contains a resource marker"),
            ("resources/procedures/project-guidance.md", "\n# ",
             "\n[Investigation](investigation.md)\n\n# ",
             "links to a file that is not a delivered shared resource: investigation.md"),
            ("resources/procedures/project-guidance.md", "\n# ",
             "\n[Asset bundle](../../harness-src/resources/procedures/handoffs.md)\n\n# ",
             "rendered link into harness-src/"),
        )
        for relative, old, new, diagnostic in cases:
            path = assets / relative
            original = path.read_text(encoding="utf-8")
            if old is not None:
                self.assertIn(old, original)
            with self.subTest(relative=relative, diagnostic=diagnostic):
                path.write_text(new if old is None else original.replace(old, new, 1),
                                encoding="utf-8")
                output = self.scratch / "rejected"
                rejected = self.run_build("--output", output)
                self.assertEqual(rejected.returncode, 1, rejected.stderr)
                self.assertIn(diagnostic, rejected.stderr)
                self.assertFalse(output.exists())
            path.write_text(original, encoding="utf-8")
        self.stage("accepted")

    def test_resource_markers_keep_section_fragments(self):
        baseline = self.stage("baseline") / "plugins/centimane"
        assets = self.source / "harness-src"
        sections = "resources/procedures/fixture-sections.md"
        # Only Explore declares this shared resource, and only fragment markers name it.
        (assets / sections).write_text(
            "---\ntype: Guidance\ntitle: Fixture sections\ndescription: Fixture.\n---\n\n"
            "# Fixture sections\n\n## Keep the handoff record bounded\n\n"
            "## Use `okf show` & check (again)!\n\n## Repeat\n\n## Repeat\n\n"
            "```markdown\n## Not a heading\n```\n\nSetext Heading\n--------------\n\nBody.\n",
            encoding="utf-8")
        local = assets / "resources/procedures/explore/entry-points.md"
        local.parent.mkdir()
        local.write_text(
            "---\ntype: Guidance\ntitle: Entry points\ndescription: Fixture.\n---\n\n"
            "# Entry points\n\nStart with {{resource:resources/procedures/project-guidance.md}}, "
            "then {{resource:" + sections + "#repeat-1}} and {{resource:" + sections
            + "#setext-heading}}.\n", encoding="utf-8")
        explore = assets / "skills/explore.md"
        authored = explore.read_text(encoding="utf-8").replace(
            "resources:\n", "resources:\n- source: resources/procedures/explore/entry-points.md\n"
            "  destination: references/entry-points.md\n- source: " + sections
            + "\n  shared: true\n", 1)
        body_marker = "{{resource:" + sections + "#use-okf-show--check-again}}"
        explore.write_text(authored + "\nFixture: " + body_marker + ".\n", encoding="utf-8")

        plugin = self.stage("fragments") / "plugins/centimane"
        skill = (plugin / "skills/explore/SKILL.md").read_text(encoding="utf-8")
        self.assertEqual(skill, (baseline / "skills/explore/SKILL.md").read_text(encoding="utf-8")
                         + "\nFixture: [the shared guidance](../../" + sections
                         + "#use-okf-show--check-again).\n")
        reference = (plugin / "skills/explore/references/entry-points.md").read_text(encoding="utf-8")
        self.assertEqual(reference, "# Entry points\n\nStart with [the shared guidance]"
                         "(../../../resources/procedures/project-guidance.md), then "
                         "[the shared guidance](../../../" + sections + "#repeat-1) and "
                         "[the shared guidance](../../../" + sections + "#setext-heading).\n")
        delivered = (plugin / sections).read_text(encoding="utf-8")
        self.assertTrue(delivered.startswith("# Fixture sections\n\n## Keep the handoff"))
        self.assertEqual(self.render.heading_anchors(delivered), {
            "fixture-sections", "keep-the-handoff-record-bounded", "use-okf-show--check-again",
            "repeat", "repeat-1", "setext-heading"})

        # Markers without a fragment render exactly as before, and nothing else changes.
        before, after = tree(baseline), tree(plugin)
        changed = {path for path in before.keys() | after.keys()
                   if before.get(path) != after.get(path)}
        self.assertEqual({path for path in changed if not path.startswith("harness-src/")}, {
            "skills/explore/SKILL.md", "skills/explore/references/entry-points.md", sections})

        fixture = explore.read_text(encoding="utf-8")
        cases = (
            ("#not-a-heading", "whose fragment names no heading of the delivered " + sections
             + ": #not-a-heading"),
            ("#Keep-the-handoff-record-bounded", "names no heading of the delivered " + sections
             + ": #Keep-the-handoff-record-bounded"),
            ("#repeat-2", "names no heading of the delivered " + sections + ": #repeat-2"),
            ("#", "with an empty fragment"),
            ("#fixture", "names no heading of the delivered " + sections + ": #fixture"),
        )
        for fragment, diagnostic in cases:
            with self.subTest(fragment=fragment):
                explore.write_text(fixture.replace(body_marker, "{{resource:" + sections
                                                   + fragment + "}}"), encoding="utf-8")
                output = self.scratch / "rejected"
                rejected = self.run_build("--output", output)
                self.assertEqual(rejected.returncode, 1, rejected.stderr)
                self.assertIn(diagnostic, rejected.stderr)
                self.assertFalse(output.exists())
        with self.subTest(undeclared="resources/procedures/validation.md"):
            explore.write_text(fixture + "{{resource:resources/procedures/validation.md"
                               "#keep-the-handoff-record-bounded}}\n", encoding="utf-8")
            output = self.scratch / "rejected"
            rejected = self.run_build("--output", output)
            self.assertEqual(rejected.returncode, 1, rejected.stderr)
            self.assertIn("names no shared declaration of the skill: "
                          "resources/procedures/validation.md\n", rejected.stderr)
            self.assertFalse(output.exists())
        with self.subTest(reference="skills/explore/references/entry-points.md"):
            explore.write_text(fixture, encoding="utf-8")
            reference_source = local.read_text(encoding="utf-8")
            local.write_text(reference_source.replace("#repeat-1", "#repeat-3"), encoding="utf-8")
            output = self.scratch / "rejected"
            rejected = self.run_build("--output", output)
            self.assertEqual(rejected.returncode, 1, rejected.stderr)
            self.assertIn("marker in skills/explore/references/entry-points.md whose fragment "
                          "names no heading", rejected.stderr)
            self.assertFalse(output.exists())
            local.write_text(reference_source, encoding="utf-8")

    def test_heading_anchor_suffix_collisions(self):
        # A repeated slug takes `-1`; a later heading that already reads `a-1` then takes `a-1-1`,
        # as GitHub does.
        self.assertEqual(self.render.heading_anchors("# A\n\n# A\n\n# A-1\n"),
                         {"a", "a-1", "a-1-1"})

    def test_bare_fragment_fails_even_with_empty_slug_heading(self):
        assets = self.source / "harness-src"
        sections = "resources/procedures/fixture-sections.md"
        (assets / sections).write_text(
            "---\ntype: Guidance\ntitle: Fixture sections\ndescription: Fixture.\n---\n\n"
            "# Fixture sections\n\n## !!!\n\nBody.\n", encoding="utf-8")
        self.assertIn("", self.render.heading_anchors("## !!!\n"))
        explore = assets / "skills/explore.md"
        authored = explore.read_text(encoding="utf-8").replace(
            "resources:\n", "resources:\n- source: " + sections + "\n  shared: true\n", 1)
        explore.write_text(authored + "\nFixture: {{resource:" + sections + "#}}.\n",
                           encoding="utf-8")
        output = self.scratch / "rejected"
        rejected = self.run_build("--output", output)
        self.assertEqual(rejected.returncode, 1, rejected.stderr)
        self.assertIn("with an empty fragment", rejected.stderr)
        self.assertFalse(output.exists())

    def test_consultation_table_rejects_bad_rows(self):
        procedure = self.source / "harness-src/resources/procedures/project-guidance.md"
        original = procedure.read_text(encoding="utf-8")
        row = "| `adoption` | `adopt` | Adopt before choosing preservation"
        self.assertIn(row, original)
        cases = (
            (row, row.replace("`adopt`", "`adopt-everything`"), "unknown skill"),
            (row, row.replace("`adopt`", "adopt"), "malformed consultation row"),
            (row, row.replace("`adopt` |", "`adopt` |  |"), "malformed consultation row"),
            (row, row.replace("`adopt`", "`adopt`, `adopt`"), "repeated skill"),
            (row, row.replace("`adoption`", "`Adoption`"), "invalid consultation decision key"),
            (row, row.replace("`adoption`", "`investigation`"), "repeated consultation decision"),
            ("| --- | --- | --- |\n", "", "separator row"),
        )
        for old, new, diagnostic in cases:
            with self.subTest(diagnostic=diagnostic, new=new):
                procedure.write_text(original.replace(old, new, 1), encoding="utf-8")
                rejected = self.run_build("--output", self.scratch / "rejected")
                self.assertEqual(rejected.returncode, 1, rejected.stderr)
                self.assertIn(diagnostic, rejected.stderr)
                self.assertFalse((self.scratch / "rejected").exists())
        procedure.write_text(original, encoding="utf-8")
        self.stage("accepted")

    def test_consultation_skills_agree_with_the_table(self):
        skills = self.source / "harness-src/skills"
        declaration = "- source: resources/procedures/project-guidance.md\n  shared: true\n"
        cases = (
            ("plan-work.md", "`decision-routing` before sequencing", "routing before sequencing",
             "skill plan-work does not name its consultation keys: decision-routing"),
            ("okf-feedback.md", "---\n# OKF feedback", "resources:\n" + declaration
             + "---\n# OKF feedback",
             "skill okf-feedback declares resources/procedures/project-guidance.md but no "
             "consultation row names it"),
            ("explore.md", declaration, "",
             "consulting skill explore does not declare resources/procedures/project-guidance.md"),
        )
        for name, old, new, diagnostic in cases:
            path = skills / name
            original = path.read_text(encoding="utf-8")
            self.assertIn(old, original)
            with self.subTest(skill=name):
                path.write_text(original.replace(old, new, 1), encoding="utf-8")
                rejected = self.run_build("--output", self.scratch / "rejected")
                self.assertEqual(rejected.returncode, 1, rejected.stderr)
                self.assertIn(diagnostic, rejected.stderr)
                self.assertFalse((self.scratch / "rejected").exists())
            path.write_text(original, encoding="utf-8")
        # Another skill's key may be mentioned, as Adopt does for Orchestrate's model selection.
        self.assertIn("`model-selection`", (skills / "adopt.md").read_text(encoding="utf-8"))
        self.stage("accepted")

    def test_external_staging_preserves_existing_output(self):
        output = self.stage("existing")
        marker = output / "user-notes.txt"
        marker.write_bytes(b"preserve this file\n")
        marker.chmod(0o755)
        before = tree(output)
        marker_mtime = marker.stat().st_mtime_ns
        alias = self.scratch / "alias"
        alias.symlink_to(output, target_is_directory=True)
        for destination in (output, alias):
            with self.subTest(destination=destination.name):
                result = self.run_build("--output", destination)
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertIn("staging requires a new directory outside the checkout", result.stderr)
                self.assertEqual(tree(output), before)
                self.assertEqual(marker.stat().st_mtime_ns, marker_mtime)
        self.assertTrue(alias.is_symlink())

    def test_external_staging_rejects_unsafe_catalog_and_input_symlinks(self):
        output = self.scratch / "rejected"
        catalog = self.source / "okf-catalog.yaml"
        contents = catalog.read_bytes()
        outside = self.scratch / "outside"
        outside.mkdir()
        external_catalog = outside / catalog.name
        external_catalog.write_bytes(contents)

        def reject(diagnostic):
            result = self.run_build("--output", output)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn(diagnostic, result.stderr)
            self.assertFalse(output.exists())
            self.assertEqual(external_catalog.read_bytes(), contents)

        for registration in ("../outside", outside.as_posix()):
            with self.subTest(registration=registration):
                catalog.write_bytes(contents.replace(b"path: harness-src",
                                                      f"path: {registration}".encode()))
                reject("unsafe relative path")
        catalog.unlink()
        catalog.symlink_to(external_catalog)
        reject("expected a regular file:")
        self.assertTrue(catalog.is_symlink())
        catalog.unlink()
        catalog.write_bytes(contents)

        resource = self.source / "harness-src/resources/foreign-catalog.yaml"
        resource.symlink_to(external_catalog)
        reject("expected a regular file or directory:")
        self.assertTrue(resource.is_symlink())

    def test_checkout_path_alias_and_symlink_are_preserved(self):
        elsewhere = self.scratch / "elsewhere"
        elsewhere.mkdir()
        marker = elsewhere / "maker.txt"
        marker.write_text("outside checkout", encoding="utf-8")
        plugins = self.checkout / "plugins"
        plugins.mkdir()
        (plugins / "centimane").symlink_to(elsewhere, target_is_directory=True)
        rejected = self.run_build()
        self.assertEqual(rejected.returncode, 1)
        self.assertIn("unsafe marketplace destination", rejected.stderr)
        self.assertEqual(marker.read_text(encoding="utf-8"), "outside checkout")
        (plugins / "centimane").unlink()
        (plugins / "CENTIMANE").mkdir()
        rejected = self.run_build()
        self.assertEqual(rejected.returncode, 1)
        self.assertIn("portable destination collision", rejected.stderr)
        self.assertTrue((plugins / "CENTIMANE").is_dir())
