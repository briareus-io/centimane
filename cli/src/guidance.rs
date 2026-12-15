use crate::plan_exchange::valid_bundle_id;
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::plan_read::Stream;

mod list;
mod owner;
mod rules;
mod source;
use rules::{Vocabulary, nonblank};
use source::{contained_file, parse_frontmatter, valid_slug};

const GUIDANCE_HELP: &str = "Usage: centimane guidance <command>

Commands:
  check  Validate target project guidance and report candidates for known decisions
         centimane guidance check --target <absolute-root> [--consumer <skill> --decision <key>...]
                                  [--expect-root <id=absolute-directory>...] [--json]
  list   Browse shared and project consultations and enrolled candidates without a key
         centimane guidance list --target <absolute-root> [--consumer <skill>]... [--decision <key>]...
                                 [--omit-shared] [--expect-root <id=absolute-directory>...]
                                 [--json]

Run centimane guidance <command> --help for details.
";

const CHECK_HELP: &str =
    "Usage: centimane guidance check --target <absolute-root> [--consumer <skill> --decision <key>...]
                           [--expect-root <id=absolute-directory>...] [--json]

Check the target catalog's guidance.* registrations and return candidate metadata.
Omit --consumer and --decision to check authoring. No rule bodies are emitted.

Exit 0 is unenrolled or ready. Exit 1 is unresolved: candidates are cleared and each finding
names the affected source, including an unavailable bundle in its bundle field. Exit 2 is an
invalid invocation, such as a decision the consulting skill does not support.

  centimane guidance check --target /path/to/project --consumer orchestrate \\
    --decision model-selection

To browse consultations and candidates without a decision key, use centimane guidance list.
";

const FIELDS: &[&str] = &[
    "type",
    "title",
    "decisions",
    "skills",
    "consumers",
    "skill",
    "owner",
    "applies_when",
    "paths",
    "effect",
    "alternative_for",
    "rule_refs",
    "supporting_skill",
];

const SKILL_CONSULTATIONS: &str = "SkillConsultations";
const LEGACY_SKILL_CONSULTATIONS: &str = "GuidanceConsumer";

/// An invalid invocation: standard error explains it, exit 2, and no report is written.
#[derive(Debug)]
struct InvalidInvocation(String);

impl std::fmt::Display for InvalidInvocation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for InvalidInvocation {}

/// The options `check` and `list` share. Each command supplies its own `--consumer` handling.
#[derive(Default)]
struct SharedOptions {
    target: PathBuf,
    decisions: BTreeSet<String>,
    expected: BTreeMap<String, PathBuf>,
    json: bool,
    /// `list` only: leave out the shared consultation rows.
    omit_shared: bool,
}

impl SharedOptions {
    fn parse(
        command: &str,
        args: &[OsString],
        mut consumer: impl FnMut(&str) -> Result<()>,
    ) -> Result<Self> {
        let mut options = Self::default();
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            let arg = arg.to_str().context("option must be UTF-8")?;
            if arg == "--json" {
                ensure!(!options.json, "duplicate --json");
                options.json = true;
                continue;
            }
            if arg == "--omit-shared" && command == "list" {
                options.omit_shared = true;
                continue;
            }
            ensure!(
                matches!(
                    arg,
                    "--target" | "--consumer" | "--decision" | "--expect-root"
                ),
                "unknown guidance {command} option {arg:?}"
            );
            let value = args
                .next()
                .with_context(|| format!("missing value for {arg}"))?;
            if arg == "--target" {
                ensure!(options.target.as_os_str().is_empty(), "duplicate --target");
                options.target = PathBuf::from(value);
                continue;
            }
            let value = value
                .to_str()
                .with_context(|| format!("{arg} requires UTF-8"))?;
            match arg {
                "--consumer" => consumer(value)?,
                "--decision" => ensure!(
                    valid_slug(value) && options.decisions.insert(value.to_owned()),
                    "invalid or duplicate decision {value:?}"
                ),
                "--expect-root" => {
                    let (id, root) = value
                        .split_once('=')
                        .context("--expect-root requires ID=ABSOLUTE_PATH")?;
                    let root = PathBuf::from(root);
                    ensure!(
                        !id.is_empty() && root.is_absolute(),
                        "--expect-root requires ID=ABSOLUTE_PATH"
                    );
                    ensure!(
                        options.expected.insert(id.to_owned(), root).is_none(),
                        "duplicate --expect-root for {id:?}"
                    );
                }
                _ => unreachable!("option was matched above"),
            }
        }
        ensure!(
            options.target.is_absolute(),
            "--target requires an absolute path"
        );
        Ok(options)
    }
}

/// Read the target catalog. `None` means it is absent: not found and not a dangling symlink.
fn read_catalog(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    use std::io::ErrorKind::NotFound;
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error)
            if error.kind() == NotFound
                && fs::symlink_metadata(path).is_err_and(|e| e.kind() == NotFound) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// Every `--expect-root` must name a registered directory bundle.
fn check_expected_roots(
    expected: &BTreeMap<String, PathBuf>,
    catalog: &Catalog,
) -> std::result::Result<(), InvalidInvocation> {
    for id in expected.keys() {
        if catalog
            .bundles
            .get(id)
            .is_none_or(|entry| entry.location.kind != "directory")
        {
            return Err(InvalidInvocation(format!(
                "--expect-root requires a registered directory bundle, got {id:?}"
            )));
        }
    }
    Ok(())
}

/// The catalog's enrolled `guidance.*` bundle IDs.
fn guidance_ids(catalog: &Catalog) -> Vec<&str> {
    catalog
        .bundles
        .keys()
        .map(String::as_str)
        .filter(|id| {
            id.strip_prefix("guidance.")
                .is_some_and(|suffix| !suffix.is_empty())
        })
        .collect()
}

struct Request {
    target: PathBuf,
    consumer: Option<String>,
    decisions: BTreeSet<String>,
    expected: BTreeMap<String, PathBuf>,
    json: bool,
}

impl Request {
    fn parse(args: &[OsString]) -> Result<Self> {
        let mut consumer: Option<String> = None;
        let shared = SharedOptions::parse("check", args, |value| {
            ensure!(consumer.is_none(), "duplicate --consumer");
            ensure!(!value.trim().is_empty(), "--consumer must not be blank");
            consumer = Some(value.to_owned());
            Ok(())
        })?;
        ensure!(
            consumer.is_some() != shared.decisions.is_empty(),
            "--consumer and --decision must be supplied together"
        );
        Ok(Self {
            target: shared.target,
            consumer,
            decisions: shared.decisions,
            expected: shared.expected,
            json: shared.json,
        })
    }
}

pub fn run(args: &[OsString], output: &mut dyn Write) -> Result<u8> {
    if args == ["--help"] {
        write!(output, "{GUIDANCE_HELP}")?;
        return Ok(0);
    }
    if args == ["check", "--help"] {
        write!(output, "{CHECK_HELP}")?;
        return Ok(0);
    }
    if args == ["list", "--help"] {
        write!(output, "{}", list::HELP)?;
        return Ok(0);
    }
    let request = match args.split_first() {
        Some((command, args)) if command == "check" => Request::parse(args),
        Some((command, args)) if command == "list" => return list::run(args, output),
        _ => Err(anyhow::anyhow!(
            "expected centimane guidance check or list\n\n{GUIDANCE_HELP}"
        )),
    };
    let request = match request {
        Ok(request) => request,
        Err(error) => {
            eprintln!("centimane: {error:#}");
            return Ok(2);
        }
    };
    let mut report = Report::new(request.target.clone());
    let mut finding = Finding::default();
    let exit = match check(&request, &mut report, &mut finding) {
        Ok(()) => 0,
        Err(error) if error.is::<InvalidInvocation>() => {
            eprintln!("centimane: {error:#}");
            return Ok(2);
        }
        Err(error) => {
            report.status = CheckStatus::Unresolved;
            report.candidates.clear();
            if let Some(unavailable) = error.downcast_ref::<UnavailableBundles>() {
                // Name each unavailable bundle in its own finding.
                for (id, message) in &unavailable.bundles {
                    report.findings.push(Finding {
                        code: finding.code,
                        message: message.clone(),
                        bundle: Some(id.clone()),
                        id: finding.id.clone(),
                    });
                }
            } else {
                finding.message = format!("{error:#}");
                report.findings.push(finding);
            }
            1
        }
    };
    if request.json {
        serde_json::to_writer(&mut *output, &report)?;
        writeln!(output)?;
    } else {
        report.write_human(output)?;
    }
    Ok(exit)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Bundle {
    id: String,
    root: PathBuf,
    version: String,
}

#[derive(Serialize)]
struct Candidate {
    bundle: String,
    id: String,
    decisions: Vec<String>,
    applies_when: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    paths: Option<Value>,
}

#[derive(Default, Serialize)]
struct Finding {
    code: &'static str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    bundle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
}

#[derive(Serialize)]
struct Instruction {
    bundle: String,
    id: String,
    text: String,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
enum CheckStatus {
    Unenrolled,
    Ready,
    Unresolved,
}

impl CheckStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Unenrolled => "unenrolled",
            Self::Ready => "ready",
            Self::Unresolved => "unresolved",
        }
    }
}

#[derive(Serialize)]
struct Report {
    status: CheckStatus,
    target: PathBuf,
    bundles: Vec<Bundle>,
    candidates: Vec<Candidate>,
    instructions: Vec<Instruction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inspected_rules: Option<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    findings: Vec<Finding>,
}

impl Report {
    fn new(target: PathBuf) -> Self {
        Self {
            status: CheckStatus::Unenrolled,
            target,
            bundles: Vec::new(),
            candidates: Vec::new(),
            instructions: Vec::new(),
            inspected_rules: None,
            findings: Vec::new(),
        }
    }

    fn write_human(&self, output: &mut dyn Write) -> Result<()> {
        writeln!(
            output,
            "Project guidance {} for {}",
            self.status.as_str(),
            self.target.display()
        )?;
        for bundle in &self.bundles {
            writeln!(
                output,
                "{} · {} · {}",
                bundle.id,
                bundle.root.display(),
                bundle.version
            )?;
        }
        if let Some(count) = self.inspected_rules {
            writeln!(output, "{count} rules inspected")?;
        }
        for candidate in &self.candidates {
            writeln!(
                output,
                "okf://{}{} · {}",
                candidate.bundle,
                candidate.id,
                candidate.decisions.join(", ")
            )?;
            writeln!(output, "  {}", candidate.applies_when)?;
            if let Some(paths) = &candidate.paths {
                writeln!(output, "  Paths {paths}")?;
            }
        }
        for instruction in &self.instructions {
            writeln!(
                output,
                "\n{} {}\n{}",
                instruction.bundle, instruction.id, instruction.text
            )?;
        }
        // As in the listing: code, then the bundle and ID where known, then the message.
        for finding in &self.findings {
            let mut line = finding.code.to_owned();
            for part in [&finding.bundle, &finding.id]
                .into_iter()
                .flatten()
                .map(String::as_str)
                .chain([finding.message.as_str()])
            {
                line.push_str(" · ");
                line.push_str(part);
            }
            writeln!(output, "{line}")?;
        }
        Ok(())
    }
}

#[derive(serde::Deserialize)]
struct Catalog {
    catalog_version: u32,
    #[serde(default)]
    default_bundle: Option<String>,
    bundles: BTreeMap<String, Registration>,
}

#[derive(serde::Deserialize)]
struct Registration {
    location: Location,
}

#[derive(serde::Deserialize)]
struct Location {
    #[serde(rename = "type")]
    kind: String,
    path: Option<PathBuf>,
    url: Option<String>,
    #[serde(rename = "ref")]
    reference: Option<String>,
}

impl Catalog {
    fn parse(bytes: &[u8]) -> Result<Self> {
        // Parse into a YAML mapping first. Deserializing directly into a map can overwrite a
        // duplicate ID.
        let yaml: yaml_serde::Mapping =
            yaml_serde::from_slice(bytes).context("parse target okf-catalog.yaml")?;
        let catalog: Self = yaml_serde::from_value(yaml_serde::Value::Mapping(yaml))?;
        ensure!(
            catalog.catalog_version == 2,
            "expected OKF catalog version 2"
        );
        if let Some(default) = &catalog.default_bundle {
            ensure!(
                catalog.bundles.contains_key(default),
                "catalog default {default:?} is not registered"
            );
        }
        for (id, entry) in &catalog.bundles {
            ensure!(valid_bundle_id(id), "invalid bundle ID {id:?}");
            let path = entry
                .location
                .path
                .as_ref()
                .with_context(|| format!("registration {id:?} requires a path"))?;
            match entry.location.kind.as_str() {
                "directory" => ensure!(
                    !path.as_os_str().is_empty(),
                    "directory registration {id:?} requires a path"
                ),
                "git" => entry
                    .location
                    .validate_git(path)
                    .with_context(|| format!("Git registration {id:?}"))?,
                kind => bail!("unsupported bundle location {kind:?} for {id:?}"),
            }
        }
        Ok(catalog)
    }
}

impl Location {
    fn validate_git(&self, path: &Path) -> Result<()> {
        let text = path.to_str().context("Git location path must be UTF-8")?;
        ensure!(
            !text.is_empty()
                && !text.contains(['\\', '\0', '\r', '\n'])
                && path.components().all(|component| match component {
                    std::path::Component::CurDir => true,
                    std::path::Component::Normal(name) => !name.eq_ignore_ascii_case(".git"),
                    _ => false,
                }),
            "Git location requires a safe repository-relative path"
        );
        let url = self.url.as_deref().context("Git location requires a URL")?;
        ensure!(
            valid_git_url(url),
            "Git location requires an https:// or ssh:// URL without HTTPS credentials"
        );
        let reference = self
            .reference
            .as_deref()
            .context("Git location requires a ref")?;
        ensure!(
            full_commit(reference)
                || (reference.starts_with("refs/heads/") || reference.starts_with("refs/tags/"))
                    && !reference
                        .contains(['\0', '\r', '\n', ':', ' ', '~', '^', '?', '*', '[', '\\'])
                    && !reference.contains("..")
                    && !reference.contains("@{")
                    && !reference.ends_with('/'),
            "Git location requires a full commit or qualified branch/tag ref"
        );
        Ok(())
    }
}

fn valid_git_url(url: &str) -> bool {
    if url.contains(['\0', '\r', '\n']) {
        return false;
    }
    url.strip_prefix("https://")
        .is_some_and(|tail| !tail.is_empty() && !tail.split('/').next().unwrap_or("").contains('@'))
        || url.strip_prefix("ssh://").is_some_and(|tail| {
            let authority = tail.split('/').next().unwrap_or("");
            !tail.is_empty() && !authority.split('@').next().unwrap_or("").contains(':')
        })
}

fn full_commit(commit: &str) -> bool {
    matches!(commit.len(), 40 | 64) && commit.bytes().all(|b| b.is_ascii_hexdigit())
}

struct Native<'a> {
    target: &'a Path,
    path: &'a Path,
}

impl Native<'_> {
    fn run(&self, enrolled: &[&str], operation: &str, args: &[&str]) -> Result<Stream> {
        self.run_with_input(enrolled, operation, args, None)
    }

    fn run_with_input(
        &self,
        enrolled: &[&str],
        operation: &str,
        args: &[&str],
        input: Option<&[u8]>,
    ) -> Result<Stream> {
        let phase = format!("OKF {operation} for {}", enrolled.join(", "));
        let mut command = Command::new("okf");
        command
            .current_dir(self.target)
            .arg("--catalog")
            .arg(self.path)
            .arg("--json");
        command.arg(format!("--bundle-id={}", enrolled[0]));
        for secondary in &enrolled[1..] {
            command.arg(format!("--scope-bundle={secondary}"));
        }
        if operation != "bundle context" {
            command.args(["--guidance", "off"]);
        }
        if let Some(bytes) = input {
            // A file-backed stdin keeps a large request out of process arguments.
            let mut file = tempfile::tempfile().context("prepare native OKF input")?;
            file.write_all(bytes).context("write native OKF input")?;
            file.rewind().context("rewind native OKF input")?;
            command.stdin(Stdio::from(file));
        }
        let output = command
            .args(args)
            .output()
            .with_context(|| format!("invoke {phase}"))?;
        Stream::decode(output, operation, phase)
    }

    fn context(&self, ids: &[&str]) -> Result<Stream> {
        self.run(
            ids,
            "bundle context",
            &[
                "bundle",
                "context",
                "--operation",
                "search",
                "--operation",
                "lint",
                "--operation",
                "show",
                "--settings-detail",
                "compact",
            ],
        )
    }
}

/// Enrolled bundles that native OKF could not examine, each with a message naming it.
#[derive(Debug, Clone)]
struct UnavailableBundles {
    bundles: Vec<(String, String)>,
}

fn unavailable_message(id: &str, operation: &str, diagnostic: &str) -> String {
    let mut message = format!("enrolled guidance bundle {id} is unavailable to native {operation}");
    if !diagnostic.is_empty() {
        message.push_str(&format!(": {diagnostic}"));
    }
    message
}

impl UnavailableBundles {
    /// Return the bundles a native scope record reports as unavailable, if any.
    fn from_scope(stream: &Stream, kind: &str, operation: &str) -> Option<Self> {
        let scope = stream.one(kind).ok()?;
        let bundles: Vec<_> = scope["unavailable"]
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .map(|id| {
                let message = unavailable_message(id, operation, &stream.diagnostic);
                (id.to_owned(), message)
            })
            .collect();
        (!bundles.is_empty()).then_some(Self { bundles })
    }

    /// When a batched context failed without a scope record, such as when native OKF rejects
    /// a missing primary bundle, examine each bundle alone to name those it cannot examine.
    fn locate(native: &Native<'_>, ids: &[&str]) -> Option<Self> {
        let mut bundles = Vec::new();
        for id in ids {
            let single = native.context(&[id]);
            let failure = match &single {
                Err(error) => Some(format!(
                    "enrolled guidance bundle {id} could not be examined: {error:#}"
                )),
                Ok(stream) => match Self::from_scope(stream, "context-scope", "bundle context") {
                    Some(found) => found.bundles.into_iter().next().map(|(_, message)| message),
                    None => stream.require_complete().err().map(|error| {
                        format!("enrolled guidance bundle {id} could not be examined: {error:#}")
                    }),
                },
            };
            if let Some(message) = failure {
                bundles.push(((*id).to_owned(), message));
            }
        }
        (!bundles.is_empty()).then_some(Self { bundles })
    }
}

impl std::fmt::Display for UnavailableBundles {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let messages: Vec<_> = self
            .bundles
            .iter()
            .map(|(_, message)| message.as_str())
            .collect();
        formatter.write_str(&messages.join("; "))
    }
}

impl std::error::Error for UnavailableBundles {}

fn scope_kind(context: bool) -> (&'static str, &'static str, &'static str) {
    if context {
        ("context-scope", "bundle", "bundle context")
    } else {
        ("scope", "id", "scope")
    }
}

fn read_scope(stream: &Stream, ids: &[&str], context: bool) -> Result<BTreeMap<String, Bundle>> {
    let (kind, id_field, operation) = scope_kind(context);
    stream.require_no_pending_recovery()?;
    if let Some(unavailable) = UnavailableBundles::from_scope(stream, kind, operation) {
        return Err(unavailable.into());
    }
    stream.require_complete()?;
    let scope = stream.one(kind)?;
    let requested = scope["requested"]
        .as_array()
        .context("missing native requested scope")?;
    let expected: BTreeSet<_> = ids.iter().copied().collect();
    ensure!(
        requested.len() == expected.len()
            && requested
                .iter()
                .map(Value::as_str)
                .collect::<Option<BTreeSet<_>>>()
                == Some(expected.clone())
            && scope["unavailable"].as_array().is_some_and(Vec::is_empty)
            && (!context || scope["complete"] == true),
        "native guidance scope is incomplete or unexpected: {scope}"
    );
    let examined = scope["examined"]
        .as_array()
        .context("missing native examined scope")?;
    let mut bundles = BTreeMap::new();
    for row in examined {
        let id = nonblank(&row[id_field], id_field)?;
        let root = PathBuf::from(nonblank(&row["root"], "root")?);
        let version = nonblank(&row["version"], "version")?.to_owned();
        ensure!(
            root.is_absolute() && expected.contains(id),
            "unexpected effective bundle {id:?}"
        );
        ensure!(
            bundles
                .insert(
                    id.to_owned(),
                    Bundle {
                        id: id.to_owned(),
                        root,
                        version
                    }
                )
                .is_none(),
            "native scope repeated bundle {id:?}"
        );
    }
    ensure!(
        bundles.len() == ids.len(),
        "native scope omitted an enrolled bundle"
    );
    Ok(bundles)
}

fn confirm_root(
    expected_roots: &BTreeMap<String, PathBuf>,
    catalog: &Catalog,
    target: &Path,
    bundle: &Bundle,
    native_context: &Value,
) -> Result<()> {
    let entry = &catalog.bundles[&bundle.id].location;
    let context = &native_context["snapshot"];
    ensure!(
        native_context["root"].as_str().map(Path::new) == Some(bundle.root.as_path()),
        "native context and examined root disagree for {}",
        bundle.id
    );
    let canonical = bundle.root.canonicalize()?;
    ensure!(
        canonical == bundle.root && canonical.is_dir(),
        "effective root for {} is not a canonical directory",
        bundle.id
    );
    if entry.kind == "directory" {
        let declared = target.join(entry.path.as_ref().context("missing directory path")?);
        let expected = expected_roots
            .get(&bundle.id)
            .unwrap_or(&declared)
            .canonicalize()
            .with_context(|| format!("resolve expected root for {}", bundle.id))?;
        ensure!(
            bundle.root == expected && bundle.version == "working-tree",
            "{} resolved to {} ({}), expected {} (working-tree)",
            bundle.id,
            bundle.root.display(),
            bundle.version,
            expected.display()
        );
    } else {
        let commit = context["commit"].as_str().unwrap_or("");
        ensure!(
            full_commit(commit)
                && bundle.version == format!("git:{commit}")
                && context["access"] == "read-only"
                && context["state"] == "matched",
            "{} did not resolve to the accepted read-only native Git snapshot",
            bundle.id
        );
    }
    Ok(())
}

fn context_rows<'a>(
    expected_roots: &BTreeMap<String, PathBuf>,
    catalog: &Catalog,
    target: &Path,
    stream: &'a Stream,
    bundles: &BTreeMap<String, Bundle>,
) -> Result<BTreeMap<String, &'a Value>> {
    let mut rows = BTreeMap::new();
    for row in stream.records("bundle-context") {
        let id = nonblank(&row["bundle"], "bundle")?;
        let bundle = bundles
            .get(id)
            .with_context(|| format!("context returned unexpected bundle {id:?}"))?;
        confirm_root(expected_roots, catalog, target, bundle, row)?;
        ensure!(
            rows.insert(id.to_owned(), row).is_none(),
            "context repeated bundle {id:?}"
        );
    }
    ensure!(
        rows.len() == bundles.len(),
        "native context omitted a selected bundle"
    );
    Ok(rows)
}

fn instruction_rows(
    stream: &Stream,
    bundles: &BTreeMap<String, Bundle>,
) -> Result<Vec<Instruction>> {
    let mut delivered: Vec<Instruction> = Vec::new();
    for row in stream
        .records("guidance")
        .filter(|row| row["instruction_role"] == "task-guidance")
    {
        let id = nonblank(&row["id"], "guidance id")?;
        let bundle = nonblank(&row["bundle"], "guidance bundle")?;
        ensure!(
            bundles.contains_key(bundle),
            "instructions for unexamined bundle {bundle:?}"
        );
        let text = match row["content"].as_str() {
            Some("full") => nonblank(&row["instructions"], "guidance instructions")?.to_owned(),
            Some("shared") => {
                let source = nonblank(
                    &row["instructions_ref"]["id"],
                    "shared instructions reference",
                )?;
                ensure!(
                    delivered
                        .iter()
                        .any(|r| r.bundle == bundle && r.id == source),
                    "native context omitted shared guidance source {bundle}:{source}"
                );
                // OKF delivers shared instructions once. Retain each distinct set of instructions.
                continue;
            }
            _ => bail!("native context did not deliver full instructions for {bundle}:{id}"),
        };
        delivered.push(Instruction {
            bundle: bundle.to_owned(),
            id: id.to_owned(),
            text,
        });
    }
    Ok(delivered)
}

fn check(request: &Request, report: &mut Report, finding: &mut Finding) -> Result<()> {
    finding.code = "target";
    let target = request
        .target
        .canonicalize()
        .context("resolve guidance target")?;
    ensure!(target.is_dir(), "guidance target must be a directory");
    report.target = target.clone();
    finding.code = "catalog";
    let catalog_path = target.join("okf-catalog.yaml");
    let bytes = match read_catalog(&catalog_path).context("read target okf-catalog.yaml")? {
        Some(bytes) => bytes,
        None => return validate_request(request, &Vocabulary::shared()?),
    };
    let catalog = Catalog::parse(&bytes)?;
    check_expected_roots(&request.expected, &catalog)?;
    let ids = guidance_ids(&catalog);
    if ids.is_empty() {
        return validate_request(request, &Vocabulary::shared()?);
    }

    let native = Native {
        target: &target,
        path: &catalog_path,
    };
    finding.code = "native-context";
    let context = native.context(&ids)?;
    let bundles = match read_scope(&context, &ids, true) {
        Err(error)
            if !error.is::<UnavailableBundles>()
                && context.records("context-scope").next().is_none() =>
        {
            match UnavailableBundles::locate(&native, &ids) {
                Some(unavailable) => Err(unavailable.into()),
                None => Err(error),
            }
        }
        scope => scope,
    }?;
    let contexts = context_rows(&request.expected, &catalog, &target, &context, &bundles)?;
    report.bundles = bundles.values().cloned().collect();
    report.instructions = instruction_rows(&context, &bundles)?;
    let inputs = WorkingInputs::capture(&report.bundles)?;
    check_context_files(&contexts)?;

    finding.code = "native-lint";
    let lint = native
        .run(&ids, "lint", &["lint", "--fail-on", "never"])
        .and_then(|lint| compare_scope(&lint, &ids, &bundles, &contexts).map(|()| lint));
    let lint = attribute(lint, &bundles, finding)?;
    for row in lint.records("finding") {
        if relevant_lint(row) {
            finding.bundle = row["bundle"].as_str().map(str::to_owned);
            finding.id = row["concept"].as_str().map(str::to_owned);
            bail!("{}", nonblank(&row["message"], "lint message")?);
        }
    }

    finding.code = "metadata";
    let censused = attribute(
        census(&native, &ids, &bundles, &contexts),
        &bundles,
        finding,
    )?;
    let mut documents = Vec::with_capacity(censused.len());
    for row in censused {
        // A header that fails the strict comparison belongs to its projected concept.
        finding.bundle = Some(row.bundle.clone());
        finding.id = Some(row.id.clone());
        documents.push(Document::checked(row)?);
    }
    finding.bundle = None;
    finding.id = None;
    let registered = catalog.bundles.keys().map(String::as_str).collect();
    let mut vocab = Vocabulary::shared()?;
    let mut types = BTreeMap::new();
    for (id, context) in &contexts {
        finding.bundle = Some(id.clone());
        types.insert(id.as_str(), declared_types(context)?);
    }
    for doc in &documents {
        finding.bundle = Some(doc.bundle.clone());
        finding.id = Some(doc.id.clone());
        let fields = &doc.fields;
        let kind = nonblank(&fields["type"], "type")?;
        ensure!(
            types[doc.bundle.as_str()].contains(kind),
            "undeclared guidance concept type {kind:?}"
        );
        match kind {
            SKILL_CONSULTATIONS | LEGACY_SKILL_CONSULTATIONS => {
                vocab.declare(fields, &doc.bundle, &doc.id)?
            }
            "GuidanceRule" => {}
            _ => ensure!(
                fields.get("decisions").is_none(),
                "{kind} cannot declare reserved decisions"
            ),
        }
    }
    for doc in &documents {
        if doc.fields["type"] != "GuidanceRule" {
            continue;
        }
        finding.bundle = Some(doc.bundle.clone());
        finding.id = Some(doc.id.clone());
        rules::rule(&doc.fields, &vocab, &registered)?;
    }
    finding.bundle = None;
    finding.id = None;
    validate_request(request, &vocab)?;
    report.inspected_rules = Some(
        documents
            .iter()
            .filter(|doc| doc.fields["type"] == "GuidanceRule")
            .count(),
    );

    // A consumer lookup resolves the governing references of each shortlisted rule only; a broken
    // reference in a rule for another decision does not affect it. Authoring checks every rule.
    finding.code = "governing-reference";
    let mut owner_scopes = bundles.clone();
    let selected: Vec<(&Document, Option<Candidate>)> = match &request.consumer {
        Some(consumer) => documents
            .iter()
            .filter_map(|doc| {
                candidate(doc, request, consumer, &vocab).map(|found| (doc, Some(found)))
            })
            .collect(),
        None => documents
            .iter()
            .filter(|doc| doc.fields["type"] == "GuidanceRule")
            .map(|doc| (doc, None))
            .collect(),
    };
    let owners = owner::OwnerReads::new(
        &request.expected,
        &catalog,
        &native,
        selected.iter().map(|(doc, _)| &doc.fields),
    );
    for (doc, shortlisted) in selected {
        finding.bundle = Some(doc.bundle.clone());
        finding.id = Some(doc.id.clone());
        verify_owner_refs(
            &request.expected,
            &catalog,
            &native,
            &mut owner_scopes,
            &owners,
            &doc.fields,
        )?;
        report.candidates.extend(shortlisted);
    }
    if request.consumer.is_none() && owner_scopes.len() > bundles.len() {
        finding.bundle = None;
        finding.id = None;
        let scope: Vec<_> = owner_scopes.keys().map(String::as_str).collect();
        let lint = native.run(&scope, "lint", &["lint", "--fail-on", "never"])?;
        ensure!(
            read_scope(&lint, &scope, false)? == owner_scopes,
            "governing source scope changed during validation"
        );
        for row in lint.records("finding") {
            if relevant_lint(row)
                && row["bundle"]
                    .as_str()
                    .is_some_and(|id| bundles.contains_key(id))
            {
                finding.bundle = row["bundle"].as_str().map(str::to_owned);
                finding.id = row["concept"].as_str().map(str::to_owned);
                bail!("{}", nonblank(&row["message"], "lint message")?);
            }
        }
    }
    finding.bundle = None;
    finding.id = None;
    finding.code = "input-changed";
    ensure!(
        fs::read(&catalog_path)? == bytes && inputs == WorkingInputs::capture(&report.bundles)?,
        "target catalog or enrolled source changed during guidance check"
    );
    check_context_files(&contexts)?;
    report.status = CheckStatus::Ready;
    Ok(())
}

// Compare the observable working-copy inputs around the native sequence. This does not
// treat a Git HEAD or context digest as evidence that uncommitted rules have stayed put.
#[derive(PartialEq, Eq)]
struct WorkingInputs(BTreeMap<PathBuf, FileStamp>);

#[derive(PartialEq, Eq)]
struct FileStamp {
    size: u64,
    modified: std::time::SystemTime,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
}

impl WorkingInputs {
    fn capture(bundles: &[Bundle]) -> Result<Self> {
        let mut pending: Vec<_> = bundles
            .iter()
            .filter(|bundle| bundle.version == "working-tree")
            .map(|bundle| bundle.root.clone())
            .collect();
        let mut files = BTreeMap::new();
        while let Some(path) = pending.pop() {
            for entry in
                fs::read_dir(&path).with_context(|| format!("inspect {}", path.display()))?
            {
                let entry = entry?;
                let name = entry.file_name();
                let kind = entry.file_type()?;
                if matches!(
                    name.to_str(),
                    Some(".git" | ".okf-transaction" | ".okf-transaction.lock")
                ) {
                    continue;
                }
                if kind.is_dir() {
                    pending.push(entry.path());
                } else if kind.is_file() || kind.is_symlink() {
                    let data = entry.metadata()?;
                    #[cfg(unix)]
                    use std::os::unix::fs::MetadataExt;
                    files.insert(
                        entry.path(),
                        FileStamp {
                            size: data.len(),
                            modified: data.modified()?,
                            #[cfg(unix)]
                            identity: (data.dev(), data.ino(), data.ctime(), data.ctime_nsec()),
                        },
                    );
                }
            }
        }
        Ok(Self(files))
    }
}

fn check_context_files(contexts: &BTreeMap<String, &Value>) -> Result<()> {
    for (bundle, context) in contexts {
        let files = [
            (&context["manifest"]["path"], &context["manifest"]["digest"]),
            (
                &context["effective_settings"]["ontology_path"],
                &context["effective_settings"]["ontology_digest"],
            ),
        ];
        for (path, digest) in files {
            if path.is_null() && digest.is_null() {
                continue;
            }
            let path = Path::new(nonblank(path, "native context file path")?);
            let expected = nonblank(digest, "native context file digest")?;
            let contents = fs::read(path).with_context(|| format!("read {}", path.display()))?;
            let observed: String = Sha256::digest(contents)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            ensure!(
                observed == expected,
                "effective manifest or ontology changed during guidance check for {bundle:?}"
            );
        }
    }
    Ok(())
}

/// Attribute a failed native phase to the enrolled bundle that owns the file it names.
///
/// Native OKF reports a malformed concept file, such as unparsable frontmatter, with its
/// absolute path, while the phase label names every scoped bundle. The owning bundle is the one
/// whose effective root contains that path; a Markdown file under it identifies the concept.
fn attribute<T>(
    result: Result<T>,
    bundles: &BTreeMap<String, Bundle>,
    finding: &mut Finding,
) -> Result<T> {
    if let Err(error) = &result
        && !error.is::<UnavailableBundles>()
        && let Some((bundle, id)) = owning_concept(&format!("{error:#}"), bundles)
    {
        finding.bundle = Some(bundle);
        finding.id = id;
    }
    result
}

fn owning_concept(
    message: &str,
    bundles: &BTreeMap<String, Bundle>,
) -> Option<(String, Option<String>)> {
    let mut owner: Option<(usize, String, Option<String>)> = None;
    for bundle in bundles.values() {
        let Some(root) = bundle.root.to_str() else {
            continue;
        };
        let prefix = format!("{root}/");
        for (start, _) in message.match_indices(&prefix) {
            let rest = &message[start + prefix.len()..];
            let id = rest.find(".md").map(|end| &rest[..end]).filter(|relative| {
                rest[relative.len() + 3..]
                    .chars()
                    .next()
                    .is_none_or(|next| matches!(next, ':' | ' ' | ',' | ')' | '"' | '\''))
                    && source::safe_path(&format!("{relative}.md")).is_ok()
            });
            // The deepest enclosing root owns a file in nested bundle roots.
            if owner
                .as_ref()
                .is_none_or(|(length, ..)| root.len() > *length)
            {
                owner = Some((
                    root.len(),
                    bundle.id.clone(),
                    id.map(|relative| format!("/{relative}")),
                ));
            }
        }
    }
    owner.map(|(_, bundle, id)| (bundle, id))
}

fn validate_request(request: &Request, vocab: &Vocabulary) -> Result<()> {
    if let Some(consumer) = &request.consumer {
        for key in &request.decisions {
            if !vocab.supports(consumer, key) {
                return Err(InvalidInvocation(format!(
                    "consumer {consumer:?} does not support requested guidance decision {key:?}"
                ))
                .into());
            }
        }
    }
    Ok(())
}

fn relevant_lint(row: &Value) -> bool {
    match row["rule"].as_str() {
        Some("ontology-violation" | "invalid-reference") => true,
        Some("cross-bundle-reference") => row["code"] != "out-of-scope",
        _ => false,
    }
}

fn declared_types(row: &Value) -> Result<BTreeSet<String>> {
    let settings = &row["effective_settings"];
    let ontology = Path::new(nonblank(
        &settings["ontology_path"],
        "effective ontology path",
    )?);
    let source = fs::read(ontology)
        .with_context(|| format!("read effective ontology {}", ontology.display()))?;
    let document: yaml_serde::Mapping = yaml_serde::from_slice(&source)
        .with_context(|| format!("parse effective ontology {}", ontology.display()))?;
    let shapes = document
        .get("concepts")
        .and_then(yaml_serde::Value::as_mapping)
        .context("guidance ontology requires concept declarations")?;
    ensure!(
        shapes.contains_key("GuidanceRule")
            && (shapes.contains_key(SKILL_CONSULTATIONS)
                || shapes.contains_key(LEGACY_SKILL_CONSULTATIONS)),
        "guidance ontology must declare GuidanceRule and SkillConsultations (or GuidanceConsumer)"
    );
    shapes
        .keys()
        .map(|key| {
            key.as_str()
                .map(str::to_owned)
                .context("nonstring ontology type")
        })
        .collect()
}

fn compare_scope(
    stream: &Stream,
    ids: &[&str],
    bundles: &BTreeMap<String, Bundle>,
    contexts: &BTreeMap<String, &Value>,
) -> Result<()> {
    ensure!(
        read_scope(stream, ids, false)? == *bundles,
        "effective scope changed during guidance check"
    );
    for examined in stream.one("scope")?["examined"]
        .as_array()
        .context("missing examined scope")?
    {
        let id = nonblank(&examined["id"], "bundle ID")?;
        let interpretation = &examined["interpretation"];
        let settings = &interpretation["settings"];
        ensure!(
            interpretation["ontology_digest"]
                == contexts[id]["effective_settings"]["ontology_digest"]
                && interpretation["ontology_path"]
                    == contexts[id]["effective_settings"]["ontology_path"],
            "effective ontology changed during guidance check for {id:?}"
        );
        ensure!(
            settings["lint"]["ontology_violation"] != "off"
                && settings["lint"]["invalid_reference"] != "off",
            "required native ontology or reference findings are disabled for {id:?}"
        );
    }
    Ok(())
}

struct Document {
    bundle: String,
    id: String,
    fields: Value,
}

/// A projected concept whose header may have failed the strict source comparison.
struct Censused {
    bundle: String,
    id: String,
    fields: Result<Value>,
}

impl Document {
    fn checked(row: Censused) -> Result<Self> {
        Ok(Self {
            bundle: row.bundle,
            id: row.id,
            fields: row.fields?,
        })
    }
}

fn census(
    native: &Native<'_>,
    ids: &[&str],
    bundles: &BTreeMap<String, Bundle>,
    contexts: &BTreeMap<String, &Value>,
) -> Result<Vec<Censused>> {
    let mut args = vec!["search", "--full-scan"];
    for field in FIELDS {
        args.extend(["--project", field]);
    }
    let stream = native.run(ids, "search", &args)?;
    compare_scope(&stream, ids, bundles, contexts)?;
    let summary = stream.one("query-summary")?;
    let count = summary["returned"]
        .as_u64()
        .context("missing native result count")?;
    ensure!(
        stream.complete("matching")
            && summary["scan_complete"] == true
            && summary["partial"] == false
            && summary["has_more"] == false
            && summary["next_offset"].is_null()
            && summary["offset"] == 0
            && summary["filters"].as_array().is_some_and(Vec::is_empty)
            && summary["total_matches"] == count
            && summary["observed_matches"] == count
            && summary["examined_documents"] == count,
        "native guidance census did not deliver every examined concept"
    );
    let mut delivered = BTreeSet::new();
    let mut documents = Vec::new();
    for row in stream.records("projection") {
        let bundle_id = nonblank(&row["bundle"], "projected bundle ID")?;
        let id = nonblank(&row["id"], "projected concept ID")?;
        let bundle = bundles
            .get(bundle_id)
            .context("projected concept outside enrolled bundles")?;
        ensure!(
            row["version"] == bundle.version && delivered.insert((bundle_id, id)),
            "unexpected version or repeated concept {bundle_id}:{id}"
        );
        let fields =
            checked_header(bundle, id, row).with_context(|| format!("check {bundle_id}:{id}"));
        documents.push(Censused {
            bundle: bundle_id.to_owned(),
            id: id.to_owned(),
            fields,
        });
    }
    ensure!(
        documents.len() as u64 == count,
        "native guidance census omitted projected concepts"
    );
    Ok(documents)
}

fn checked_header(bundle: &Bundle, id: &str, projection: &Value) -> Result<Value> {
    let id = id
        .strip_prefix('/')
        .context("projected concept ID must begin with /")?;
    let source = contained_file(&bundle.root, &format!("{id}.md"))?;
    let mut file = BufReader::new(File::open(source)?);
    let mut header = String::new();
    file.read_line(&mut header)?;
    ensure!(
        header.trim_end_matches(['\r', '\n']) == "---",
        "missing YAML frontmatter"
    );
    loop {
        let count = file.read_line(&mut header)?;
        ensure!(count > 0, "missing closing YAML frontmatter delimiter");
        if header[header.len() - count..].trim_end_matches(['\r', '\n']) == "---" {
            break;
        }
    }
    let fields = serde_json::to_value(parse_frontmatter(&header)?)?;
    let native = projection["fields"]
        .as_array()
        .context("missing projected fields")?;
    ensure!(
        native.len() == FIELDS.len(),
        "native metadata projection count changed"
    );
    for (name, field) in FIELDS.iter().zip(native) {
        let occurrences = field["occurrences"]
            .as_array()
            .context("missing projected occurrences")?;
        let matching = match fields.get(name) {
            Some(value) => {
                matches!(occurrences.as_slice(), [item] if item["value"] == *value)
                    && field["present"] == true
            }
            None => occurrences.is_empty() && field["present"] == false,
        };
        ensure!(
            field["field"] == *name && matching,
            "source YAML disagrees with native field {name:?}"
        );
    }
    Ok(fields)
}

fn candidate(
    doc: &Document,
    request: &Request,
    consumer: &str,
    vocab: &Vocabulary,
) -> Option<Candidate> {
    if doc.fields["type"] != "GuidanceRule"
        || rules::skill_restriction(&doc.fields)
            .and_then(|(_, value)| value.as_array())
            .is_some_and(|values| !values.iter().any(|value| value.as_str() == Some(consumer)))
    {
        return None;
    }
    let decisions: Vec<_> = doc.fields["decisions"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .filter(|key| request.decisions.contains(*key) && vocab.supports(consumer, key))
        .map(str::to_owned)
        .collect();
    if decisions.is_empty() {
        return None;
    }
    Some(Candidate {
        bundle: doc.bundle.clone(),
        id: doc.id.clone(),
        decisions,
        applies_when: doc.fields["applies_when"].as_str()?.to_owned(),
        paths: doc.fields.get("paths").cloned(),
    })
}

fn verify_owner_refs(
    expected_roots: &BTreeMap<String, PathBuf>,
    catalog: &Catalog,
    native: &Native<'_>,
    owner_scopes: &mut BTreeMap<String, Bundle>,
    owners: &owner::OwnerReads,
    fields: &Value,
) -> Result<()> {
    for reference in owner::references(fields) {
        let locator = nonblank(&reference["locator"], "governing locator")?;
        let (id, concept) = locator
            .strip_prefix("okf://")
            .and_then(|v| v.split_once('/'))
            .context("expected a qualified governing locator")?;
        let selected = match owners.opening(id) {
            Some(owner::Opening::Ready(selected)) => selected.clone(),
            Some(owner::Opening::Unavailable(unavailable)) => {
                return Err(unavailable.clone().into());
            }
            None => owner::open(expected_roots, catalog, native, id)?,
        };
        if let Some(previous) = owner_scopes.get(id) {
            ensure!(
                previous == &selected,
                "governing source changed during lookup for {id}"
            );
        } else {
            owner_scopes.insert(id.to_owned(), selected);
        }
        owners.require_unchanged(id)?;
        let section = reference
            .get("heading")
            .map(serde_json::to_string)
            .transpose()?;
        if owner::Read::of(reference).is_some_and(|read| owners.proven(id, concept, &read)) {
            continue;
        }
        // Name the exact heading with the locator so a break identifies what is missing.
        let locator = match &section {
            Some(section) => format!("{locator} heading {section}"),
            None => locator.to_owned(),
        };
        // A read that did not prove the reference gets the exact per-reference lookup, so a
        // failure reports the same native diagnostic and message as ever.
        let locator = locator.as_str();
        let mut args = vec!["show"];
        let (shape, reason) = if let Some(section) = &section {
            args.extend(["--section", section]);
            ("section", "section-only")
        } else {
            args.push("--outline");
            ("outline", "outline-only")
        };
        args.push(concept);
        let resolved = native
            .run(&[id], "show", &args)
            .with_context(|| format!("read governing {locator}"))?;
        let found = resolved
            .one(shape)
            .with_context(|| format!("read governing {locator}"))?;
        ensure!(
            resolved.end["exit_code"] == 0
                && resolved.complete("examination")
                && resolved.complete("delivery")
                && resolved.end["reasons"] == serde_json::json!([reason])
                && found["id"] == format!("/{concept}")
                && section
                    .as_ref()
                    .is_none_or(|_| found["path"] == reference["heading"]),
            "could not establish exact governing source {locator}: {}",
            resolved.diagnostic
        );
    }
    if fields["alternative_for"]["kind"] == "repository-entry" {
        let locator = nonblank(
            &fields["alternative_for"]["locator"],
            "alternative_for.locator",
        )?;
        contained_file(native.target, locator)?;
    }
    Ok(())
}
