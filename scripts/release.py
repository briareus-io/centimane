#!/usr/bin/env python3
"""Validate release metadata, package and smoke-test the CLI, and publish from the workflow commit."""

import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tarfile
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[1]
TARGETS = (
    "aarch64-apple-darwin", "x86_64-apple-darwin",
    "aarch64-unknown-linux-musl", "x86_64-unknown-linux-musl",
)
COMPANIONS = ("LICENSE", "README.md")
MINIMUM_OKF = (0, 7, 0)
OKF_RELEASES = "https://github.com/briareus-io/okf/releases"
OKF_LATEST = "https://api.github.com/repos/briareus-io/okf/releases/latest"
CURL_HTTPS = (
    "curl", "--fail", "--silent", "--show-error", "--location",
    "--proto", "=https", "--proto-redir", "=https",
)
STABLE = re.compile(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)")
VERSION = re.compile(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}"
                     r"(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
                     r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?")


def run(*command, cwd=ROOT, **kwargs):
    return subprocess.run(command, cwd=cwd, check=True, **kwargs)


def output(*command, cwd=ROOT):
    return run(*command, cwd=cwd, stdout=subprocess.PIPE, text=True).stdout.strip()


def json_file(path):
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path, document):
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def archive_name(version, target):
    return f"centimane-{version}-{target}.tar.gz"


# Release metadata

def metadata():
    """Return the release version after checking that every published surface agrees."""
    version = tomllib.loads((ROOT / "cli/Cargo.toml").read_text())["package"]["version"]
    if not STABLE.fullmatch(version):
        raise ValueError(f"stable release version required in cli/Cargo.toml, found {version}")
    locked = [p for p in tomllib.loads((ROOT / "cli/Cargo.lock").read_text())["package"]
              if p["name"] == "centimane"]
    if [p["version"] for p in locked] != [version]:
        raise ValueError("cli/Cargo.lock does not record the Cargo.toml version")
    for host in ("codex", "claude"):
        manifest = json_file(ROOT / f"plugins/centimane/.{host}-plugin/plugin.json")
        if manifest.get("name") != "centimane" or manifest.get("version") != version:
            raise ValueError(f"plugins/centimane/.{host}-plugin/plugin.json must be centimane {version}")
    package = json_file(ROOT / "plugins/centimane/centimane-package.json")
    if package != {"format": 1, "version": version}:
        raise ValueError(f"plugins/centimane/centimane-package.json must record {version}")
    for catalog_path, expected in (
        (".agents/plugins/marketplace.json", {"source": "local", "path": "./plugins/centimane"}),
        (".claude-plugin/marketplace.json", "./plugins/centimane"),
    ):
        entries = [p for p in json_file(ROOT / catalog_path).get("plugins", [])
                   if p.get("name") == "centimane"]
        if (len(entries) != 1 or entries[0].get("source") != expected
                or (isinstance(expected, str) and entries[0].get("version") != version)):
            raise ValueError(f"{catalog_path} does not select Centimane {version}")
    notes = ROOT / "releases" / f"{version}.md"
    if not notes.is_file() or len(notes.read_text().strip()) <= 100:
        raise ValueError(f"detailed release notes required at releases/{version}.md")
    return version


# Native OKF dependency

def require_okf_version(version):
    if not isinstance(version, str) or not VERSION.fullmatch(version):
        raise ValueError(f"expected a semantic OKF version, found {version!r}")
    core, _, prerelease = version.split("+", 1)[0].partition("-")
    if any(re.fullmatch(r"0[0-9]+", part) for part in prerelease.split(".")):
        raise ValueError(f"expected a semantic OKF version, found {version!r}")
    numbers = tuple(int(part) for part in core.split("."))
    if numbers < MINIMUM_OKF or (numbers == MINIMUM_OKF and prerelease):
        minimum = ".".join(map(str, MINIMUM_OKF))
        raise ValueError(f"OKF {minimum} or later is required, found {version}")


def check_okf_report(observed):
    if not isinstance(observed, str) or not observed.startswith("okf "):
        raise ValueError(f"expected OKF version output, found {observed!r}")
    require_okf_version(observed.removeprefix("okf ").split(" ", 1)[0])
    return observed


def check_okf(executable="okf"):
    return check_okf_report(output(executable, "--version"))


def new_output(path):
    path = path.parent.resolve(strict=True) / path.name
    if path.is_relative_to(ROOT):
        raise ValueError("output must be outside the checkout")
    if path.exists() or path.is_symlink():
        raise ValueError(f"expected a new output directory: {path}")
    return path


def install_okf(args):
    destination = new_output(args.output)
    version = args.version
    if version is None:
        release = json.loads(output(*CURL_HTTPS, OKF_LATEST))
        tag = release.get("tag_name") if isinstance(release, dict) else None
        if not isinstance(tag, str) or not tag.startswith("v"):
            raise ValueError(f"expected an OKF release tag v<version>, found {tag!r}")
        version = tag[1:]
    require_okf_version(version)
    name = f"okf-{version}-{args.target}.tar.gz"
    base = f"{OKF_RELEASES}/download/v{version}"
    with tempfile.TemporaryDirectory(prefix=".centimane-okf-", dir=destination.parent) as tmp:
        scratch = Path(tmp)
        for filename in ("SHA256SUMS", name):
            run(*CURL_HTTPS, "--output", scratch / filename, f"{base}/{filename}")
        checksums = [
            line.split()[0] for line in (scratch / "SHA256SUMS").read_text().splitlines()
            if re.fullmatch(rf"[0-9a-f]{{64}}  {re.escape(name)}", line)
        ]
        if checksums != [digest(scratch / name)]:
            raise ValueError(f"native OKF archive checksum mismatch: {name}")
        extracted = extract_executable(scratch / name, scratch / "bin", "okf")
        observed = check_okf(extracted)
        if observed.split(" ")[:2] != ["okf", version]:
            raise ValueError(f"downloaded OKF {version}, but executable reported {observed}")
        extracted.parent.rename(destination)


# Archive and smoke test

def extract_executable(archive, destination, name):
    destination.mkdir()
    with tarfile.open(archive, mode="r:gz") as tar:
        executable = executable_entry(tar, archive.name, name)
        tar.extract(executable, destination, filter="data")
    return destination / name


def executable_entry(tar, archive_name, name):
    if sorted(tar.getnames()) != sorted((name, *COMPANIONS)):
        raise ValueError(f"unexpected archive entries: {archive_name}")
    executable = tar.getmember(name)
    if not executable.isfile() or executable.mode != 0o755:
        raise ValueError(f"{archive_name} must contain one executable {name} at its root")
    return executable


def write_archive(binary, archive):
    with archive.open("wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as compressed:
            with tarfile.open(fileobj=compressed, mode="w") as tar:
                for name, source, mode in (("centimane", binary, 0o755),
                                           *((c, ROOT / c, 0o644) for c in COMPANIONS)):
                    entry = tarfile.TarInfo(name)
                    entry.mode = mode
                    entry.size = source.stat().st_size
                    with source.open("rb") as data:
                        tar.addfile(entry, data)
    archive.chmod(0o644)


def check_native(target):
    machine = {"arm64": "aarch64", "aarch64": "aarch64", "x86_64": "x86_64"}.get(platform.machine())
    system = {"Darwin": "apple-darwin", "Linux": "unknown-linux-musl"}.get(platform.system())
    if f"{machine}-{system}" != target:
        raise ValueError(f"target {target} requires a native runner, found "
                         f"{platform.system()} / {platform.machine()}")


def check_static(binary):
    if platform.system() == "Linux" and "INTERP" in output("readelf", "-l", binary):
        raise ValueError("unexpected dynamic interpreter in the Linux executable")


def check_binary(centimane, version):
    observed = output(centimane, "--version")
    if observed != f"centimane {version}":
        raise ValueError(f"expected centimane {version}, found {observed}")


def check_smoke_context(context):
    expected_text = "Keep the first row when the export has no data."
    reading = context["reading"]
    if (context["reading_status"] != "complete" or len(reading) != 1
            or reading[0]["status"] != "delivered"
            or reading[0]["concept"] != "okf://product.smoke/contract"
            or reading[0]["heading"] != ["Export contract", "Empty exports"]
            or expected_text not in reading[0]["text"]):
        raise ValueError(f"extracted CLI did not deliver the declared smoke reading: {context}")


def smoke_cli(centimane, version, fixture):
    check_binary(centimane, version)
    help_text = output(centimane, "--help", cwd=fixture.parent)
    commands = help_text.partition("Commands:\n")[2].partition("\n\n")[0]
    if sorted(line.split()[0] for line in commands.splitlines() if line.strip()) != ["guidance", "plan"]:
        raise ValueError(f"unexpected user CLI commands in extracted help:\n{help_text}")
    okf_version = check_okf()
    fixture.mkdir()
    run("git", "init", "--quiet", fixture)
    (fixture / "okf-catalog.yaml").write_text(
        "catalog_version: 2\ndefault_bundle: planning.smoke\nbundles:\n"
        "  guidance.smoke:\n    location:\n      type: directory\n      path: guidance\n"
        "  planning.smoke:\n    location:\n      type: directory\n      path: planning\n"
        "  product.smoke:\n    location:\n      type: directory\n      path: product\n",
        encoding="utf-8",
    )
    for bundle, ontology in (
        ("guidance", "  GuidanceRule: {}\n  SkillConsultations: {}\n"),
        ("planning", "  WorkItem:\n    references:\n      parent:\n"
         "        target: Increment\n        cardinality: 1..1\n"
         "    relationships:\n      membership:\n        reference: parent\n"
         "        kind: part-of\n        inverse: contains\n  Increment: {}\n"),
        ("product", "  Specification: {}\n"),
    ):
        root = fixture / bundle
        root.mkdir()
        (root / "okf-bundle.yaml").write_text("manifest_version: 1\n", encoding="utf-8")
        (root / "ontology.yaml").write_text(
            f"okf_ontology: '0.1'\nconcepts:\n{ontology}", encoding="utf-8",
        )
    (fixture / "guidance/model-selection.md").write_text(
        "---\ntype: GuidanceRule\ntitle: Smoke model selection\ndecisions:\n- model-selection\n"
        "skills:\n- orchestrate\n"
        "owner: Fixture maintainers\n"
        "applies_when: A fixture requests a model and reasoning effort.\n"
        "effect: obligation\n---\n# Smoke model selection\n\nResolve the fixture assignment.\n",
        encoding="utf-8",
    )
    (fixture / "planning/increment.md").write_text(
        "---\ntype: Increment\ntitle: Release smoke\nplanning_id: SMOKE\nstate: Planned\n"
        "---\n# Release smoke\n",
        encoding="utf-8",
    )
    (fixture / "planning/check.md").write_text(
        "---\ntype: WorkItem\ntitle: Release smoke check\nplanning_id: SMOKE-1\nstate: Planned\n"
        "parent: /increment\nwrite_resources:\n- src/export.rs\nreading:\n"
        "- concept: okf://product.smoke/contract\n"
        "  heading:\n  - Export contract\n  - Empty exports\n"
        "  purpose: Establish the empty-export behavior.\n"
        "---\n# Release smoke check\n\nObserve the CLI reading a WorkItem.\n",
        encoding="utf-8",
    )
    (fixture / "product/contract.md").write_text(
        "---\ntype: Specification\ntitle: Export contract\n"
        "---\n# Export contract\n\n## Empty exports\n\n"
        "Keep the first row when the export has no data.\n",
        encoding="utf-8",
    )
    write_json(fixture / "execution.json", {
        "evidence": "release-smoke-fixture",
        "active_writers_complete": True,
        "active_writers": [],
        "candidates": [{
            "work_item": {"bundle": "planning.smoke", "planning_id": "SMOKE-1"},
            "hold": "clear", "assignment": "unassigned", "scope": "settled",
        }],
    })
    (fixture / ".gitignore").write_text(".okf-transaction.lock\n", encoding="utf-8")
    run("git", "add", ".", cwd=fixture)
    guidance = json.loads(output(
        centimane, "guidance", "check", "--target", fixture, "--consumer", "orchestrate",
        "--decision", "model-selection", "--json", cwd=fixture.parent,
    ))
    candidates = [(item["bundle"], item["id"]) for item in guidance["candidates"]]
    if guidance["status"] != "ready" or candidates != [("guidance.smoke", "/model-selection")]:
        raise ValueError(f"extracted CLI did not find the smoke guidance rule: {guidance}")
    selection_args = ("--bundle-id", "planning.smoke", "--record", "SMOKE-1", "--json")
    plan = json.loads(output(centimane, "plan", "context", *selection_args, cwd=fixture))
    selection = plan["result"]["selection"]
    if (not plan["scope"]["complete"] or selection["status"] != "resolved"
            or selection["record"] != {"bundle": "planning.smoke", "id": "/check"}
            or "Observe the CLI reading a WorkItem." not in plan["result"]["context"]["brief"]["body"]):
        raise ValueError(f"extracted CLI did not read the smoke WorkItem: {plan}")
    check_smoke_context(plan["result"]["context"])

    dispatch = json.loads(output(
        centimane, "plan", "prepare-dispatch", *selection_args,
        "--execution-file", "execution.json", cwd=fixture,
    ))
    prepared = dispatch["result"]
    items = prepared["items"]
    if (not dispatch["scope"]["complete"] or prepared["batch"]["status"] != "ready"
            or not prepared.get("base") or len(items) != 1 or items[0]["status"] != "ready"
            or items[0]["record"] != selection["record"]):
        raise ValueError(f"extracted CLI did not prepare guarded dispatch: {dispatch}")
    check_smoke_context(items[0]["context"])
    return okf_version


def package(args, version):
    """Archive a native release binary, then smoke-test the extracted copy."""
    check_native(args.target)
    destination = new_output(args.output)
    binary = args.binary.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix=".centimane-package-", dir=destination.parent) as tmp:
        scratch = Path(tmp)
        dist = scratch / "dist"
        dist.mkdir()
        archive = dist / archive_name(version, args.target)
        write_archive(binary, archive)
        extracted = extract_executable(archive, scratch / "extracted", "centimane")
        check_static(extracted)
        okf_version = smoke_cli(extracted, version, scratch / "smoke")
        print(f"Smoke-tested {archive.name} with {okf_version}")
        dist.rename(destination)


# Publication from the exact workflow commit

def remote_tag_commit(tag):
    refs = output("git", "ls-remote", "origin", f"refs/tags/{tag}", f"refs/tags/{tag}^{{}}")
    return refs.splitlines()[-1].split()[0] if refs else None


def release_state(tag):
    # Listing avoids treating authentication/network errors as a missing release.
    releases = json.loads(output("gh", "api", "--paginate", "--slurp",
                                 f"repos/{os.environ['GITHUB_REPOSITORY']}/releases?per_page=100"))
    return next((r for page in releases for r in page if r["tag_name"] == tag), None)


def prepare(version):
    tag = f"v{version}"
    state = release_state(tag)
    publish = state is None or state["draft"]
    if publish:
        # Existing tags/drafts must refer to this exact commit; never move a tag.
        commit = remote_tag_commit(tag)
        if commit is not None and commit != os.environ["GITHUB_SHA"]:
            raise ValueError(f"existing tag {tag} belongs to another commit")
        if state is not None and commit is None:
            raise ValueError("draft has no tag; inspect it manually before retrying")
    with open(os.environ["GITHUB_OUTPUT"], "a") as stream:
        stream.write(f"version={version}\npublish={str(publish).lower()}\n")
    print(f"Release {tag}: {'publish' if publish else 'already published'}")


def publish(version, assets):
    tag = f"v{version}"
    state = release_state(tag)
    if state and not state["draft"]:
        print("Already published; leaving release unchanged.")
        return
    expected = {archive_name(version, target) for target in TARGETS}
    if {p.name for p in assets.glob("*.tar.gz")} != expected:
        raise ValueError("incomplete artifact set")
    for name in sorted(expected):
        with tarfile.open(assets / name, mode="r:gz") as tar:
            executable_entry(tar, name, "centimane")
    (assets / "SHA256SUMS").write_text("".join(
        f"{digest(assets / name)}  {name}\n" for name in sorted(expected)))
    sha = os.environ["GITHUB_SHA"]
    commit = remote_tag_commit(tag)
    if commit is None:
        run("git", "tag", tag, sha)
        run("git", "push", "origin", f"refs/tags/{tag}")
    elif commit != sha:
        raise ValueError(f"tag {tag} selects {commit}, expected {sha}")
    notes = ROOT / "releases" / f"{version}.md"
    if state is None:
        run("gh", "release", "create", tag, "--verify-tag", "--draft",
            "--title", tag, "--notes-file", notes)
    else:
        run("gh", "release", "edit", tag, "--notes-file", notes)
    run("gh", "release", "upload", tag, "--clobber",
        *(assets / name for name in sorted(expected)), assets / "SHA256SUMS",
        ROOT / "scripts/install.sh")
    run("gh", "release", "edit", tag, "--draft=false", "--latest")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("validate", help="check release metadata and print the version")
    commands.add_parser("prepare", help="decide whether this workflow commit publishes")
    bootstrap = commands.add_parser("install-okf", help="install the native OKF release dependency")
    bootstrap.add_argument("--target", required=True, choices=TARGETS)
    bootstrap.add_argument("--output", required=True, type=Path, help="new directory outside checkout")
    bootstrap.add_argument("--version", help="select an exact OKF release (default: latest stable release)")
    archive = commands.add_parser("package", help="archive and smoke-test a native release binary")
    archive.add_argument("--target", required=True, choices=TARGETS)
    archive.add_argument("--binary", required=True, type=Path)
    archive.add_argument("--output", required=True, type=Path, help="new directory outside checkout")
    upload = commands.add_parser("publish", help="tag the workflow commit and publish all assets")
    upload.add_argument("--assets", required=True, type=Path, help="directory with every target archive")
    args = parser.parse_args()
    try:
        if args.command == "install-okf":
            install_okf(args)
            return
        version = metadata()
        if args.command == "prepare":
            prepare(version)
        elif args.command == "package":
            package(args, version)
        elif args.command == "publish":
            publish(version, args.assets)
        else:
            print(f"Release metadata valid: {version}")
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError, tarfile.TarError) as error:
        parser.exit(1, f"release: {error}\n")


if __name__ == "__main__":
    sys.exit(main())
