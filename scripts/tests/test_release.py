"""Exercise release metadata, packaging, installation and publication without network effects."""

import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("release", ROOT / "scripts/release.py")
release = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(release)
METADATA_FILES = (
    "cli/Cargo.toml", "cli/Cargo.lock", "plugins/centimane/.codex-plugin/plugin.json",
    "plugins/centimane/.claude-plugin/plugin.json", "plugins/centimane/centimane-package.json",
    ".agents/plugins/marketplace.json", ".claude-plugin/marketplace.json",
)


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_release_archive(path, script, names=("centimane", "LICENSE", "README.md")):
    with tarfile.open(path, mode="w:gz") as tar:
        for name in names:
            body = script.encode() if name == "centimane" else b"fixture\n"
            entry = tarfile.TarInfo(name)
            entry.mode = 0o755 if name == "centimane" else 0o644
            entry.size = len(body)
            tar.addfile(entry, io.BytesIO(body))


class InstallOkfTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory(prefix="centimane-okf-test-")
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.destination = self.root / "native-okf"
        self.assets = self.root / "assets"
        self.assets.mkdir()
        self.calls = self.root / "calls"
        curl = self.root / "curl"
        curl.write_text(f"""#!{sys.executable}
import os
from pathlib import Path
import shutil
import sys

root = Path(os.environ["OKF_TEST_ROOT"])
url = sys.argv[-1]
with (root / "calls").open("a") as log:
    log.write(url + "\\n")
if url.endswith("/releases/latest"):
    print((root / "release.json").read_text())
else:
    shutil.copyfile(root / "assets" / url.rsplit("/", 1)[1], sys.argv[-2])
""")
        curl.chmod(0o755)
        self.environment = dict(
            os.environ, PATH=str(self.root) + os.pathsep + os.environ["PATH"],
            OKF_TEST_ROOT=str(self.root),
        )

    def install(self, *args):
        return subprocess.run(
            [sys.executable, ROOT / "scripts/release.py", "install-okf",
             "--target", "x86_64-unknown-linux-musl", "--output", self.destination, *args],
            env=self.environment, capture_output=True, text=True,
        )

    def release(self, version, reported):
        (self.root / "release.json").write_text(json.dumps({"tag_name": f"v{version}"}))
        archive = self.assets / f"okf-{version}-x86_64-unknown-linux-musl.tar.gz"
        with tarfile.open(archive, mode="w:gz") as tar:
            executable = f"#!/bin/sh\necho 'okf {reported}'\n".encode()
            for name, body in (("okf", executable), ("LICENSE", b""), ("README.md", b"")):
                entry = tarfile.TarInfo(name)
                entry.mode = 0o755 if name == "okf" else 0o644
                entry.size = len(body)
                tar.addfile(entry, io.BytesIO(body))
        (self.assets / "SHA256SUMS").write_text(f"{sha256(archive)}  {archive.name}\n")

    def test_installs_latest_supported_release(self):
        self.release("0.10.1", "0.10.1")
        result = self.install()
        self.assertEqual(result.returncode, 0, result.stderr)
        latest, sums, archive = self.calls.read_text().splitlines()
        self.assertTrue(latest.endswith("/releases/latest"))
        self.assertTrue(sums.endswith("/v0.10.1/SHA256SUMS"))
        self.assertTrue(archive.endswith("/v0.10.1/okf-0.10.1-x86_64-unknown-linux-musl.tar.gz"))
        self.assertEqual(subprocess.check_output([self.destination / "okf", "--version"], text=True),
                         "okf 0.10.1\n")

    def test_installs_explicit_minimum_release(self):
        self.release("0.7.0", "0.7.0")
        result = self.install("--version", "0.7.0")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(self.calls.read_text().splitlines()), 2)
        self.assertTrue((self.destination / "okf").is_file())

    def test_rejects_version_below_minimum(self):
        result = self.install("--version", "0.7.0-rc.1")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("OKF 0.7.0 or later is required", result.stderr)
        self.assertFalse(self.calls.exists())
        self.assertFalse(self.destination.exists())

    def test_rejects_download_that_reports_a_different_version(self):
        self.release("0.8.0", "0.9.0")
        result = self.install()
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("downloaded OKF 0.8.0, but executable reported okf 0.9.0", result.stderr)
        self.assertFalse(self.destination.exists())



class MetadataTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory(prefix="centimane-metadata-test-")
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.version = release.metadata()
        for name in (*METADATA_FILES, f"releases/{self.version}.md"):
            target = self.root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, target)

    def check(self):
        with patch.object(release, "ROOT", self.root):
            return release.metadata()

    def test_repository_metadata_is_consistent(self):
        self.assertRegex(self.version, r"^\d+\.\d+\.\d+$")
        self.assertEqual(self.check(), self.version)

    def test_requires_release_notes(self):
        (self.root / f"releases/{self.version}.md").write_text("Too short.\n")
        with self.assertRaisesRegex(ValueError, "detailed release notes"):
            self.check()

    def test_rejects_plugin_manifest_version_mismatch(self):
        path = self.root / "plugins/centimane/.claude-plugin/plugin.json"
        manifest = json.loads(path.read_text())
        manifest["version"] = "9.9.9"
        path.write_text(json.dumps(manifest))
        with self.assertRaisesRegex(ValueError, "claude-plugin"):
            self.check()

    def test_rejects_prerelease_version(self):
        path = self.root / "cli/Cargo.toml"
        path.write_text(path.read_text().replace(f'version = "{self.version}"',
                                                 f'version = "{self.version}-rc.1"', 1))
        with self.assertRaisesRegex(ValueError, "stable release version"):
            self.check()


class PackageTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory(prefix="centimane-package-test-")
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_archive_contains_executable_and_companions(self):
        binary = self.root / "centimane"
        binary.write_text("#!/bin/sh\necho 'centimane 0.1.0'\n")
        archive = self.root / "centimane.tar.gz"
        release.write_archive(binary, archive)
        extracted = release.extract_executable(archive, self.root / "out", "centimane")
        self.assertEqual(subprocess.check_output([extracted, "--version"], text=True),
                         "centimane 0.1.0\n")
        with tarfile.open(archive) as tar:
            self.assertEqual(sorted(tar.getnames()), ["LICENSE", "README.md", "centimane"])

    def test_extraction_rejects_unexpected_entries(self):
        archive = self.root / "extra.tar.gz"
        write_release_archive(archive, "#!/bin/sh\n",
                              names=("centimane", "LICENSE", "README.md", "extra"))
        with self.assertRaisesRegex(ValueError, "unexpected archive entries"):
            release.extract_executable(archive, self.root / "out", "centimane")

    def test_rejects_foreign_target(self):
        foreign = next(t for t in release.TARGETS if not self.native(t))
        with self.assertRaisesRegex(ValueError, "native runner"):
            release.check_native(foreign)

    @staticmethod
    def native(target):
        try:
            release.check_native(target)
            return True
        except ValueError:
            return False


class InstallerTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory(prefix="centimane-installer-test-")
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.bin = self.root / "bin"
        self.bin.mkdir()
        self.env = dict(os.environ, PATH=f"{self.bin}:/usr/bin:/bin", FIXTURES=str(self.root))
        self.executable("uname", 'case "$1" in -s) echo Linux;; -m) echo x86_64;; esac\n')
        # Fake transport: exercise real extraction, checksum and staging without network.
        self.executable("curl", """while [ "$#" -gt 0 ]; do
case "$1" in https://*) url=$1;; -o) shift; output=$1;; esac
shift
done
cp "$FIXTURES/${url##*/}" "$output"
""")

    def executable(self, name, text):
        path = self.bin / name
        path.write_text("#!/bin/sh\n" + text)
        path.chmod(0o755)

    def install(self, corrupt=False, reported="0.1.0", symlink=False):
        asset = "centimane-0.1.0-x86_64-unknown-linux-musl.tar.gz"
        archive = self.root / asset
        write_release_archive(archive, f"#!/bin/sh\necho 'centimane {reported}'\n")
        digest = "0" * 64 if corrupt else sha256(archive)
        (self.root / "SHA256SUMS").write_text(f"{digest}  {asset}\n")
        destination = self.root / "install with spaces"
        destination.mkdir()
        previous = self.root / "previous"
        previous.write_text("old binary")
        if symlink:
            (destination / "centimane").symlink_to(previous)
        else:
            (destination / "centimane").write_text("old binary")
        result = subprocess.run(["sh", ROOT / "scripts/install.sh", "0.1.0", destination],
                                env=self.env, capture_output=True, text=True)
        return result, destination / "centimane"

    def test_install_replaces_previous_binary(self):
        result, binary = self.install()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("centimane 0.1.0", binary.read_text())
        self.assertTrue(os.access(binary, os.X_OK))

    def test_checksum_failure_preserves_existing(self):
        result, binary = self.install(corrupt=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(binary.read_text(), "old binary")

    def test_wrong_binary_preserves_existing(self):
        result, binary = self.install(reported="0.0.9")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(binary.read_text(), "old binary")

    def test_symlink_preserves_existing(self):
        result, binary = self.install(symlink=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue(binary.is_symlink())


class PublicationTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory(prefix="centimane-publish-test-")
        self.addCleanup(directory.cleanup)
        self.assets = Path(directory.name)

    def complete_assets(self):
        for target in release.TARGETS:
            write_release_archive(self.assets / release.archive_name("0.1.0", target), "#!/bin/sh\n")

    def test_published_release_is_not_modified(self):
        with patch.object(release, "release_state", return_value={"draft": False}), \
                patch.object(release, "run") as run:
            release.publish("0.1.0", self.assets)
            run.assert_not_called()

    def test_prepare_rejects_existing_tag_at_other_commit(self):
        with patch.object(release, "release_state", return_value=None), \
                patch.object(release, "output", return_value="oldsha\trefs/tags/v0.1.0"), \
                patch.dict(os.environ, {"GITHUB_SHA": "newsha"}):
            with self.assertRaisesRegex(ValueError, "another commit"):
                release.prepare("0.1.0")

    def test_prepare_skips_published_version(self):
        output = Path(self.assets) / "github-output"
        with patch.object(release, "release_state", return_value={"draft": False}), \
                patch.dict(os.environ, {"GITHUB_OUTPUT": str(output)}):
            release.prepare("0.1.0")
        self.assertEqual(output.read_text(), "version=0.1.0\npublish=false\n")

    def test_incomplete_release_never_creates_tag(self):
        with patch.object(release, "release_state", return_value=None), \
                patch.object(release, "run") as run:
            with self.assertRaisesRegex(ValueError, "incomplete artifact"):
                release.publish("0.1.0", self.assets)
            run.assert_not_called()

    def test_publish_upload_failure_leaves_draft(self):
        self.complete_assets()
        def command(*args, **kwargs):
            if args[:3] == ("gh", "release", "upload"):
                raise subprocess.CalledProcessError(1, args)
        with patch.object(release, "release_state", return_value=None), \
                patch.object(release, "output", return_value=""), \
                patch.dict(os.environ, {"GITHUB_SHA": "sha"}), \
                patch.object(release, "run", side_effect=command) as run:
            with self.assertRaises(subprocess.CalledProcessError):
                release.publish("0.1.0", self.assets)
        calls = [call.args for call in run.call_args_list]
        self.assertIn(("git", "tag", "v0.1.0", "sha"), calls)
        self.assertTrue(any("--draft" in args for args in calls))
        self.assertFalse(any("--draft=false" in args for args in calls))
        self.assertTrue((self.assets / "SHA256SUMS").is_file())

    def test_publish_rejects_tag_at_other_commit(self):
        self.complete_assets()
        with patch.object(release, "release_state", return_value=None), \
                patch.object(release, "output", return_value="other\trefs/tags/v0.1.0"), \
                patch.dict(os.environ, {"GITHUB_SHA": "sha"}), \
                patch.object(release, "run") as run:
            with self.assertRaisesRegex(ValueError, "expected sha"):
                release.publish("0.1.0", self.assets)
            run.assert_not_called()


class MacOSSigningTest(unittest.TestCase):
    def run_signing(self, status, submit_exit=0):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            commands = work / "bin"
            commands.mkdir()
            log = work / "commands.log"
            mocks = {
                "security": """echo "$1" >> "$COMMAND_LOG"
if [ "$1" = create-keychain ]; then touch "$4"; fi
""",
                "codesign": 'echo "codesign $1" >> "$COMMAND_LOG"\n',
                "ditto": 'touch "$4"\n',
                "xcrun": """echo "xcrun $2" >> "$COMMAND_LOG"
if [ "$2" = submit ]; then
  printf '{"id":"test-submission","status":"%s"}\\n' "$NOTARY_STATUS"
  exit "$SUBMIT_EXIT"
fi
""",
            }
            for name, body in mocks.items():
                path = commands / name
                path.write_text("#!/bin/bash\nset -eu\n" + body)
                path.chmod(0o755)
            binary = work / "centimane"
            binary.write_bytes(b"fixture")
            env = dict(os.environ, PATH=f"{commands}:{os.environ['PATH']}",
                       COMMAND_LOG=str(log), RUNNER_TEMP=str(work),
                       MACOS_CERTIFICATE_BASE64="Zml4dHVyZQ==",
                       MACOS_CERTIFICATE_PASSWORD="fixture",
                       MACOS_SIGNING_IDENTITY="fixture", APPLE_ID="fixture",
                       APPLE_TEAM_ID="fixture", APPLE_APP_SPECIFIC_PASSWORD="fixture",
                       NOTARY_STATUS=status, SUBMIT_EXIT=str(submit_exit))
            result = subprocess.run(["bash", ROOT / "scripts/sign-macos.sh", binary],
                                    env=env, capture_output=True, text=True)
            self.assertFalse(list(work.glob("centimane-signing.*")), "credentials must be cleaned up")
            calls = log.read_text()
            self.assertIn("delete-keychain", calls)
            return result, calls

    def test_accepted_submission(self):
        result, calls = self.run_signing("Accepted")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("codesign --verify", calls)
        self.assertNotIn("xcrun log", calls)

    def test_rejection_blocks_release_and_fetches_log(self):
        result, calls = self.run_signing("Invalid")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("xcrun log", calls)
        self.assertIn("refusing to release", result.stderr)

    def test_submit_failure_blocks_release(self):
        result, calls = self.run_signing("In Progress", submit_exit=1)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("xcrun log", calls)


if __name__ == "__main__":
    unittest.main()
