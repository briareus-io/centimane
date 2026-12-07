"""Check the Planning guidance delivered by native OKF."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]


@unittest.skipUnless(shutil.which("okf"), "native OKF is required")
class PlanningGuidanceTest(unittest.TestCase):
    def setUp(self):
        cache = tempfile.TemporaryDirectory(prefix="centimane-planning-guidance-")
        self.addCleanup(cache.cleanup)
        self.environment = os.environ.copy()
        for key in ("OKF_BUNDLE", "OKF_CATALOG_OVERRIDES", "OKF_SETTINGS_OVERRIDES"):
            self.environment.pop(key, None)
        self.environment["OKF_CACHE_DIR"] = str(Path(cache.name).resolve())

    def context(self, *arguments):
        result = subprocess.run(
            ["okf", "--bundle-id", "planning.main", "bundle", "context", *arguments],
            cwd=ROOT,
            env=self.environment,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout

    def test_search_gets_lookup_guidance_without_authoring(self):
        search = self.context("--operation", "search", "--format", "agent")
        self.assertTrue(search.rstrip().endswith("Context: complete"))
        self.assertIn("planning_id=EXPORT-API-3", search)
        self.assertNotIn("/identity-reservations", search)

    def test_all_planning_write_paths_get_authoring_guidance(self):
        for operation in ("add", "edit", "mv", "rm", "changeset plan", "changeset apply"):
            with self.subTest(operation=operation):
                context = self.context("--operation", operation, "--format", "agent")
                self.assertTrue(context.rstrip().endswith("Context: complete"))
                self.assertIn("one guarded\nchangeset", context)
                self.assertIn("/identity-reservations", context)

    def test_workflow_and_native_write_share_one_authoring_body(self):
        authoring = self.context("--workflow", "record-authoring", "--format", "agent")
        self.assertTrue(authoring.rstrip().endswith("Context: complete"))
        self.assertIn("/identity-reservations", authoring)

        output = self.context(
            "--workflow", "record-authoring", "--operation", "changeset plan",
            "--operation", "changeset apply", "--json",
        )
        records = [json.loads(line) for line in output.splitlines()]
        self.assertEqual(records[-1]["kind"], "operation-complete")
        self.assertEqual(records[-1]["outcome"], "ok")
        guidance = next(record for record in records if record.get("id") == "record-writes")
        workflow = next(record for record in records if record.get("id") == "record-authoring")
        self.assertEqual(guidance["content"], "full")
        self.assertIn("/identity-reservations", guidance["instructions"])
        self.assertEqual(workflow["content"], "shared")
        self.assertEqual(workflow["instruction_role"], "task-guidance")
        self.assertEqual(workflow["instructions_ref"], {"kind": "guidance", "id": "record-writes"})
        self.assertNotIn("instructions", workflow)

    def test_workflows_expose_only_their_saved_query(self):
        queries = {
            "increment-checkpoint": "increment-work-items",
            "work-item-scope": "work-item-product-scope",
        }
        for workflow, query in queries.items():
            with self.subTest(workflow=workflow):
                context = self.context("--workflow", workflow, "--format", "agent")
                self.assertTrue(context.rstrip().endswith("Context: complete"))
                self.assertEqual(self.saved_queries(context), [query])

    def test_direct_queries_keep_scope_and_completeness_guidance(self):
        context = self.context("--operation", "query", "--format", "agent")
        self.assertTrue(context.rstrip().endswith("Context: complete"))
        self.assertIn("--scope-bundle", context)
        self.assertIn("saved-query summary, and operation trailer", context)
        self.assertEqual(
            self.saved_queries(context), ["increment-work-items", "work-item-product-scope"],
        )

    @staticmethod
    def saved_queries(context):
        prefix = "[saved query "
        return [
            line.split("]", 1)[0][len(prefix):]
            for line in context.splitlines()
            if line.startswith(prefix)
        ]


if __name__ == "__main__":
    unittest.main()
