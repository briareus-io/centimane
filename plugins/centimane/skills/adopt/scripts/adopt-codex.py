#!/usr/bin/env python3
"""Connect an explicitly selected Centimane package to one Codex discovery layer."""

import argparse
import fcntl
import json
import os
import re
import sys
import tempfile
from pathlib import Path

try:
    import tomllib
except ModuleNotFoundError:
    sys.exit("Adopt requires Python 3.11 or later.")

IDENTITY = re.compile(r"[a-z0-9][a-z0-9_-]*@[a-z0-9][a-z0-9_-]*")
ROLE_ID = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_-]*")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read_json(path):
    try:
        value = json.loads(path.read_text())
    except ValueError as exc:
        raise ValueError(f"{path}: {exc}") from exc
    require(isinstance(value, dict), f"expected an object in {path}")
    return value


def read_toml(path):
    try:
        return tomllib.loads(path.read_text())
    except ValueError as exc:
        raise ValueError(f"{path}: {exc}") from exc


def package_marker_version(root):
    package = read_json(root / "centimane-package.json")
    require(type(package.get("format")) is int and package["format"] == 1,
            f"{root}: unsupported Centimane package format")
    version = package.get("version")
    require(isinstance(version, str) and version, f"{root}: invalid package version")
    return version


def manifest_version(path, name):
    manifest = read_json(path)
    require(manifest.get("name") == name, f"{path}: expected plugin {name}")
    version = manifest.get("version")
    require(isinstance(version, str) and version, f"{path}: invalid plugin version")
    return version


def package_version(root, name):
    version = manifest_version(root / ".codex-plugin/plugin.json", name)
    require(package_marker_version(root) == version, f"{root}: inconsistent package version")
    return version


def validate_package(root, name, version):
    require(package_version(root, name) == version,
            f"{root}: expected package and plugin version {version}")
    require((root / "harness-src/okf-bundle.yaml").is_file(),
            f"{root}: missing canonical harness source bundle")
    roles = root / "project-roles"
    require(roles.is_dir() and not roles.is_symlink(), f"{root}: missing packaged role directory")
    definitions = list(roles.iterdir())
    require(definitions, f"{roles}: no role definitions")
    names = set()
    for path in definitions:
        require(path.is_file() and not path.is_symlink() and path.suffix == ".toml",
                f"unexpected packaged role resource: {path}")
        role = read_toml(path)
        role_id = role.get("name")
        require(isinstance(role_id, str) and ROLE_ID.fullmatch(role_id),
                f"{path}: invalid native role ID")
        require(role_id not in names, f"{path}: duplicate role ID {role_id}")
        for field in ("description", "developer_instructions"):
            require(isinstance(role.get(field), str) and role[field].strip(),
                    f"{path}: missing role {field}")
        names.add(role_id)
    return names


def check_layer(directory, link, names):
    def walk(path, ancestors):
        resolved = path.resolve(strict=True)
        require(resolved not in ancestors, f"role discovery directory cycle: {path}")
        for child in path.iterdir():
            if child == link:
                continue
            if child.is_dir():
                walk(child, ancestors | {resolved})
            elif child.suffix == ".toml":
                role_id = read_toml(child).get("name")
                require(isinstance(role_id, str) and ROLE_ID.fullmatch(role_id),
                        f"{child}: invalid native role ID")
                require(role_id not in names, f"same-layer role ID {role_id} in {child}")

    if directory.is_dir():
        walk(directory, set())
    config = directory.parent / "config.toml"
    if config.exists():
        custom_roles = read_toml(config).get("agents", {})
        require(isinstance(custom_roles, dict), f"invalid agents table in {config}")
        for role_id in custom_roles.keys() & names:
            require(not isinstance(custom_roles[role_id], dict),
                    f"same-layer role ID {role_id} in {config}")


def directory_slot(path):
    require(not path.is_symlink() and (not path.exists() or path.is_dir()),
            f"unexpected directory destination: {path}")


def link_target(path):
    if path.is_symlink():
        return path.readlink()
    require(not path.exists(), f"unrelated destination: {path}")
    return None


def current_package(pointer, *, refresh=False):
    target = link_target(pointer)
    require(target is None or target.is_absolute(), f"unrelated package pointer: {pointer}")
    if target is not None and target.exists():
        name = pointer.name.split("@")[0]
        try:
            package_version(target, name)
        except FileNotFoundError:
            if not refresh:
                raise
            # A cache may have lost part of the selected installation. Preserve links to
            # unrelated directories and fail on contradictory metadata that still exists.
            manifests = [target / ".codex-plugin/plugin.json", target / ".claude-plugin/plugin.json"]
            versions = [manifest_version(path, name) for path in manifests if os.path.lexists(path)]
            if os.path.lexists(target / "centimane-package.json"):
                versions.append(package_marker_version(target))
            if not versions:
                raise
            require(len(set(versions)) == 1, f"{target}: inconsistent surviving package metadata")
    return target


def set_link(path, target, previous):
    require(link_target(path) == previous, f"destination changed during adoption: {path}")
    if previous is None:
        path.symlink_to(target, target_is_directory=True)
    elif previous != target:
        with tempfile.TemporaryDirectory(prefix=".centimane-link-", dir=path.parent) as tmp:
            pending = Path(tmp) / "next"
            pending.symlink_to(target, target_is_directory=True)
            require(link_target(path) == previous, f"destination changed during adoption: {path}")
            pending.replace(path)


def install(config_root, package, identity, replace_source, names):
    agents = config_root / "agents"
    pointers = config_root / "centimane-packages"
    link = agents / "centimane"
    pointer = pointers / identity
    target = pointer / "project-roles"
    for path in (config_root, agents, pointers):
        directory_slot(path)
    previous_link = link_target(link)
    previous_package = None
    if previous_link is not None:
        previous_identity = previous_link.parent.name
        require(IDENTITY.fullmatch(previous_identity)
                and previous_link == pointers / previous_identity / "project-roles",
                f"unrelated discovery link: {link} -> {previous_link}")
        previous_package = current_package(previous_link.parent, refresh=previous_identity == identity)
        require(previous_package is not None,
                f"missing or unrelated managed package pointer: {previous_link.parent}")
        if previous_identity != identity:
            require(replace_source == previous_identity,
                    f"{link} belongs to {previous_identity}; select --replace-source {previous_identity}")
        else:
            require(replace_source is None, f"{link} is already assigned to {identity}")
    else:
        require(replace_source is None, f"no source to replace at {link}")
    previous_pointer = previous_package if previous_link == target else current_package(pointer)
    if previous_pointer is not None and not previous_pointer.exists():
        require(previous_link == target, f"dangling package pointer with no discovery link: {pointer}")
    check_layer(agents, link, names)
    config_root.mkdir(exist_ok=True)
    pointers.mkdir(exist_ok=True)
    agents.mkdir(exist_ok=True)
    # The discovery link stays fixed on a refresh. A single rename moves both readers.
    set_link(pointer, package, previous_pointer)
    set_link(link, target, previous_link)
    return {"plugin": identity, "package_root": str(package),
            "stable_package_root": str(pointer), "role_link": str(link)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plugin", required=True, help="exact plugin@marketplace selection")
    parser.add_argument("--version", required=True, help="concrete selected plugin version")
    parser.add_argument("--package-root", required=True, type=Path,
                        help="concrete root of the selected installation")
    scopes = parser.add_mutually_exclusive_group(required=True)
    scopes.add_argument("--codex-home", type=Path, help="approved existing Codex configuration root")
    scopes.add_argument("--project", type=Path, help="approved, already trusted project checkout")
    parser.add_argument("--replace-source", help="exact plugin@marketplace currently owning the link")
    args = parser.parse_args()
    try:
        require(IDENTITY.fullmatch(args.plugin), "select an exact plugin@marketplace identity")
        require(args.version.strip(), "select a concrete package version")
        package = args.package_root.resolve(strict=True)
        parent = (args.project or args.codex_home).resolve(strict=True)
        config_root = parent / ".codex" if args.project else parent
        require(not package.is_relative_to(config_root / "centimane-packages")
                and not package.is_relative_to(config_root / "agents"),
                "select a concrete package outside the managed link locations")
        # Serialize registration and refresh in this approved scope without another state file.
        fd = os.open(parent, os.O_RDONLY)
        try:
            fcntl.flock(fd, fcntl.LOCK_EX)
            names = validate_package(package, args.plugin.split("@")[0], args.version)
            result = install(config_root, package, args.plugin, args.replace_source, names)
        finally:
            os.close(fd)
        print(json.dumps({"version": args.version, **result}))
    except (OSError, ValueError, RuntimeError) as exc:
        parser.exit(1, f"Adopt could not connect the selected package: {exc}\n")


if __name__ == "__main__":
    main()
