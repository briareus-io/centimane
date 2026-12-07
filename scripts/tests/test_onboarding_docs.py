"""Exercise the ontology upgrade preview printed in the adoption guide."""

from pathlib import Path
import os
import re
import subprocess
import tempfile
import unittest


GUIDE = Path(__file__).resolve().parents[2] / "package/harness-src/resources/distribution/README.md"


class OntologyUpgradeExample(unittest.TestCase):
    def test_preview_preserves_staged_and_working_customizations(self):
        section = GUIDE.read_text().split("## Upgrade a packaged ontology\n")[1].split("\n## ")[0]
        blocks = re.findall(r"```sh\n(.*?)\n```", section, re.DOTALL)
        inspect, preview = blocks[:2]
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            bundle = root / "product"
            bundle.mkdir()
            ontology = bundle / "ontology.yaml"
            previous = root / "previous.yaml"
            packaged = root / "packaged.yaml"
            base = "local: initial\na: 1\nb: 2\nc: 3\nd: 4\npackage: initial\n"
            previous.write_text(base)
            packaged.write_text(base.replace("package: initial", "package: upgraded"))

            def git(*args):
                return subprocess.check_output(["git", *args], cwd=root, text=True)

            git("init", "--quiet")
            ontology.write_text(base.replace("local: initial", "local: customized-at-adoption"))
            git("add", "product/ontology.yaml")
            git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "--quiet", "-m", "Adopt ontology")
            staged = base.replace("local: initial", "local: staged")
            ontology.write_text(staged)
            git("add", "product/ontology.yaml")
            env = dict(os.environ, bundle_root="product", previous=str(previous),
                       packaged=str(packaged), TMPDIR=temp)

            for working, conflicts in [(base.replace("initial", "working", 1), False),
                                       (base, False),
                                       (base.replace("package: initial", "package: local"), True)]:
                with self.subTest(working=working):
                    ontology.write_text(working)
                    result = subprocess.run(["sh", "-c", inspect + "\n" + preview], cwd=root,
                                            env=env, capture_output=True, text=True)
                    self.assertEqual(result.returncode, int(conflicts), result.stderr)
                    self.assertIn("MM product/ontology.yaml", result.stdout)
                    directory = Path(result.stdout.split("Upgrade preview: ")[1].splitlines()[0])
                    self.assertEqual((directory / "staged.yaml").read_text(), staged)
                    candidate = (directory / "merged.yaml").read_text()
                    if conflicts:
                        self.assertIn("<<<<<<<", candidate)
                    else:
                        expected = working.replace("package: initial", "package: upgraded")
                        self.assertEqual(candidate, expected)
                    self.assertEqual(git("show", ":product/ontology.yaml"), staged)
                    self.assertEqual(ontology.read_text(), working)
