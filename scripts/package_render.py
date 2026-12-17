"""Compose the maintained marketplace profile from a private OKF read tree."""

from dataclasses import dataclass
from graphlib import CycleError, TopologicalSorter
import json
from pathlib import Path
import posixpath
import re
import subprocess
import tomllib
import unicodedata
from urllib.parse import quote, unquote, urlsplit

MAINTAINER_DEPENDENCY_ERROR = (
    "the maintainer build environment requires PyYAML>=6.0.3, packaging, "
    "markdown-it-py==4.0.0 and mdurl==0.1.2.\n"
    "See package-harness.py --help for the virtual environment setup. "
    "No marketplace comparison was performed."
)

try:
    from markdown_it import MarkdownIt, __version__ as markdown_version
    from mdurl import __version__ as mdurl_version
    from packaging.version import InvalidVersion, Version
    import yaml
except ImportError as error:
    raise ValueError(MAINTAINER_DEPENDENCY_ERROR) from error

def supported_pyyaml_version(version):
    try:
        return Version(version) >= Version("6.0.3")
    except InvalidVersion:
        return False


if (not supported_pyyaml_version(yaml.__version__)
        or (markdown_version, mdurl_version) != ("4.0.0", "0.1.2")):
    raise ValueError(MAINTAINER_DEPENDENCY_ERROR)

HOSTS = ("codex", "claude")
NAMESPACES = {"roles": "Role", "skills": "Skill", "fragments": "Fragment"}
ROLE_IDENTITIES = frozenset({"Advisor", "Analyst", "Architect", "Builder", "Explorer",
                             "Librarian", "Orchestrator", "Planner", "Surveyor", "Verifier"})
FIELDS = ("type", "title", "description", "role", "read_only", "includes",
          "skills", "conditional_skills", "resources")
SLUG = re.compile(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*")
RESOURCE_MARKER = re.compile(r"\{\{resource:([^{}]*)\}\}")
LOCKS = {".harness.lock", ".okf-transaction.lock"}


class UniqueKeyLoader(yaml.SafeLoader):
    def construct_mapping(self, node, deep=False):
        self.flatten_mapping(node)
        result = {}
        for key_node, value_node in node.value:
            key = self.construct_object(key_node, deep=deep)
            if not isinstance(key, str):
                raise ValueError(f"expected a YAML string key at {key_node.start_mark}")
            if key in result:
                raise ValueError(f"duplicate YAML key {key!r} at {key_node.start_mark}")
            result[key] = self.construct_object(value_node, deep=deep)
        return result


# Match the native loader's Boolean vocabulary. YAML 1.1 treats names like 'on' as Boolean.
UniqueKeyLoader.yaml_implicit_resolvers = {
    key: [(tag, pattern) for tag, pattern in resolvers if tag != "tag:yaml.org,2002:bool"]
    for key, resolvers in yaml.SafeLoader.yaml_implicit_resolvers.items()
}
UniqueKeyLoader.add_implicit_resolver(
    "tag:yaml.org,2002:bool", re.compile(r"^(?:true|True|TRUE|false|False|FALSE)$"), list("tTfF"),
)


def yaml_mapping(text, label):
    try:
        value = yaml.load(text, Loader=UniqueKeyLoader)
    except (ValueError, yaml.YAMLError) as error:
        raise ValueError(f"invalid YAML in {label}: {error}") from error
    if not isinstance(value, dict):
        raise ValueError(f"expected a YAML mapping in {label}")
    return value


def document(text, label):
    text = text.replace("\r\n", "\n")
    if not text.startswith("---\n"):
        raise ValueError(f"missing YAML frontmatter in {label}")
    closing = re.search(r"(?m)^---(?:\n|$)", text[4:])
    if closing is None:
        raise ValueError(f"missing closing frontmatter delimiter in {label}")
    return yaml_mapping(text[4:4 + closing.start()], label), text[4 + closing.end():]


def safe_path(value):
    if (not isinstance(value, str) or not value.strip() or "\\" in value
            or re.match(r"^[A-Za-z]:", value)
            or any(unicodedata.category(char) in {"Cc", "Cs"} for char in value)
            or any(part in {"", ".", ".."} for part in value.split("/"))):
        raise ValueError(f"unsafe relative path {value!r}")
    return Path(value)


def path_key(name):
    return unicodedata.normalize("NFC", name.casefold())


def slug(slot, namespace):
    if isinstance(slot, str) and slot.startswith(namespace + "/"):
        name = slot[len(namespace) + 1:]
        if SLUG.fullmatch(name):
            return name
    raise ValueError(f"expected a {namespace}/<slug> slot, got {slot!r}")


def nonblank(fields, key):
    value = fields.get(key)
    if not isinstance(value, str) or not value.strip():
        raise ValueError(f"{key} requires a nonblank string")
    return value


def sequence(fields, key):
    value = fields.get(key, [])
    if not isinstance(value, list):
        raise ValueError(f"{key} requires a list")
    return value


def slots(fields, key, namespace):
    values = sequence(fields, key)
    for value in values:
        slug(value, namespace)
    if len(values) != len(set(values)):
        raise ValueError(f"duplicate {key} value")
    return values


def boolean(fields, key, default=False):
    value = fields.get(key, default)
    if not isinstance(value, bool):
        raise ValueError(f"{key} requires a Boolean")
    return value


@dataclass(frozen=True)
class Resource:
    source: str
    destination: Path | None
    executable: bool = False

    @classmethod
    def parse(cls, value):
        fields = {"source": value} if isinstance(value, str) else value
        if not isinstance(fields, dict) or fields.keys() - {"source", "destination", "shared", "executable"}:
            raise ValueError(f"invalid resource declaration {value!r}")
        source = nonblank(fields, "source")
        if not source.startswith("resources/") or set(safe_path(source).parts) & LOCKS:
            raise ValueError(f"expected a resources/<path> slot, got {source!r}")
        suffix = safe_path(source.removeprefix("resources/"))
        if "shared" in fields:
            if (not boolean(fields, "shared") or not source.endswith(".md")
                    or fields.keys() & {"destination", "executable"}):
                raise ValueError(f"invalid shared Markdown resource {value!r}")
            return cls(source, None)
        destination = (Path("references") / suffix if isinstance(value, str)
                       else safe_path(nonblank(fields, "destination")))
        reserved = LOCKS | {".okf-transaction"}
        if any(path_key(part) in reserved for part in destination.parts):
            raise ValueError(f"reserved resource destination {destination}")
        return cls(source, destination, boolean(fields, "executable"))


@dataclass(frozen=True)
class Asset:
    kind: str
    description: str
    body: str
    includes: list[str]
    skills: list[str]
    conditional: list[tuple[str, str]]
    resources: list[Resource]
    read_only: bool

    @classmethod
    def parse(cls, slot, fields, body):
        namespace = slot.split("/", 1)[0]
        name = slug(slot, namespace)
        kind = NAMESPACES[namespace]
        if fields.get("type") != kind or not body.strip():
            raise ValueError(f"expected a {kind} with a nonempty Markdown body")
        nonblank(fields, "title")
        description = ("" if kind == "Fragment" and "description" not in fields
                       else nonblank(fields, "description"))
        if kind != "Role" and fields.keys() & {"role", "read_only"}:
            raise ValueError(f"{kind} cannot declare role metadata")
        if kind != "Skill" and "resources" in fields:
            raise ValueError(f"{kind} cannot declare resources")
        if kind == "Fragment" and fields.keys() & {"includes", "skills", "conditional_skills"}:
            raise ValueError("Fragment cannot declare dependencies")
        role = nonblank(fields, "role") if kind == "Role" else None
        if role is not None and role not in ROLE_IDENTITIES:
            raise ValueError(f"unknown canonical role {role!r}")
        if role is not None and name != role.lower():
            raise ValueError(f"expected canonical role slot roles/{role.lower()}, got {slot}")
        conditional = []
        for rule in sequence(fields, "conditional_skills"):
            if not isinstance(rule, dict) or rule.keys() != {"skill", "when"}:
                raise ValueError("conditional_skills entries require exactly skill and when")
            skill = nonblank(rule, "skill")
            slug(skill, "skills")
            conditional.append((skill, nonblank(rule, "when")))
        if len(conditional) != len(set(conditional)):
            raise ValueError("duplicate conditional skill and trigger")
        return cls(kind, description, body, slots(fields, "includes", "fragments"),
                   slots(fields, "skills", "skills"), conditional,
                   [Resource.parse(entry) for entry in sequence(fields, "resources")],
                   boolean(fields, "read_only", role == "Advisor"))


@dataclass(frozen=True)
class Configuration:
    bundle: str
    hosts: dict

    @classmethod
    def read(cls, path):
        fields = yaml_mapping(path.read_text(encoding="utf-8"), path)
        if (fields.keys() != {"format", "source", "hosts"}
                or type(fields["format"]) is not int or fields["format"] != 2):
            raise ValueError("expected the maintained Format 2 marketplace profile")
        source, hosts = fields["source"], fields["hosts"]
        if not isinstance(source, dict) or source.keys() != {"bundle"}:
            raise ValueError("source requires one bundle ID")
        if not isinstance(hosts, dict) or hosts.keys() != set(HOSTS):
            raise ValueError("the marketplace profile requires both codex and claude")
        for host, settings in hosts.items():
            if (not isinstance(settings, dict) or settings.keys() != {"layout", "entry"}
                    or settings["layout"] != "repository"):
                raise ValueError(f"invalid marketplace profile for {host}")
            slug(settings["entry"], "fragments")
        return cls(nonblank(source, "bundle"), hosts)


def run_okf(read_root, environment, bundle, args, *, required=(), request=None):
    guidance = [] if args == ["bundle", "select"] else ["--guidance", "off"]
    output = subprocess.run(
        ["okf", "--catalog", "okf-catalog.yaml", "--bundle-id", bundle, *guidance, "--json",
         *args], cwd=read_root, env=environment, text=True, encoding="utf-8",
        capture_output=True, input=json.dumps(request) if request is not None else None,
    )
    step = "okf " + " ".join(args)
    if output.returncode != 0:
        detail = output.stderr.strip() or output.stdout.strip()
        raise ValueError(f"{step} exited {output.returncode}: {detail}")
    rows = [json.loads(line) for line in output.stdout.rstrip("\n").split("\n")]
    stream_version = 2 if args[0] == "read" else 1
    command = "bundle select" if args[0] == "bundle" else args[0]
    if (len(rows) < 2 or rows[0].get("kind") != "operation-start"
            or rows[0].get("stream_version") != stream_version or rows[0].get("command") != command
            or rows[-1].get("kind") != "operation-complete" or rows[-1].get("exit_code") != 0
            or rows[-1].get("outcome") != "ok"):
        raise ValueError(f"{step} returned an invalid completion record")
    complete = rows[-1].get("completeness", {})
    if any(complete.get(key) != "complete" for key in ("examination", "delivery", *required)):
        raise ValueError(f"{step} did not complete the requested scope")
    return rows[1:-1]


def one_record(rows, kind):
    records = [row for row in rows if row.get("kind") == kind]
    if len(records) != 1:
        raise ValueError(f"expected one OKF {kind} record")
    return records[0]


def acquire(payload, read_root, environment, bundle):
    selected = one_record(run_okf(read_root, environment, bundle, ["bundle", "select"]),
                          "bundle-selection")
    if (selected["id"] != bundle or selected["source"] != "directory"
            or Path(selected["root"]).resolve() != read_root / "harness-src"):
        raise ValueError(f"OKF did not select packaged harness-src/ for {bundle}")

    # Check the source text before relying on projections that can collapse duplicate YAML keys.
    authored = {}
    for namespace in NAMESPACES:
        for path in sorted((payload / "harness-src" / namespace).rglob("*.md")):
            relative = path.relative_to(payload / "harness-src")
            if path.name == "index.md":
                continue
            slot = relative.with_suffix("").as_posix()
            slug(slot, namespace)
            fields, body = document(path.read_bytes().decode("utf-8"), relative)
            if fields.keys() & {"tier", "tiers"}:
                raise ValueError(f"{relative}: role tiers belong in project model selection guidance")
            authored["/" + slot] = fields, body

    listed = run_okf(read_root, environment, bundle, ["list", "--full-scan"], required=("matching",))
    namespaces = tuple(f"/{namespace}/" for namespace in NAMESPACES)
    ids = [row["id"] for row in listed if row.get("id", "").startswith(namespaces)]
    if set(ids) != authored.keys() or len(ids) != len(authored) or not ids:
        raise ValueError("OKF asset inventory does not match the marketplace sources")
    query = {"request_version": 1, "reads": [
        {"key": concept, "id": concept, "required": True, "body": True, "project": FIELDS}
        for concept in sorted(ids)
    ]}
    records = run_okf(read_root, environment, bundle, ["read", "--from", "-"],
                      required=("content",), request=query)
    result = one_record(records, "query-result")["result"]
    if (result["outcome"].get("satisfaction") != "passed"
            or result["outcome"].get("acquisition") != "complete"):
        raise ValueError("OKF did not acquire the complete asset inventory")
    passages = {passage["id"]: passage for passage in result["passages"]}
    projections = {projection["id"]: projection for projection in result["projections"]}
    assets = {}
    for row in result["request_outcomes"]:
        concept = row["id"]
        slot = concept.removeprefix("/")
        if (concept not in authored or slot in assets or row["key"] != concept
                or row["bundle"] != bundle or row["status"] != "acquired"):
            raise ValueError(f"unexpected OKF asset read {concept!r}")
        passage = passages[row["passage_id"]]
        projection = projections[row["projection_id"]]
        expected_source = {"bundle": bundle, "id": concept}
        if passage["source"] != expected_source or projection["source"] != expected_source:
            raise ValueError(f"OKF resolved an unexpected source for {concept}")
        raw, body = authored[concept]
        fields = {}
        for cell in projection["cells"]:
            if cell["present"]:
                values = cell["occurrences"]
                if len(values) != 1:
                    raise ValueError(f"expected one value for {concept} {cell['field']}")
                fields[cell["field"]] = values[0]["value"]
        raw_fields = {key: value for key, value in raw.items() if key in FIELDS}
        try:
            same_fields = json.dumps(fields, sort_keys=True) == json.dumps(raw_fields, sort_keys=True)
        except TypeError:
            same_fields = False
        if passage["text"].replace("\r\n", "\n") != body or not same_fields:
            raise ValueError(f"OKF asset data differs from the packaged source {concept}")
        try:
            assets[slot] = Asset.parse(slot, fields, body)
        except ValueError as error:
            raise ValueError(f"{concept}: {error}") from error
    if len(assets) != len(authored):
        raise ValueError("OKF read did not deliver all marketplace asset slots")
    return assets


def validate_dependencies(assets):
    graph = TopologicalSorter()
    for slot, asset in assets.items():
        for fragment in asset.includes:
            if fragment not in assets or assets[fragment].kind != "Fragment":
                raise ValueError(f"{slot} includes missing or invalid fragment {fragment}")
        dependencies = [*asset.skills, *(skill for skill, _ in asset.conditional)]
        for skill in dependencies:
            if skill not in assets or assets[skill].kind != "Skill":
                raise ValueError(f"{slot} depends on missing or invalid skill {skill}")
        if asset.kind == "Skill":
            graph.add(slot, *dependencies)
    try:
        graph.prepare()
    except CycleError as error:
        raise ValueError(f"cyclic skill dependencies: {' -> '.join(error.args[1])}") from error


def lf(text):
    return text.replace("\r\n", "\n").replace("\r", "\n")


def instructions(asset, assets, body, skip=(), *, supplied=False):
    parts = [assets[slot].body for slot in asset.includes if slot not in skip]
    text = "\n\n".join(lf(part).strip("\n") for part in [*parts, body])
    if asset.skills:
        action = "Use these skills as supplied" if supplied else "Load these skills"
        text += f"\n\n## Required skills\n\n{action} for this assignment.\n"
        text += "".join(f"\n- `{slug(skill, 'skills')}`" for skill in asset.skills)
    if asset.conditional:
        text += "\n\n## Conditional skills\n\nLoad each skill only when its stated condition applies.\n"
        for skill, when in asset.conditional:
            condition = lf(when).replace("\n", "\n  ")
            text += f"\n- `{slug(skill, 'skills')}` when {condition}"
    return text if text.endswith("\n") else text + "\n"


def yaml_text(fields):
    return yaml.safe_dump(fields, allow_unicode=True, sort_keys=False, width=10_000)


def markdown(header, body):
    text = f"---\n{yaml_text(header)}---\n\n{body}"
    parsed, parsed_body = document(text, "generated Markdown")
    if parsed != header or parsed_body != "\n" + body:
        raise ValueError("generated Markdown did not preserve its fields and body")
    return text


def toml_string(value, multiline=False):
    # Only fixed keys and string values occur in the native role format. Keep real line breaks
    # in instructions, and escape characters TOML reserves inside multiline basic strings.
    escaped = {"\\": "\\\\", '"': '\\"', "\t": "\\t", "\b": "\\b", "\f": "\\f",
               "\n": "\n" if multiline else "\\n"}
    return "".join(escaped.get(char, f"\\u{ord(char):04x}" if ord(char) < 32 or char == "\x7f"
                               else char) for char in value)


def codex_toml(header, body):
    lines = "".join(f'{key} = "{toml_string(value)}"\n' for key, value in header.items())
    text = lines + f'developer_instructions = """\n{toml_string(body, multiline=True)}"""\n'
    if tomllib.loads(text) != {**header, "developer_instructions": body}:
        raise ValueError(f"generated Codex role {header['name']} did not preserve its fields")
    return text


class NativeFiles:
    def __init__(self):
        self.files = {}
        self.names = {}

    def add(self, path, contents, executable=False):
        path = safe_path(path.as_posix())
        for prefix in [*reversed(path.parents), path]:
            if prefix == Path("."):
                continue
            key = tuple(path_key(part) for part in prefix.parts)
            previous = self.names.get(key)
            is_file = prefix == path
            if previous and (previous != (prefix, False) or is_file):
                raise ValueError(f"portable output collision at {prefix} with {previous[0]}")
            self.names[key] = (prefix, is_file)
        data = contents.encode("utf-8") if isinstance(contents, str) else contents
        self.files[path] = (data, executable)


def strip_header(data, label):
    """Return a Markdown resource without its OKF header and the blank lines that follow it.

    Markdown that does not open with a `---` line ships unchanged. A resource that does must
    carry a header that parses as a YAML mapping with a nonblank `type`, followed by content.
    """
    text = data.decode("utf-8")
    opening = re.match(r"---\r?\n", text)
    if opening is None:
        if text.rstrip("\r\n") == "---":
            raise ValueError(f"{label}: Markdown resource opens with --- but has no OKF header")
        return data
    closing = re.compile(r"(?m)^---\r?$").search(text, opening.end())
    if closing is None:
        raise ValueError(f"{label}: Markdown resource opens with --- but its header is not closed")
    fields = yaml_mapping(text[opening.end():closing.start()], label)
    if not isinstance(fields.get("type"), str) or not fields["type"].strip():
        raise ValueError(f"{label}: Markdown resource header requires a nonblank type")
    body = text[closing.end():]
    body = body[re.match(r"(?:\r?\n)?(?:[ \t]*\r?\n)*", body).end():]
    if not body.strip():
        raise ValueError(f"{label}: Markdown resource has only a header")
    return body.encode("utf-8")


def heading_slug(title):
    """Return the GitHub-style anchor slug for a heading's text.

    Lowercase the text, keep letters, marks, numbers, connector punctuation (such as `_`) and
    hyphens, turn each space into a hyphen and drop every other character.
    """
    slug = []
    for char in title.lower():
        if char == " ":
            slug.append("-")
        elif char == "-" or unicodedata.category(char)[0] in "LMN" \
                or unicodedata.category(char) == "Pc":
            slug.append(char)
    return "".join(slug)


def heading_anchors(text):
    """Return the GitHub-style anchors of the CommonMark headings in delivered Markdown.

    A heading's text is its rendered inline text and code spans; markup, links' destinations,
    images and raw HTML contribute nothing. A repeated slug gains `-1`, `-2` and so on in
    document order.
    """
    tokens = MarkdownIt("commonmark").parse(text)
    anchors, occurrences = set(), {}
    for index, token in enumerate(tokens):
        if token.type != "heading_open":
            continue
        title = "".join(child.content for child in tokens[index + 1].children or ()
                        if child.type in ("text", "text_special", "code_inline"))
        anchor = base = heading_slug(title)
        while anchor in occurrences:
            occurrences[base] += 1
            anchor = f"{base}-{occurrences[base]}"
        occurrences[anchor] = 0
        anchors.add(anchor)
    return anchors


def delivered_resource(payload, resource, slot):
    source = payload / "harness-src" / resource.source
    if not source.is_file():
        raise ValueError(f"{slot} references missing resource {resource.source}")
    data = source.read_bytes()
    return strip_header(data, resource.source) if source.suffix == ".md" else data


def compose_skills(assets, payload, native):
    delivered = {}
    for slot, asset in assets.items():
        if asset.kind != "Skill":
            continue
        name = slug(slot, "skills")
        directory = Path("skills") / name
        shared = {}
        copied = []
        for resource in asset.resources:
            data = delivered_resource(payload, resource, slot)
            if resource.destination is None:
                if resource.source in shared:
                    raise ValueError(f"{slot} repeats shared resource {resource.source}")
                shared[resource.source] = data
            elif resource.source.endswith(".md"):
                copied.append((directory / resource.destination, data.decode("utf-8"),
                               resource.executable))
            else:
                native.add(directory / resource.destination, data, resource.executable)

        used = set()
        anchors = {}

        def substitute(text, location):
            if "{{resource:" in RESOURCE_MARKER.sub("", text):
                raise ValueError(f"{slot} has a malformed resource marker in {location}")

            def link(match):
                # The slot ends at the first `#`; the rest is a section fragment kept in the link.
                source, hashed, fragment = match[1].partition("#")
                if source not in shared:
                    raise ValueError(f"{slot} has a marker in {location} that names no shared "
                                     f"declaration of the skill: {source}")
                used.add(source)
                target = quote(posixpath.relpath(source, location.parent.as_posix()), safe="/")
                if hashed:
                    if not fragment:
                        raise ValueError(f"{slot} has a marker in {location} with an empty "
                                         f"fragment; name a heading anchor of the delivered "
                                         f"{source} or omit the `#`")
                    if source not in anchors:
                        anchors[source] = heading_anchors(shared[source].decode("utf-8"))
                    anchor = unquote(fragment)
                    if anchor not in anchors[source]:
                        raise ValueError(f"{slot} has a marker in {location} whose fragment names "
                                         f"no heading of the delivered {source}: #{fragment}")
                    target += "#" + quote(anchor, safe="")
                return f"[the shared guidance]({target})"

            return RESOURCE_MARKER.sub(link, text)

        body = substitute(asset.body, directory / "SKILL.md")
        for path, text, executable in copied:
            native.add(path, substitute(text, path), executable)
        unused = sorted(shared.keys() - used)
        if unused:
            raise ValueError(f"{slot} declares shared resources without a marker: "
                             + ", ".join(unused))
        native.add(directory / "SKILL.md", markdown({"name": name, "description": asset.description},
                                                    instructions(asset, assets, body)))
        delivered.update(shared)

    # Deliver each shared resource once per package at its slot path under the plugin root.
    for source, data in sorted(delivered.items()):
        if "{{resource:" in data.decode("utf-8"):
            raise ValueError(f"shared resource {source} contains a resource marker")
        native.add(Path(source), data)


def compose_roles(assets, native, plugin):
    roles = {slot: asset for slot, asset in assets.items() if asset.kind == "Role"}
    if not roles:
        raise ValueError("no roles resolve from the marketplace assets")
    for slot, asset in roles.items():
        name = slug(slot, "roles")
        codex = {"name": name, "description": asset.description}
        advisor = name == "advisor"
        codex_body = instructions(asset, assets, asset.body, supplied=advisor)
        native.add(Path(f"project-roles/{name}.toml"), codex_toml(codex, codex_body))
        claude = dict(codex)
        if asset.read_only:
            claude["tools"] = "Read" if advisor else "Read, Glob, Grep, Bash"
        if len(asset.skills) > 32:
            raise ValueError(f"Claude role {name} exceeds the 32-skill preload limit")
        if asset.skills:
            claude["skills"] = [f"{plugin}:{slug(skill, 'skills')}" for skill in asset.skills]
        skip = {fragment for skill in asset.skills for fragment in assets[skill].includes}
        native.add(Path(f"agents/{name}.md"), markdown(claude,
                   instructions(asset, assets, asset.body, skip, supplied=advisor)))


def markdown_links(parser, text):
    context = {}
    for token in parser.parse(text, context):
        for child in token.children or ():
            if child.type == "link_open":
                yield child.attrs["href"]
            elif child.type == "image":
                yield child.attrs["src"]
    for reference in context.get("references", {}).values():
        yield reference["href"]


def reference_body(data, path):
    text = data.decode("utf-8")
    if text.startswith(("---\n", "---\r\n")):
        try:
            _, text = document(text, path)
        except ValueError:
            # Ordinary Markdown may open with a thematic break, without OKF frontmatter.
            pass
    return text


def verify_links(payload, native):
    parser = MarkdownIt("commonmark")
    # Use the candidate names even on filesystems that accept differently cased lookups.
    paths = {".": True}
    for entry in payload.rglob("*"):
        relative = unicodedata.normalize("NFC", entry.relative_to(payload).as_posix())
        paths[relative] = entry.is_dir()
    shared = set()
    for path in native.files:
        paths[unicodedata.normalize("NFC", path.as_posix())] = False
        for parent in path.parents:
            paths[unicodedata.normalize("NFC", parent.as_posix())] = True
        if path.parts[0] == "resources":
            shared.add(unicodedata.normalize("NFC", path.as_posix()))

    # Check native instructions, copied Markdown and shared resources in their rendered
    # locations. Rendered files reach delivered copies, never the shipped asset bundle.
    for path in native.files:
        if path.suffix != ".md" and path.parent != Path("project-roles"):
            continue
        data = native.files[path][0]
        if path.parent == Path("project-roles"):
            text = tomllib.loads(data.decode("utf-8"))["developer_instructions"]
        else:
            text = reference_body(data, path)
        for destination in dict.fromkeys(markdown_links(parser, text)):
            link = urlsplit(destination)
            if link.scheme or link.netloc or not link.path:
                continue
            relative = unquote(link.path)
            target = posixpath.normpath(posixpath.join(path.parent.as_posix(), relative))
            if target == ".." or target.startswith(("../", "/")):
                raise ValueError(f"relative link escapes the plugin in {path}: {destination}")
            target = unicodedata.normalize("NFC", target)
            if target == "harness-src" or target.startswith("harness-src/"):
                raise ValueError(f"rendered link into harness-src/ in {path}: {destination}; "
                                 "link to the delivered copy instead")
            if path.parts[0] == "resources" and target not in shared:
                raise ValueError(f"shared resource {path} links to a file that is not a delivered "
                                 f"shared resource: {destination}")
            if target not in paths:
                raise ValueError(f"unresolved relative link in {path}: {destination}")
            if relative.endswith(("/", "/.", "/..")) and not paths[target]:
                raise ValueError(f"relative link requires a directory in {path}: {destination}")


def compose(payload, read_root, environment, plugin):
    config = Configuration.read(payload / "harness.yaml")
    assets = acquire(payload, read_root, environment, config.bundle)
    validate_dependencies(assets)
    for host in HOSTS:
        entry = config.hosts[host]["entry"]
        if entry not in assets or assets[entry].kind != "Fragment":
            raise ValueError(f"{host} entry {entry} must resolve to a Fragment")
    native = NativeFiles()
    compose_skills(assets, payload, native)
    compose_roles(assets, native, plugin)
    verify_links(payload, native)
    return native.files
