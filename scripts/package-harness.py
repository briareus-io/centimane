#!/usr/bin/env python3
"""Build, stage, or check the shared Git marketplace tree."""

import argparse
from contextlib import contextmanager
import fcntl
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import stat
import subprocess
import sys
import tempfile
import unicodedata
from uuid import uuid4


ROOT = Path(__file__).resolve().parents[1]
PLUGIN = "centimane"
MARKETPLACE = "centimane"
DESCRIPTION = "Shared product knowledge and coordinated software delivery."
PACKAGE_CONFIGURATION = ("harness.yaml", "okf-catalog.yaml")
LOCKS = {".harness.lock", ".okf-transaction.lock"}
PLUGIN_PATH = Path("plugins") / PLUGIN
CATALOG_PATHS = (Path(".agents/plugins/marketplace.json"), Path(".claude-plugin/marketplace.json"))
OWNED = (PLUGIN_PATH, *CATALOG_PATHS)
VERSION = re.compile(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}"
                     r"(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
                     r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?")


def files(root, authored=False):
    """Yield relative paths in stable order and refuse aliases to external inputs."""
    if not stat.S_ISDIR(root.lstat().st_mode):
        raise ValueError(f"expected a directory: {root}")
    names = set()
    for path in sorted(root.iterdir()):
        mode = path.lstat().st_mode
        name = unicodedata.normalize("NFC", path.name.casefold())
        if authored and name == ".okf-transaction":
            raise ValueError(f"interrupted OKF operation at {path}")
        if authored and name in LOCKS:
            if name != path.name or not stat.S_ISREG(mode):
                raise ValueError(f"invalid native lock path: {path}")
            continue
        if (name in names or "\\" in path.name or re.match(r"^[A-Za-z]:", path.name)
                or any(unicodedata.category(char) in {"Cc", "Cs"} for char in path.name)):
            raise ValueError(f"nonportable package path: {path}")
        names.add(name)
        if stat.S_ISDIR(mode):
            for child in files(path):
                yield Path(path.name) / child
        elif stat.S_ISREG(mode):
            yield Path(path.name)
        else:
            raise ValueError(f"expected a regular file or directory: {path}")


def write_file(path, data, mode=0o644):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    path.chmod(mode)


def write_json(path, document):
    write_file(path, (json.dumps(document, indent=2) + "\n").encode("utf-8"))


def copy_file(source, destination):
    mode = source.lstat().st_mode
    if not stat.S_ISREG(mode):
        raise ValueError(f"expected a regular file: {source}")
    write_file(destination, source.read_bytes(), 0o755 if mode & 0o111 else 0o644)


def copy_tree(source, destination, authored=False):
    destination.mkdir(parents=True)
    for path in files(source, authored):
        copy_file(source / path, destination / path)


def normalized_directories(root):
    root.chmod(0o755)
    for path in root.rglob("*"):
        if path.is_dir():
            path.chmod(0o755)


def catalog_check(read_root, environment):
    result = subprocess.run(
        ["okf", "--catalog", "okf-catalog.yaml", "catalog", "--json"],
        cwd=read_root,
        env=environment,
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    )
    bundle_root = read_root / "harness-src"
    available = set()
    for line in result.stdout.splitlines():
        row = json.loads(line)
        if row["kind"] != "bundle-registration":
            continue
        root = Path(row["root"]).resolve()
        if not root.is_relative_to(read_root):
            raise ValueError(f"catalog registration escapes the package: {row['id']}")
        if row["available"]:
            if not root.is_relative_to(bundle_root):
                raise ValueError(f"package asset registration must use harness-src/: {row['id']}")
            available.add(root)
    if bundle_root not in available:
        raise ValueError("package catalog must register harness-src/")


def marketplace_metadata(marketplace, version):
    plugin = marketplace / PLUGIN_PATH
    manifest = {
        "name": PLUGIN, "version": version, "description": DESCRIPTION, "author": {"name": "Centimane"},
        "homepage": "https://github.com/briareus-io/centimane", "license": "MIT",
    }
    write_json(plugin / ".codex-plugin/plugin.json", {**manifest, "skills": "./skills/"})
    write_json(plugin / ".claude-plugin/plugin.json", manifest)
    source = f"./plugins/{PLUGIN}"
    write_json(marketplace / CATALOG_PATHS[0], {
        "name": MARKETPLACE,
        "plugins": [{
            "name": PLUGIN,
            "source": {"source": "local", "path": source},
            "policy": {"installation": "AVAILABLE", "authentication": "ON_INSTALL"},
            "category": "Developer Tools",
            "interface": {"displayName": "Centimane"},
        }],
    })
    write_json(marketplace / CATALOG_PATHS[1], {
        "name": MARKETPLACE,
        "description": DESCRIPTION,
        "owner": {"name": "Centimane"},
        "plugins": [{**manifest, "source": source}],
    })


def okf_environment(scratch):
    environment = os.environ.copy()
    for variable in ("OKF_BUNDLE", "OKF_CATALOG_OVERRIDES", "OKF_SETTINGS_OVERRIDES"):
        environment.pop(variable, None)
    environment["OKF_CACHE_DIR"] = str(scratch / "okf-cache")
    return environment


@contextmanager
def source_lock(source):
    root = source / "harness-src"
    journal = root / ".okf-transaction"
    lock = root / ".okf-transaction.lock"

    def inspect():
        if os.path.lexists(journal):
            raise ValueError(f"interrupted OKF operation at {journal}")
        try:
            info = lock.lstat()
        except FileNotFoundError:
            return None
        if not stat.S_ISREG(info.st_mode):
            raise ValueError(f"expected a regular OKF lock: {lock}")
        return info.st_dev, info.st_ino

    if not stat.S_ISDIR(root.lstat().st_mode):
        raise ValueError(f"expected a directory: {root}")
    initial = inspect()
    descriptor = None
    try:
        if initial is not None:
            descriptor = os.open(lock, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
            info = os.fstat(descriptor)
            if not stat.S_ISREG(info.st_mode) or (info.st_dev, info.st_ino) != initial:
                raise ValueError(f"OKF source lock changed: {lock}")
            try:
                fcntl.flock(descriptor, fcntl.LOCK_SH | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise ValueError(f"native OKF operation owns {lock}") from error
        if inspect() != initial:
            raise ValueError(f"OKF source lock changed: {lock}")
        yield
        if inspect() != initial:
            raise ValueError(f"OKF source lock changed: {lock}")
    finally:
        if descriptor is not None:
            os.close(descriptor)


CONSULTATION_HEADER = "| Decision | Skills | When they consult guidance |"
CONSULTATION_KEY = re.compile(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*")
CONSULTATION_ROW = re.compile(r"\| `([^`|]+)` \| (`[^`|]+`(?:, `[^`|]+`)*) \| ([^|\s][^|]*) \|")


def consultation_table(text):
    """Return (decision key, skill IDs, when text) rows of the shared consultation table."""
    lines = text.splitlines()
    if lines.count(CONSULTATION_HEADER) != 1:
        raise ValueError("project-guidance procedure requires exactly one consultation table")
    start = lines.index(CONSULTATION_HEADER) + 1
    if start >= len(lines) or lines[start] != "| --- | --- | --- |":
        raise ValueError("consultation table requires its separator row")
    rows = []
    for line in lines[start + 1:]:
        if not line.startswith("|"):
            break
        match = CONSULTATION_ROW.fullmatch(line)
        if match is None:
            raise ValueError(f"malformed consultation row: {line}")
        key, skills, when = match.groups()
        rows.append((key, [skill.strip("`") for skill in skills.split(", ")], when))
    if not rows:
        raise ValueError("consultation table has no rows")
    return rows


def check_consultations(assets):
    """Reject a malformed, repeated or unknown-skill row in the shared consultation table, and a
    skill whose authored consultation text or procedure declaration disagrees with the table."""
    from package_render import document

    procedure = assets / "resources/procedures/project-guidance.md"
    known = {path.stem for path in (assets / "skills").glob("*.md") if path.name != "index.md"}
    seen = set()
    consulted = {}
    for key, skills, _ in consultation_table(procedure.read_text(encoding="utf-8")):
        if not CONSULTATION_KEY.fullmatch(key):
            raise ValueError(f"invalid consultation decision key: {key}")
        if key in seen:
            raise ValueError(f"repeated consultation decision key: {key}")
        seen.add(key)
        if len(set(skills)) != len(skills):
            raise ValueError(f"repeated skill in consultation {key}: {', '.join(skills)}")
        for skill in skills:
            if skill not in known:
                raise ValueError(f"consultation {key} names unknown skill: {skill}")
            consulted.setdefault(skill, []).append(key)

    # Each consulting skill keeps an authored sentence naming its keys. Other mentions, such as a
    # skill checking another skill's lookup, are allowed.
    shared = "resources/procedures/project-guidance.md"
    for skill in sorted(known):
        path = assets / "skills" / f"{skill}.md"
        fields, body = document(path.read_text(encoding="utf-8"), path)
        resources = fields.get("resources") or []
        declared = any((entry.get("source") if isinstance(entry, dict) else entry) == shared
                       for entry in resources)
        keys = consulted.get(skill, [])
        if declared and not keys:
            raise ValueError(f"skill {skill} declares {shared} but no consultation row names it")
        if keys and not declared:
            raise ValueError(f"consulting skill {skill} does not declare {shared}")
        missing = [key for key in keys if f"`{key}`" not in body]
        if missing:
            raise ValueError(f"skill {skill} does not name its consultation keys: "
                             + ", ".join(missing))


def local_candidate(source, version, scratch):
    # Keep local build imports and any bytecode side effects out of the checkout.
    sys.dont_write_bytecode = True
    from package_render import compose, safe_path, yaml_mapping

    if not VERSION.fullmatch(version):
        raise ValueError(f"expected a release version without its v prefix: {version}")
    marketplace = scratch / "marketplace"
    plugin = marketplace / PLUGIN_PATH
    with source_lock(source):
        for path in PACKAGE_CONFIGURATION:
            copy_file(source / path, plugin / path)
        copy_tree(source / "harness-src", plugin / "harness-src", authored=True)
        if any(observe(source / path) != observe(plugin / path) for path in PACKAGE_CONFIGURATION):
            raise ValueError("package configuration changed while taking the source snapshot")
        if inventory(source / "harness-src", authored=True) != inventory(plugin / "harness-src"):
            raise ValueError("asset inputs changed while taking the source snapshot")

    check_consultations(plugin / "harness-src")

    # Native OKF may create a lock during reads. No file written there becomes a shipped file.
    read_root = scratch / "okf-input"
    copy_tree(plugin, read_root)
    catalog = read_root / "okf-catalog.yaml"
    # Check raw YAML before asking OKF to resolve the catalog, including duplicate keys.
    registrations = yaml_mapping(catalog.read_text(encoding="utf-8"), catalog)["bundles"]
    if not isinstance(registrations, dict):
        raise ValueError("package catalog requires a bundles mapping")
    for registration in registrations.values():
        if not isinstance(registration, dict) or not isinstance(registration.get("location"), dict):
            raise ValueError("package catalog requires a location for each bundle")
        location = registration["location"]
        if location.get("type") != "directory":
            raise ValueError("package catalog requires local directory registrations")
        safe_path(location.get("path"))
    environment = okf_environment(scratch)
    catalog_check(read_root, environment)
    write_json(plugin / "centimane-package.json", {"format": 1, "version": version})
    marketplace_metadata(marketplace, version)
    generated = compose(plugin, read_root, environment, PLUGIN)
    for path, (data, executable) in sorted(generated.items()):
        write_file(plugin / path, data, 0o755 if executable else 0o644)
    normalized_directories(marketplace)
    return marketplace


def observe(path):
    try:
        mode = path.lstat().st_mode
    except FileNotFoundError:
        return None
    if not stat.S_ISREG(mode):
        raise ValueError(f"expected a regular file: {path}")
    return path.read_bytes(), bool(mode & 0o111)


def inventory(root, *, authored=False):
    return {path: observe(root / path) for path in files(root, authored)}


def inspect_destination(root, relative, *, leaf_directory=False):
    """Reject symlinks, file/directory conflicts and aliases even on case-sensitive volumes."""
    path = root
    for index, component in enumerate(relative.parts):
        key = unicodedata.normalize("NFC", component.casefold())
        if path.is_dir():
            for entry in path.iterdir():
                if entry.name != component and unicodedata.normalize("NFC", entry.name.casefold()) == key:
                    raise ValueError(f"portable destination collision at {path / component} with {entry}")
        path /= component
        try:
            mode = path.lstat().st_mode
        except FileNotFoundError:
            return root / relative
        directory = leaf_directory or index != len(relative.parts) - 1
        expected = stat.S_ISDIR if directory else stat.S_ISREG
        if not expected(mode):
            raise ValueError(f"unsafe marketplace destination: {path}")
    return path


def marketplace_files(root):
    plugin = inspect_destination(root, PLUGIN_PATH, leaf_directory=True)
    result = ({PLUGIN_PATH / path: value for path, value in inventory(plugin).items()}
              if plugin.is_dir() else {})
    for relative in CATALOG_PATHS:
        value = observe(inspect_destination(root, relative))
        if value is not None:
            result[relative] = value
    return result


def git(root, *args):
    return subprocess.run(["git", "--no-replace-objects", *args], cwd=root,
                          capture_output=True, check=True).stdout


def indexed_outputs(root):
    if Path(os.fsdecode(git(root, "rev-parse", "--show-toplevel")).rstrip("\n")).resolve() != root:
        raise ValueError(f"expected the Git repository root at {root}")
    rows = git(root, "ls-files", "--stage", "-z", "--", *map(str, OWNED)).split(b"\0")
    result = {}
    for row in filter(None, rows):
        metadata, path = row.split(b"\t", 1)
        mode, blob, stage = metadata.split()
        relative = Path(os.fsdecode(path))
        if stage != b"0" or mode not in {b"100644", b"100755"}:
            raise ValueError(f"unresolved or unsafe indexed marketplace destination: {relative}")
        result[relative] = (blob.decode("ascii"), mode == b"100755")
    return result


def differences(intended, current):
    for path in sorted(intended.keys() | current.keys()):
        if path not in current:
            yield f"missing: {path}"
        elif path not in intended:
            yield f"extra: {path}"
        elif intended[path] != current[path]:
            wanted_bytes, wanted_executable = intended[path]
            live_bytes, live_executable = current[path]
            kinds = []
            if wanted_bytes != live_bytes:
                kinds.append("bytes")
            if wanted_executable != live_executable:
                kinds.append("executable mode")
            yield f"changed ({', '.join(kinds)}): {path}"


@contextmanager
def output_parent(root, relative, *, create):
    """Open checkout directories by component so a symlink swap cannot redirect a write."""
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_DIRECTORY
    parent = os.open(root, flags)
    try:
        for name in relative.parent.parts:
            if create:
                try:
                    os.mkdir(name, dir_fd=parent)
                except FileExistsError:
                    pass
            child = os.open(name, flags, dir_fd=parent)
            os.close(parent)
            parent = child
        yield parent
    finally:
        os.close(parent)


def observe_at(parent, name):
    try:
        descriptor = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=parent)
    except FileNotFoundError:
        return None
    with os.fdopen(descriptor, "rb") as source:
        mode = os.fstat(source.fileno()).st_mode
        if not stat.S_ISREG(mode):
            raise ValueError(f"expected a regular destination file: {name}")
        return source.read(), bool(mode & 0o111)


def replace_output(parent, relative, baseline, candidate):
    name = relative.name
    if candidate is None:
        temporary = None
    else:
        data, executable = candidate
        temporary = f".centimane-package-{uuid4().hex}"
        descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600, dir_fd=parent)
        try:
            with os.fdopen(descriptor, "wb") as output:
                output.write(data)
                os.fchmod(output.fileno(), 0o755 if executable else 0o644)
        except BaseException:
            os.unlink(temporary, dir_fd=parent)
            raise
    try:
        live = observe_at(parent, name)
        if live == candidate:
            return False
        if live != baseline:
            raise ValueError(f"marketplace destination changed during application: {relative}")
        if temporary is None:
            os.unlink(name, dir_fd=parent)
        else:
            os.replace(temporary, name, src_dir_fd=parent, dst_dir_fd=parent)
            temporary = None
        return True
    finally:
        if temporary is not None:
            try:
                os.unlink(temporary, dir_fd=parent)
            except FileNotFoundError:
                pass


def apply_candidate(root, intended, current):
    index = indexed_outputs(root)
    changes = {}
    conflicts = []
    for relative in sorted(index.keys() | intended.keys() | current.keys()):
        live, candidate = current.get(relative), intended.get(relative)
        if live == candidate:
            continue
        entry = index.get(relative)
        baseline = (git(root, "cat-file", "blob", entry[0]), entry[1]) if entry else None
        # A candidate's path must also work against the live directory structure.
        inspect_destination(root, relative)
        if live != baseline:
            conflicts.append(str(relative))
        else:
            changes[relative] = (baseline, candidate)
    if conflicts:
        raise ValueError(
            "preserving divergent marketplace destinations that differ from both the Git index "
            "baseline and the new candidate:\n" + "\n".join(conflicts)
            + "\nInspect the listed paths with git diff. If they contain your reviewed prior "
            "generated output, stage those paths before rebuilding. Reconcile any other "
            "changes before retrying."
        )

    if indexed_outputs(root) != index:
        raise ValueError("the Git index changed during marketplace preflight")
    updated = []
    pending = None
    try:
        for relative, (baseline, candidate) in changes.items():
            path = inspect_destination(root, relative)
            if observe(path) == candidate:
                continue
            with output_parent(root, relative, create=baseline is None) as parent:
                pending = relative
                if replace_output(parent, relative, baseline, candidate):
                    updated.append(relative)
                pending = None
        remaining = list(differences(intended, marketplace_files(root)))
        if remaining:
            raise ValueError("marketplace changed during application:\n" + "\n".join(remaining))
    except (OSError, ValueError, KeyboardInterrupt) as error:
        landed = ", ".join(map(str, updated)) or "none observed"
        detail = f"\nrecheck interrupted path: {pending}" if pending is not None else ""
        raise ValueError(f"{error}\nmarketplace paths updated before stopping: {landed}{detail}") from error
    return len(updated)


def maintainer_build(source, output, check):
    import tomllib

    configuration = tomllib.loads((ROOT / "cli/Cargo.toml").read_text(encoding="utf-8"))
    version = configuration["package"]["version"]
    if output is not None:
        output = output.parent.resolve(strict=True) / output.name
        if output.is_relative_to(source) or output.is_relative_to(ROOT) or os.path.lexists(output):
            raise ValueError(f"staging requires a new directory outside the checkout: {output}")
    parent = output.parent if output is not None else None
    with tempfile.TemporaryDirectory(prefix=".centimane-marketplace-", dir=parent) as scratch_dir:
        scratch = Path(scratch_dir).resolve()
        if scratch.is_relative_to(ROOT) or scratch.is_relative_to(source):
            raise ValueError(f"build scratch must be outside the checkout and inputs: {scratch}")
        candidate = local_candidate(source, version, scratch)
        intended = marketplace_files(candidate)
        if output is not None:
            output.mkdir()
            try:
                for path in sorted(candidate.iterdir()):
                    path.rename(output / path.name)
                output.chmod(0o755)
            except OSError:
                shutil.rmtree(output)
                raise
            print(output)
            return 0

        current = marketplace_files(ROOT)
        if check:
            mismatches = list(differences(intended, current))
            if mismatches:
                print("\n".join(mismatches), file=sys.stderr)
                return 1
            print(f"Marketplace matches the local build for {version}")
        else:
            updated = apply_candidate(ROOT, intended, current)
            print(f"Marketplace build for {version} updated {updated} paths")
    return 0


REQUIREMENTS = ("PyYAML>=6.0.3", "packaging", "markdown-it-py==4.0.0", "mdurl==0.1.2")
REEXEC_MARKER = "CENTIMANE_PACKAGE_REEXEC"


def package_venv():
    configured = os.environ.get("CENTIMANE_PACKAGE_VENV")
    if configured:
        return Path(configured).expanduser()
    cache = os.environ.get("XDG_CACHE_HOME") or str(Path.home() / ".cache")
    return Path(cache) / "centimane" / "package-venv"


def venv_python(venv):
    return venv / "bin" / "python"


def dependencies_ready(python):
    """Return whether the interpreter can import the render module and its pinned dependencies."""
    if not python.is_file():
        return False
    probe = "import sys; sys.path.insert(0, sys.argv[1]); import package_render"
    try:
        return subprocess.run(
            [str(python), "-B", "-c", probe, str(Path(__file__).resolve().parent)],
            capture_output=True,
        ).returncode == 0
    except OSError:
        return False


def reexec(python):
    environment = dict(os.environ, **{REEXEC_MARKER: "1"})
    sys.stdout.flush()
    os.execve(str(python), [str(python), "-B", str(Path(__file__).resolve()), *sys.argv[1:]],
              environment)


def bootstrap_command(venv):
    """Return the one shell command that creates the reusable environment."""
    requirements = " ".join(shlex.quote(item) for item in REQUIREMENTS)
    target, python = shlex.quote(str(venv)), shlex.quote(str(venv_python(venv)))
    if shutil.which("uv"):
        return (f"uv venv --python '>=3.11' {target} && "
                f"uv pip install --python {python} {requirements}")
    return f"python3 -m venv {target} && {python} -m pip install {requirements}"


def create_environment(venv):
    if venv.exists() and not dependencies_ready(venv_python(venv)):
        raise ValueError(f"{venv} exists but does not provide the dependencies; remove it and "
                         "rerun with --bootstrap")
    if not venv.exists():
        venv.parent.mkdir(parents=True, exist_ok=True)
        print(f"package-harness: creating {venv}", file=sys.stderr)
        subprocess.run(bootstrap_command(venv), shell=True, check=True)


def ensure_environment(bootstrap):
    """Use the stable virtual environment when this interpreter lacks the dependencies."""
    # Keep the import probe's bytecode out of the checkout.
    sys.dont_write_bytecode = True
    try:
        import package_render  # noqa: F401
        return
    except (ValueError, ImportError) as error:
        missing = error
    if os.environ.get(REEXEC_MARKER):
        raise missing
    venv = package_venv()
    python = venv_python(venv)
    if not dependencies_ready(python):
        if not bootstrap:
            command = bootstrap_command(venv)
            raise ValueError(f"{missing}\nOne-time setup (never touches the system Python):\n"
                             f"  {command}\nor rerun this invocation with --bootstrap. Later "
                             "runs reuse the environment automatically.")
        create_environment(venv)
    reexec(python)


def main():
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=(
            "The maintainer build requires Python 3.11+ and native OKF 0.7.0+.\n"
            "Dependencies: PyYAML>=6.0.3, packaging, markdown-it-py==4.0.0, mdurl==0.1.2.\n"
            "When this interpreter lacks them, the script reruns itself with the virtual\n"
            "environment at ${XDG_CACHE_HOME:-~/.cache}/centimane/package-venv (override with\n"
            "CENTIMANE_PACKAGE_VENV) if it provides them. To create it, add --bootstrap to any\n"
            "invocation, for example\n"
            "  python3 scripts/package-harness.py --bootstrap --check\n"
            "or run the exact command printed by the failure message. Bootstrap uses uv when on\n"
            "PATH, else python3 -m venv and pip, needs package index access, and never installs\n"
            "into the system Python. Without --bootstrap nothing is installed.\n"
            "Version comes from cli/Cargo.toml.\n\n"
            "In-place builds use the Git index as the baseline for generated paths.\n"
            "Review and stage prior generated output before an in-place rebuild from changed\n"
            "inputs. Use --output to inspect a new candidate without updating the checkout."
        ),
    )
    parser.add_argument("--source", type=Path,
                        help="authored distribution inputs (default: repository package/)")
    target = parser.add_mutually_exclusive_group()
    target.add_argument("--output", type=Path, help="stage the result in a new external directory")
    target.add_argument("--check", action="store_true", help="compare the marketplace working tree")
    parser.add_argument("--bootstrap", action="store_true",
                        help="create the reusable dependency environment if missing, then rerun")
    args = parser.parse_args()
    if args.source is not None and args.output is None:
        parser.error("an alternate --source requires --output")
    try:
        ensure_environment(args.bootstrap)
        source = args.source or ROOT / "package"
        if args.source is None and source.is_symlink():
            raise ValueError(f"expected a package input directory within the checkout: {source}")
        return maintainer_build(source.resolve(strict=True), args.output, args.check)
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        detail = error.stderr.decode("utf-8", errors="replace").strip() if (
            isinstance(error, subprocess.CalledProcessError) and isinstance(error.stderr, bytes)
        ) else ""
        suffix = "\n" + detail if detail else ""
        parser.exit(1, f"package-harness: {error}{suffix}\n")


if __name__ == "__main__":
    sys.exit(main())
