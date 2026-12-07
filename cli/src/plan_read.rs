use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::fs;
use std::io::{Seek, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::plan_exchange::{valid_bundle_id, valid_concept_id};

/// How a Planning selector resolved. Serializes to the kebab-case status reports carry.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum SelectionStatus {
    Resolved,
    NotFound,
    Ambiguous,
    Unresolved,
    WrongType,
}

impl SelectionStatus {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Resolved => "resolved",
            Self::NotFound => "not-found",
            Self::Ambiguous => "ambiguous",
            Self::Unresolved => "unresolved",
            Self::WrongType => "wrong-type",
        }
    }
}

/// Why a source or passage could not be delivered.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum GapCode {
    BundleUnavailable,
    ConceptUnavailable,
    HeadingUnavailable,
    IncoherentSource,
    IncompleteContent,
    MalformedReading,
}

impl fmt::Display for GapCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::BundleUnavailable => "bundle-unavailable",
            Self::ConceptUnavailable => "concept-unavailable",
            Self::HeadingUnavailable => "heading-unavailable",
            Self::IncoherentSource => "incoherent-source",
            Self::IncompleteContent => "incomplete-content",
            Self::MalformedReading => "malformed-reading",
        })
    }
}

/// What a recorded prerequisite establishes for the dependent record.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Disposition {
    Met,
    Unmet,
    Unknown,
}

const WORK_TYPES: &str = r#"type in ["WorkItem", "Increment"]"#;

pub(crate) mod scope;

pub fn read_context(cwd: &Path, selector: &Value) -> Result<Value> {
    let bundle = required_string(selector, "bundle")?;
    let reader = Reader { cwd };
    let mut report = Acquisition::new(bundle);

    let baseline = match reader.select(bundle) {
        Ok(selection) => match selection.open(&reader) {
            Ok(baseline) => baseline,
            Err(error) => {
                return Ok(Acquisition::unresolved(
                    selector,
                    bundle,
                    GapCode::IncoherentSource,
                    &error,
                ));
            }
        },
        Err(SelectionError::Unavailable(error)) => {
            return Ok(Acquisition::unresolved(
                selector,
                bundle,
                GapCode::BundleUnavailable,
                &error,
            ));
        }
        Err(SelectionError::Execution(error)) => return Err(error),
    };

    let planning = verify_planning_types(&reader, &baseline)
        .map(|()| read_planning(&reader, &baseline, selector));
    if let Err(error) = baseline.verify(&reader) {
        return Ok(Acquisition::unresolved(
            selector,
            bundle,
            GapCode::IncoherentSource,
            &error,
        ));
    }
    let (selection, brief, complete) = match planning {
        Err(error) => {
            return Ok(Acquisition::unresolved(
                selector,
                bundle,
                GapCode::BundleUnavailable,
                &error,
            ));
        }
        Ok(Err(error)) => {
            report.examined(&baseline);
            report.complete = false;
            return Ok(report.finish(
                selection_finding(
                    selector,
                    SelectionStatus::Unresolved,
                    &format!("{error:#}"),
                    &[],
                ),
                None,
            ));
        }
        Ok(Ok(outcome)) => outcome,
    };
    report.examined(&baseline);
    report.complete = complete;
    let Some(mut brief) = brief else {
        return Ok(report.finish(selection, None));
    };
    if !brief.findings.is_empty() {
        report.complete = false;
        brief.value["findings"] = json!(brief.findings);
    }
    if let Some(reading) = brief.reading.take() {
        let passages = ReadingBatch::acquire(&reader, &baseline, [&reading]);
        brief.reading = Some(passages.attribute(&mut report, reading));
        if let Some(reason) = report.unavailable.get(bundle).cloned() {
            return Ok(Acquisition::unresolved(
                selector,
                bundle,
                GapCode::IncoherentSource,
                &anyhow::anyhow!(reason),
            ));
        }
    }
    Ok(report.finish(selection, Some(brief)))
}

struct Acquisition {
    requested: Vec<String>,
    examined: BTreeMap<String, Value>,
    unavailable: BTreeMap<String, String>,
    complete: bool,
}

impl Acquisition {
    fn new(bundle: &str) -> Self {
        Self {
            requested: vec![bundle.to_owned()],
            examined: BTreeMap::new(),
            unavailable: BTreeMap::new(),
            complete: true,
        }
    }

    fn request(&mut self, bundle: &str) {
        if !self.requested.iter().any(|requested| requested == bundle) {
            self.requested.push(bundle.to_owned());
        }
    }

    fn examined(&mut self, baseline: &Baseline) {
        let bundle = &baseline.selection.bundle;
        self.examined.insert(bundle.clone(), baseline.source(None));
    }

    fn unavailable(&mut self, bundle: &str, reason: &str) {
        self.complete = false;
        self.examined.remove(bundle);
        self.unavailable
            .insert(bundle.to_owned(), reason.to_owned());
    }

    fn unresolved(selector: &Value, bundle: &str, code: GapCode, error: &anyhow::Error) -> Value {
        // Once the Planning source is incoherent its declarations cannot establish scope.
        let mut report = Self::new(bundle);
        let reason = format!("{code}: {error:#}");
        report.unavailable(bundle, &reason);
        report.finish(
            selection_finding(selector, SelectionStatus::Unresolved, &reason, &[]),
            None,
        )
    }

    fn scope(&self) -> Value {
        json!({
                "requested": self.requested.iter().map(|bundle| json!({"bundle": bundle})).collect::<Vec<_>>(),
                "examined": self.requested.iter().filter_map(|bundle| self.examined.get(bundle)).collect::<Vec<_>>(),
                "unavailable": self.requested.iter().filter_map(|bundle| self.unavailable.get(bundle)
                    .map(|reason| json!({"bundle": bundle, "reason": reason}))).collect::<Vec<_>>(),
                "complete": self.complete
        })
    }

    fn finish(self, selection: Value, brief: Option<Brief>) -> Value {
        let mut acquired = json!({"scope": self.scope(), "selection": selection});
        if let Some(brief) = brief {
            acquired["brief"] = brief.value;
            if let Some(reading) = brief.reading {
                acquired["reading"] = reading;
            }
        }
        acquired
    }
}

struct Reader<'a> {
    cwd: &'a Path,
}

impl Reader<'_> {
    fn check_passage_reader(&self) -> Result<()> {
        let output = Command::new("okf")
            .current_dir(self.cwd)
            .args(["version", "--json"])
            .output()
            .context("inspect native OKF read capabilities")?;
        ensure!(
            output.status.success(),
            "OKF capability inspection failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        let version: Value =
            serde_json::from_slice(&output.stdout).context("invalid OKF capability result")?;
        ensure!(
            version["kind"] == "version" && version["tool"] == "okf",
            "unexpected OKF capability result"
        );
        let release = required_string(&version, "tool_version")?;
        let parsed = Version::parse(release).context("invalid native OKF version")?;
        let minimum = Version::new(0, 7, 0);
        ensure!(
            !parsed.cmp_precedence(&minimum).is_lt(),
            "OKF {release} is below the required version {minimum}"
        );
        let compiler = &version["context_compiler"];
        ensure!(
            required_array(compiler, "request_kinds")?.contains(&json!("exact"))
                && required_array(compiler, "exact_request_versions")?.contains(&json!(1))
                && required_array(compiler, "query_result_versions")?.contains(&json!(1))
                && required_array(&version, "operation_stream_versions")?.contains(&json!(2)),
            "OKF {release} did not advertise a compatible exact-read contract"
        );
        Ok(())
    }

    fn run(
        &self,
        bundle: &str,
        binding: Option<(&str, &str)>,
        operation: &str,
        args: &[&str],
    ) -> Result<Stream> {
        self.run_with_input(bundle, binding, operation, args, None)
    }

    fn run_with_input(
        &self,
        bundle: &str,
        binding: Option<(&str, &str)>,
        operation: &str,
        args: &[&str],
        input: Option<&[u8]>,
    ) -> Result<Stream> {
        let label = format!("OKF {operation} for {bundle}");
        let mut command = Command::new("okf");
        command.current_dir(self.cwd).arg("--json");
        if bundle.starts_with('-') {
            // OKF treats a separate leading-hyphen value as another option.
            command.arg(format!("--bundle-id={bundle}"));
        } else {
            command.args(["--bundle-id", bundle]);
        }
        match operation {
            "bundle select" => {}
            "read" => {
                command.args(["--guidance", "summary"]);
            }
            _ => {
                command.args(["--guidance", "off"]);
            }
        }
        if let Some((flag, value)) = binding {
            command.args([flag, value]);
        }
        if let Some(bytes) = input {
            // A file-backed stdin avoids blocking on subprocess output and keeps authored
            // bodies out of process arguments.
            let mut file = tempfile::tempfile().context("prepare native OKF input")?;
            file.write_all(bytes).context("write native OKF input")?;
            file.rewind().context("rewind native OKF input")?;
            command.stdin(Stdio::from(file));
        }
        let output = command
            .args(args)
            .output()
            .with_context(|| format!("invoke {label}"))?;
        Stream::decode(output, operation, label)
    }

    fn select(&self, bundle: &str) -> std::result::Result<Selection, SelectionError> {
        let stream = self
            .run(bundle, None, "bundle select", &["bundle", "select"])
            .map_err(SelectionError::Execution)?;
        if matches!(stream.end["exit_code"].as_i64(), Some(2 | 3))
            && (stream.end["reasons"] == json!(["usage-error"])
                || stream.end["reasons"] == json!(["environment-error"]))
        {
            return Err(SelectionError::Unavailable(anyhow::anyhow!(
                "{} failed: {}",
                stream.label,
                stream.diagnostic
            )));
        }
        Self::decode_selection(bundle, &stream).map_err(SelectionError::Execution)
    }

    fn decode_selection(bundle: &str, stream: &Stream) -> Result<Selection> {
        stream.require_complete()?;
        let selected = stream.one("bundle-selection")?;
        ensure!(
            selected["id"] == bundle,
            "OKF selected an unexpected bundle for {bundle}"
        );
        let root = required_string(selected, "root")?.to_owned();
        let token = required_string(selected, "token")?.to_owned();
        let immutable = match selected["source"].as_str() {
            Some("directory" | "git-override") => false,
            Some("git-snapshot") if selected["access"] == "read-only" => true,
            source => bail!("OKF did not expose a supported source for {bundle} ({source:?})"),
        };
        Ok(Selection {
            bundle: bundle.to_owned(),
            root,
            token,
            immutable,
        })
    }
}

impl Stream {
    pub(crate) fn decode(output: Output, operation: &str, label: String) -> Result<Self> {
        let diagnostic = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        // A child killed by a signal has no exit code and no trustworthy framing.
        let Some(exit_code) = output.status.code() else {
            bail!(
                "{label} did not exit normally ({}): {diagnostic}",
                output.status
            );
        };
        let stdout = std::str::from_utf8(&output.stdout)
            .with_context(|| format!("{label} returned non-UTF-8 output: {diagnostic}"))?;
        let stream_version = if operation == "read" { 2 } else { 1 };
        ensure!(
            operation != "read" || stdout.ends_with('\n'),
            "{label} returned interrupted framing: {diagnostic}"
        );
        let mut records = stdout
            .lines()
            .map(serde_json::from_str)
            .collect::<std::result::Result<Vec<Value>, _>>()
            .with_context(|| format!("{label} returned invalid NDJSON: {diagnostic}"))?
            .into_iter();
        let start = records
            .next()
            .with_context(|| format!("{label} omitted operation-start: {diagnostic}"))?;
        let mut payloads: Vec<Value> = records.collect();
        let end = payloads
            .pop()
            .with_context(|| format!("{label} omitted operation-complete: {diagnostic}"))?;
        ensure!(
            start["kind"] == "operation-start"
                && start["command"] == operation
                && start["schema_version"] == 1
                && start["stream_version"] == stream_version
                && end["kind"] == "operation-complete"
                && end["schema_version"] == 1
                && end["exit_code"].as_i64() == Some(i64::from(exit_code))
                && payloads.iter().all(|record| record["kind"]
                    .as_str()
                    .is_some_and(|kind| !matches!(kind, "operation-start" | "operation-complete")))
                && if output.status.success() {
                    matches!(end["outcome"].as_str(), Some("ok" | "partial"))
                } else {
                    end["outcome"] == "failed"
                },
            "{label} returned invalid operation framing: {diagnostic}"
        );
        Ok(Self {
            payloads,
            end,
            label,
            diagnostic,
        })
    }
}

enum SelectionError {
    Unavailable(anyhow::Error),
    Execution(anyhow::Error),
}

pub(crate) struct Stream {
    payloads: Vec<Value>,
    pub(crate) end: Value,
    label: String,
    pub(crate) diagnostic: String,
}

#[derive(Debug)]
pub(crate) struct PendingRecovery(String);

#[derive(Debug)]
pub(crate) struct ChangedBaseline(&'static str);

impl fmt::Display for ChangedBaseline {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for ChangedBaseline {}

impl fmt::Display for PendingRecovery {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for PendingRecovery {}

impl Stream {
    pub(crate) fn records<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a Value> {
        self.payloads
            .iter()
            .filter(move |record| record["kind"] == kind)
    }

    pub(crate) fn one<'a>(&'a self, kind: &'a str) -> Result<&'a Value> {
        let mut rows = self.records(kind);
        let row = rows
            .next()
            .with_context(|| format!("{} omitted {kind}", self.label))?;
        ensure!(rows.next().is_none(), "{} repeated {kind}", self.label);
        Ok(row)
    }

    pub(crate) fn complete(&self, dimension: &str) -> bool {
        self.end["completeness"][dimension] == "complete"
    }

    fn require_success(&self) -> Result<()> {
        self.require_no_pending_recovery()?;
        ensure!(
            self.end["exit_code"] == 0,
            "{} failed: {}",
            self.label,
            self.diagnostic
        );
        Ok(())
    }

    pub(crate) fn require_no_pending_recovery(&self) -> Result<()> {
        if self.end["publication"] == "recovery-required"
            || self.usage_error("okf: usage error: pending transaction;")
        {
            let mut detail = format!(
                "{} requires native OKF recovery before retrying: {}",
                self.label, self.diagnostic
            );
            if let Some(reached) = self.end["commit_reached"].as_bool() {
                detail.push_str(&format!(" (native commit reached: {reached})"));
            }
            return Err(PendingRecovery(detail).into());
        }
        Ok(())
    }

    pub(crate) fn require_complete(&self) -> Result<()> {
        self.require_success()?;
        ensure!(
            self.end["outcome"] == "ok"
                && self.complete("examination")
                && self.complete("delivery"),
            "{} did not report complete examination and delivery",
            self.label
        );
        Ok(())
    }

    fn usage_error(&self, prefix: &str) -> bool {
        self.end["exit_code"] == 2
            && self.complete("delivery")
            && self.end["reasons"] == json!(["usage-error"])
            && self.diagnostic.starts_with(prefix)
    }
}

enum BaselineVersion {
    WorkingTree { digest: String },
    Revision { commit: String },
}

struct Selection {
    bundle: String,
    root: String,
    token: String,
    immutable: bool,
}

impl Selection {
    fn open(self, reader: &Reader<'_>) -> Result<Baseline> {
        let version = if self.immutable {
            BaselineVersion::Revision {
                commit: self.selected_revision(reader)?,
            }
        } else {
            BaselineVersion::WorkingTree {
                digest: self.digest(reader)?,
            }
        };
        Ok(Baseline {
            selection: self,
            version,
        })
    }

    fn run_selected(&self, reader: &Reader<'_>, operation: &str, args: &[&str]) -> Result<Stream> {
        reader.run(
            &self.bundle,
            Some(("--selection", &self.token)),
            operation,
            args,
        )
    }

    fn selected_revision(&self, reader: &Reader<'_>) -> Result<String> {
        let stream = self.run_selected(
            reader,
            "bundle context",
            &["bundle", "context", "--operation", "show"],
        )?;
        stream.require_complete()?;
        let context = stream.one("bundle-context")?;
        let scope = stream.one("context-scope")?;
        let commit = required_string(&context["snapshot"], "commit")?;
        ensure!(
            matches!(commit.len(), 40 | 64) && commit.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "OKF did not supply a full commit for {}",
            self.bundle
        );
        ensure!(
            context["root"] == self.root
                && context["snapshot"]["access"] == "read-only"
                && context["snapshot"]["state"] == "matched"
                && scope["complete"] == true
                && scope["requested"] == json!([self.bundle])
                && scope["unavailable"] == json!([])
                && scope["examined"]
                    == json!([{
                        "bundle": self.bundle,
                        "root": self.root,
                        "version": format!("git:{commit}"),
                    }]),
            "OKF did not establish the selected immutable source for {}",
            self.bundle
        );
        Ok(commit.to_owned())
    }

    fn digest(&self, reader: &Reader<'_>) -> Result<String> {
        self.scoped_digest(reader, &[])
    }

    fn scoped_digest(&self, reader: &Reader<'_>, scope: &[String]) -> Result<String> {
        // OKF treats a separate leading-hyphen value as another option.
        let scope_flags: Vec<String> = scope
            .iter()
            .map(|bundle| format!("--scope-bundle={bundle}"))
            .collect();
        let mut args = vec!["changeset", "digest"];
        args.extend(scope_flags.iter().map(String::as_str));
        let stream = self.run_selected(reader, "changeset digest", &args)?;
        stream.require_complete()?;
        ensure!(
            stream.end["completeness"]["consistency"] == "guarded-baseline",
            "OKF did not supply a guarded baseline for {}",
            self.bundle
        );
        let baseline = stream.one("baseline")?;
        ensure!(
            baseline["bundle"] == self.root,
            "OKF returned a baseline for a different root"
        );
        if !scope.is_empty() {
            let bundles: BTreeSet<_> = std::iter::once(self.bundle.as_str())
                .chain(scope.iter().map(String::as_str))
                .collect();
            for field in ["requested", "examined"] {
                let observed = required_array(&baseline["scope"], field)?;
                ensure!(
                    observed.len() == bundles.len()
                        && observed
                            .iter()
                            .map(Value::as_str)
                            .collect::<Option<BTreeSet<_>>>()
                            == Some(bundles.clone()),
                    "OKF did not verify the requested reference-validation scope"
                );
            }
            ensure!(
                baseline["scope"]["unavailable"] == json!([]),
                "A reference-validation bundle was unavailable"
            );
        }
        Ok(required_string(baseline, "base_digest")?.to_owned())
    }
}

struct Baseline {
    selection: Selection,
    version: BaselineVersion,
}

impl Baseline {
    fn verify(&self, reader: &Reader<'_>) -> Result<()> {
        if let BaselineVersion::WorkingTree { digest } = &self.version {
            ensure!(
                self.selection.digest(reader)? == *digest,
                "OKF baseline changed during acquisition for {}",
                self.selection.bundle
            );
        }
        Ok(())
    }

    fn run(&self, reader: &Reader<'_>, operation: &str, args: &[&str]) -> Result<Stream> {
        let selected = &self.selection;
        let (stream, consistency) = match &self.version {
            BaselineVersion::WorkingTree { .. } => (
                selected.run_selected(reader, operation, args)?,
                "working-tree",
            ),
            BaselineVersion::Revision { commit } => {
                // Native historical reads reject --selection. The prior selection-bound
                // context provides the commit; verify the exact snapshot returned per read.
                let stream = reader.run(
                    &selected.bundle,
                    Some(("--revision", commit)),
                    operation,
                    args,
                )?;
                if !matches!(operation, "search" | "backlinks") {
                    let snapshot = stream.one("snapshot-context")?;
                    let evidence = required_array(snapshot, "evidence")?;
                    ensure!(
                        matches!(evidence.as_slice(), [entry]
                            if entry["bundle"] == selected.bundle
                                && entry["commit"] == *commit
                                && entry["source_root"] == selected.root
                                && entry["root"] == selected.root
                                && entry["lock_divergence"] == false),
                        "{operation} did not establish the selected native snapshot for {}",
                        selected.bundle
                    );
                }
                // Search and backlinks carry the snapshot in their verified scope and rows.
                (stream, "immutable-revision")
            }
        };
        ensure!(
            stream.end["completeness"]["consistency"] == consistency,
            "{operation} did not examine the selected version of {}",
            selected.bundle
        );
        Ok(stream)
    }

    fn version_label(&self) -> String {
        match &self.version {
            BaselineVersion::WorkingTree { .. } => "working-tree".to_owned(),
            BaselineVersion::Revision { commit } => format!("git:{commit}"),
        }
    }

    fn source(&self, id: Option<&str>) -> Value {
        let mut source = match &self.version {
            BaselineVersion::WorkingTree { .. } => {
                json!({"bundle": self.selection.bundle, "working_tree": true})
            }
            BaselineVersion::Revision { commit } => {
                json!({"bundle": self.selection.bundle, "revision": commit})
            }
        };
        if let Some(id) = id {
            source["id"] = json!(id);
        }
        source
    }

    fn examined_scope(&self, stream: &Stream) -> Result<bool> {
        let selected = &self.selection;
        let version = self.version_label();
        let scope = stream.one("scope")?;
        ensure!(
            scope["requested"] == json!([selected.bundle]),
            "OKF examined a different scope than the requested Planning bundle"
        );
        let examined = required_array(scope, "examined")?;
        ensure!(
            examined.iter().all(|entry| entry["id"] == selected.bundle
                && entry["root"] == selected.root
                && entry["version"] == version),
            "OKF reported an unexpected examined bundle, root, or version"
        );
        Ok(examined.len() == 1 && required_array(scope, "unavailable")?.is_empty())
    }

    fn project(
        &self,
        reader: &Reader<'_>,
        id: &str,
        fields: &[&str],
    ) -> Result<Option<Projection>> {
        let mut args = vec!["show", id];
        for field in fields {
            args.extend(["--project", field]);
        }
        let stream = self.run(reader, "show", &args)?;
        if stream.usage_error("okf: usage error: concept not found: ") {
            return Ok(None);
        }
        stream.require_complete()?;
        // Native show uses this projection label even after reporting snapshot evidence.
        let projection = Projection::read(
            stream.one("projection")?,
            &self.selection.bundle,
            "working-tree",
        )?;
        ensure!(
            projection.id == id,
            "OKF returned a different concept than {id}"
        );
        ensure!(
            fields
                .iter()
                .all(|field| projection.fields.contains_key(*field)),
            "OKF did not return all requested projection fields for {id}"
        );
        Ok(Some(projection))
    }
}

#[derive(Clone)]
struct Projection {
    id: String,
    fields: BTreeMap<String, Option<Value>>,
}

impl Projection {
    fn read(row: &Value, bundle: &str, version: &str) -> Result<Self> {
        let id = required_string(row, "id")?.to_owned();
        ensure!(
            valid_concept_id(&id),
            "OKF returned an invalid concept identity {id:?}"
        );
        ensure!(
            row["bundle"] == bundle && row["version"] == version,
            "OKF returned an unexpected bundle or version for {id}"
        );
        let mut fields = BTreeMap::new();
        for field in required_array(row, "fields")? {
            let key = required_string(field, "field")?;
            let value = match field["present"].as_bool() {
                Some(false) => None,
                Some(true) => Some(match field.get("value") {
                    Some(value) => value.clone(),
                    None => {
                        let occurrences = required_array(field, "occurrences")?;
                        let [occurrence] = occurrences.as_slice() else {
                            bail!("OKF returned an incomplete projection of {key:?} for {id}");
                        };
                        ensure!(
                            occurrence["path"] == key,
                            "OKF returned an unexpected projection path"
                        );
                        occurrence
                            .get("value")
                            .context("OKF omitted projected value")?
                            .clone()
                    }
                }),
                None => bail!("OKF omitted projection field presence for {key:?}"),
            };
            ensure!(
                fields.insert(key.to_owned(), value).is_none(),
                "OKF repeated projection field {key:?}"
            );
        }
        Ok(Self { id, fields })
    }

    fn value(&self, field: &str) -> Option<&Value> {
        self.fields.get(field).and_then(Option::as_ref)
    }

    fn string(&self, field: &str) -> Option<&str> {
        self.value(field)
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
    }
}

struct Brief {
    value: Value,
    findings: Vec<Value>,
    reading: Option<Value>,
}

fn verify_planning_types(reader: &Reader<'_>, baseline: &Baseline) -> Result<()> {
    read_planning_ontology(reader, baseline).map(drop)
}

fn read_planning_ontology(reader: &Reader<'_>, baseline: &Baseline) -> Result<Stream> {
    let ontology = baseline.run(reader, "ontology list", &["ontology", "list"])?;
    ontology.require_complete()?;
    for required in ["WorkItem", "Increment"] {
        ensure!(
            ontology
                .records("ontology_type")
                .any(|record| record["name"] == required),
            "selected Planning bundle does not declare {required}"
        );
    }
    Ok(ontology)
}

fn read_planning(
    reader: &Reader<'_>,
    baseline: &Baseline,
    selector: &Value,
) -> Result<(Value, Option<Brief>, bool)> {
    let fields = [
        "type",
        "planning_id",
        "state",
        "specifications",
        "depends_on",
        "write_resources",
        "reading",
        "parent",
    ];
    let (selection, projected, complete) = select_work_item(reader, baseline, selector, &fields)?;
    let Some(projected) = projected else {
        return Ok((selection, None, complete));
    };
    let mut brief = read_brief(
        reader,
        baseline,
        &projected,
        &selection["record"],
        |record, value, findings| read_prerequisite(reader, baseline, record, value, findings),
    )?;
    read_inherited_prerequisites(reader, baseline, &projected, &mut brief)?;
    Ok((selection, Some(brief), complete))
}

/// Appends the prerequisites each owning Increment declares, nearest owner first, after the
/// WorkItem's own. Each row names its declaring Increment in `inherited_from`. The walk follows
/// declared owners and stops where an owner is missing or is not an Increment; readiness reports
/// that ownership gap.
fn read_inherited_prerequisites(
    reader: &Reader<'_>,
    baseline: &Baseline,
    projected: &Projection,
    brief: &mut Brief,
) -> Result<()> {
    let bundle = &baseline.selection.bundle;
    let mut seen = BTreeSet::from([projected.id.clone()]);
    let mut owner = projected
        .string("parent")
        .filter(|id| valid_concept_id(id))
        .map(str::to_owned);
    let mut rows = Vec::new();
    while let Some(id) = owner.take() {
        if !seen.insert(id.clone()) {
            break;
        }
        let declarer = identity(bundle, &id);
        let record = match baseline.project(reader, &id, &["type", "parent", "depends_on"]) {
            Ok(Some(record)) if record.string("type") == Some("Increment") => record,
            Ok(_) => break,
            Err(error) => {
                if error.is::<PendingRecovery>() {
                    return Err(error);
                }
                brief.findings.push(json!({
                    "code": "unresolved-owner", "record": declarer,
                    "reason": format!("{error:#}"),
                }));
                break;
            }
        };
        if let Some(dependencies) =
            list_field(&record, "depends_on", &declarer, &mut brief.findings)
        {
            for value in dependencies {
                if let Some(mut row) =
                    read_prerequisite(reader, baseline, &declarer, value, &mut brief.findings)
                {
                    row["inherited_from"] = declarer.clone();
                    rows.push(row);
                }
            }
        }
        owner = record
            .string("parent")
            .filter(|id| valid_concept_id(id))
            .map(str::to_owned);
    }
    append_prerequisites(&mut brief.value, rows);
    Ok(())
}

fn append_prerequisites(brief: &mut Value, rows: Vec<Value>) {
    if let Some(prerequisites) = brief["prerequisites"].as_array_mut() {
        prerequisites.extend(rows);
    }
}

fn read_brief(
    reader: &Reader<'_>,
    baseline: &Baseline,
    projected: &Projection,
    record: &Value,
    mut prerequisite: impl FnMut(&Value, &Value, &mut Vec<Value>) -> Option<Value>,
) -> Result<Brief> {
    ensure!(
        matches!(
            projected.string("state"),
            Some("Planned" | "Active" | "Done" | "Cancelled")
        ),
        "Selected WorkItem has an unsupported recorded state"
    );
    let body = read_payload(reader, baseline, &projected.id, None)
        .map_err(|gap| anyhow::anyhow!("{}: {}", gap.code, gap.reason))?;
    let mut brief = Brief {
        value: json!({"body": body, "specifications": [], "prerequisites": []}),
        findings: Vec::new(),
        reading: projected.value("reading").cloned(),
    };
    if let Some(specifications) =
        list_field(projected, "specifications", record, &mut brief.findings)
    {
        let mut values = Vec::new();
        for value in specifications {
            if let Some((bundle, id)) = value.as_str().and_then(qualified_locator) {
                values.push(identity(bundle, id));
            } else {
                brief.findings.push(json!({
                    "code": "invalid-specification",
                    "record": record,
                    "reason": "A declared Specification does not have a qualified concept identity."
                }));
            }
        }
        brief.value["specifications"] = json!(values);
    }
    if let Some(writes) = list_field(projected, "write_resources", record, &mut brief.findings) {
        if writes
            .iter()
            .all(|value| value.as_str().is_some_and(nonblank))
        {
            brief.value["write_resources"] = json!(writes);
        } else {
            brief.findings.push(json!({
                "code": "invalid-write-resources",
                "record": record,
                "reason": "The expected write scope contains an invalid resource."
            }));
        }
    }
    if let Some(dependencies) = list_field(projected, "depends_on", record, &mut brief.findings) {
        let values: Vec<_> = dependencies
            .iter()
            .filter_map(|value| prerequisite(record, value, &mut brief.findings))
            .collect();
        brief.value["prerequisites"] = json!(values);
    }
    Ok(brief)
}

fn select_work_item(
    reader: &Reader<'_>,
    baseline: &Baseline,
    selector: &Value,
    fields: &[&str],
) -> Result<(Value, Option<Projection>, bool)> {
    let bundle = &baseline.selection.bundle;
    let (record, selected_planning_id) = if let Some(id) = selector["planning_id"].as_str() {
        let (matches, complete) = search_planning_id(reader, baseline, id)?;
        let identities: Vec<_> = matches
            .iter()
            .map(|record| identity(bundle, &record.id))
            .collect();
        let finding = |status, reason| {
            (
                selection_finding(selector, status, reason, &identities),
                None,
                complete,
            )
        };
        match matches.as_slice() {
            [_, _, ..] => {
                return Ok(finding(
                    SelectionStatus::Ambiguous,
                    "Multiple current Planning records use the requested Planning ID.",
                ));
            }
            _ if !complete => {
                return Ok(finding(
                    SelectionStatus::Unresolved,
                    "Native lookup did not establish complete matching and delivery.",
                ));
            }
            [] => {
                return Ok(finding(
                    SelectionStatus::NotFound,
                    "No current Planning record uses the requested Planning ID.",
                ));
            }
            [record] if record.string("type") != Some("WorkItem") => {
                return Ok(finding(
                    SelectionStatus::WrongType,
                    "The Planning ID belongs to an Increment.",
                ));
            }
            [record] => (record.id.clone(), Some(id)),
        }
    } else {
        (required_string(selector, "id")?.to_owned(), None)
    };
    let Some(projected) = baseline.project(reader, &record, fields)? else {
        let (status, reason, complete) = if selected_planning_id.is_some() {
            (
                SelectionStatus::Unresolved,
                "The record found by Planning ID did not resolve by its returned concept path.",
                false,
            )
        } else {
            (
                SelectionStatus::NotFound,
                "The exact concept path does not select a current record.",
                true,
            )
        };
        return Ok((
            selection_finding(selector, status, reason, &[]),
            None,
            complete,
        ));
    };
    let record = identity(bundle, &projected.id);
    let record_type = projected
        .string("type")
        .context("Selected concept has no usable type projection")?;
    if record_type != "WorkItem" {
        ensure!(
            selected_planning_id.is_none(),
            "OKF returned a different type for the Planning ID match"
        );
        return Ok((
            selection_finding(
                selector,
                SelectionStatus::WrongType,
                "The exact concept is not a WorkItem.",
                &[record],
            ),
            None,
            true,
        ));
    }
    let planning_id = projected
        .string("planning_id")
        .context("Selected WorkItem has no usable Planning ID")?;
    ensure!(
        selected_planning_id.is_none_or(|id| id == planning_id),
        "OKF returned a different Planning ID for the selected WorkItem"
    );
    Ok((
        json!({
            "selector": selector,
            "status": SelectionStatus::Resolved,
            "record": record,
            "planning_id": planning_id,
        }),
        Some(projected),
        true,
    ))
}

fn search_planning_id(
    reader: &Reader<'_>,
    baseline: &Baseline,
    id: &str,
) -> Result<(Vec<Projection>, bool)> {
    let (records, complete) = search_planning(
        reader,
        baseline,
        &["type", "planning_id"],
        Some(&format!("planning_id={id}")),
    )?;
    ensure!(
        records
            .iter()
            .all(|record| record.string("planning_id") == Some(id)),
        "OKF returned an unexpected Planning ID match"
    );
    Ok((records, complete))
}

fn search_planning(
    reader: &Reader<'_>,
    baseline: &Baseline,
    fields: &[&str],
    filter: Option<&str>,
) -> Result<(Vec<Projection>, bool)> {
    let mut args = vec!["search", "--facet-filter", WORK_TYPES, "--full-scan"];
    if let Some(filter) = filter {
        args.extend(["--field", filter]);
    }
    for field in fields {
        args.extend(["--project", field]);
    }
    let stream = baseline.run(reader, "search", &args)?;
    stream.require_success()?;
    let selected = &baseline.selection;
    let version = baseline.version_label();
    let mutable = matches!(baseline.version, BaselineVersion::WorkingTree { .. });
    let scope_complete = baseline.examined_scope(&stream)?;
    let summary = stream.one("query-summary")?;
    let summary_scope = required_array(summary, "scope")?;
    ensure!(
        summary_scope
            .iter()
            .all(|entry| entry["bundle"] == selected.bundle
                && entry["root"] == selected.root
                && entry["version"] == version
                && entry["mutable"] == mutable),
        "OKF query summary reported an unexpected examined scope"
    );
    let mut records = Vec::new();
    let mut identities = BTreeSet::new();
    for row in stream.records("projection") {
        let record = Projection::read(row, &selected.bundle, &version)?;
        ensure!(
            matches!(record.string("type"), Some("WorkItem" | "Increment"))
                && identities.insert(record.id.clone())
                && fields
                    .iter()
                    .all(|field| record.fields.contains_key(*field)),
            "OKF returned an unexpected Planning projection"
        );
        records.push(record);
    }
    let count = json!(records.len());
    let complete = scope_complete
        && summary_scope.len() == 1
        && summary["scan_complete"] == true
        && summary["partial"] == false
        && summary["offset"] == 0
        && summary["total_matches"] == count
        && summary["observed_matches"] == count
        && summary["returned"] == count
        && summary["has_more"] == false
        && stream.end["outcome"] == "ok"
        && ["examination", "matching", "delivery"]
            .into_iter()
            .all(|dimension| stream.complete(dimension));
    Ok((records, complete))
}

fn list_field<'a>(
    projection: &'a Projection,
    field: &str,
    record: &Value,
    findings: &mut Vec<Value>,
) -> Option<&'a [Value]> {
    let value = projection.value(field)?;
    if let Some(values) = value.as_array() {
        Some(values)
    } else {
        findings.push(json!({
            "code": "invalid-planning-field",
            "record": record,
            "reason": format!("The stored {field} field is not an array.")
        }));
        None
    }
}

fn read_prerequisite(
    reader: &Reader<'_>,
    baseline: &Baseline,
    dependent: &Value,
    value: &Value,
    findings: &mut Vec<Value>,
) -> Option<Value> {
    let bundle = &baseline.selection.bundle;
    let Some(id) = value.as_str().filter(|id| valid_concept_id(id)) else {
        findings.push(json!({
            "code": "invalid-prerequisite",
            "record": dependent,
            "reason": "A prerequisite does not identify a concept in the selected Planning bundle."
        }));
        return None;
    };
    let record = identity(bundle, id);
    let target = baseline.project(reader, id, &["type", "planning_id", "state"]);
    let projected = target.as_ref().ok().and_then(Option::as_ref);
    let planning_id = projected.and_then(|target| target.string("planning_id"));
    let mut row = json!({"record": record});
    if let Some(planning_id) = planning_id {
        row["planning_id"] = json!(planning_id);
    }
    let (disposition, reason) = match target {
        Ok(Some(target))
            if matches!(target.string("type"), Some("WorkItem" | "Increment"))
                && planning_id.is_some() =>
        {
            match target.string("state") {
                Some("Done") => (
                    Disposition::Met,
                    "The recorded prerequisite is Done.".to_owned(),
                ),
                Some("Planned" | "Active") => (
                    Disposition::Unmet,
                    "The recorded prerequisite outcome is pending.".to_owned(),
                ),
                Some("Cancelled") => (
                    Disposition::Unknown,
                    "The cancelled prerequisite has no confirmed disposition.".to_owned(),
                ),
                _ => (
                    Disposition::Unknown,
                    "The prerequisite has an unsupported recorded state.".to_owned(),
                ),
            }
        }
        Ok(Some(_)) => (
            Disposition::Unknown,
            "The prerequisite is not a supported WorkItem or Increment.".to_owned(),
        ),
        Ok(None) => (
            Disposition::Unknown,
            "The prerequisite concept is missing.".to_owned(),
        ),
        Err(error) => (Disposition::Unknown, format!("{error:#}")),
    };
    if disposition == Disposition::Unknown {
        findings
            .push(json!({"code": "unresolved-prerequisite", "record": record, "reason": reason}));
    }
    row["disposition"] = json!(disposition);
    row["reason"] = json!(reason);
    Some(row)
}

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
struct ReadingKey {
    bundle: String,
    id: String,
    heading: Option<Vec<String>>,
}

impl ReadingKey {
    fn from_declaration(declared: &Value) -> Option<Self> {
        let fields = declared.as_object()?;
        if fields
            .keys()
            .any(|key| !matches!(key.as_str(), "concept" | "heading" | "purpose"))
        {
            return None;
        }
        let (bundle, id) = qualified_locator(declared["concept"].as_str()?)?;
        if !nonblank(declared["purpose"].as_str()?) {
            return None;
        }
        let heading = match fields.get("heading") {
            None => None,
            Some(heading) => {
                let components = heading.as_array()?;
                if components.is_empty() {
                    return None;
                }
                Some(
                    components
                        .iter()
                        .map(|item| {
                            item.as_str()
                                .filter(|value| nonblank(value))
                                .map(str::to_owned)
                        })
                        .collect::<Option<Vec<_>>>()?,
                )
            }
        };
        Some(Self {
            bundle: bundle.to_owned(),
            id: id.to_owned(),
            heading,
        })
    }
}

pub(crate) fn valid_reading_declaration(value: &Value) -> bool {
    ReadingKey::from_declaration(value).is_some()
}

#[derive(Default)]
struct ReadingBatch {
    passages: BTreeMap<ReadingKey, Value>,
    sources: BTreeMap<String, std::result::Result<Value, String>>,
}

impl ReadingBatch {
    fn acquire<'a>(
        reader: &Reader<'_>,
        planning: &Baseline,
        readings: impl IntoIterator<Item = &'a Value>,
    ) -> Self {
        let mut keys = BTreeMap::<String, BTreeMap<ReadingKey, &str>>::new();
        for declared in readings.into_iter().filter_map(Value::as_array).flatten() {
            if let Some(key) = ReadingKey::from_declaration(declared) {
                keys.entry(key.bundle.clone())
                    .or_default()
                    .entry(key)
                    .or_insert_with(|| {
                        declared["purpose"]
                            .as_str()
                            .expect("a reading key exists only for a declaration with a purpose")
                    });
            }
        }
        let mut batch = Self::default();
        if keys.is_empty() {
            return batch;
        }
        let support = reader.check_passage_reader();
        for (bundle, keys) in keys {
            let owned_baseline;
            let baseline = if bundle == planning.selection.bundle {
                planning
            } else {
                let selected = match reader.select(&bundle) {
                    Ok(selection) => selection,
                    Err(SelectionError::Unavailable(error) | SelectionError::Execution(error)) => {
                        batch.source_gap(
                            bundle,
                            keys.into_keys(),
                            GapCode::BundleUnavailable,
                            error,
                        );
                        continue;
                    }
                };
                owned_baseline = match selected.open(reader) {
                    Ok(baseline) => baseline,
                    Err(error) => {
                        batch.source_gap(
                            bundle,
                            keys.into_keys(),
                            GapCode::IncoherentSource,
                            error,
                        );
                        continue;
                    }
                };
                &owned_baseline
            };
            let results = match &support {
                Ok(()) => read_selected_passages(reader, baseline, &keys),
                Err(error) => Ok(keys
                    .keys()
                    .map(|_| Err(Gap::incomplete(format!("{error:#}"))))
                    .collect()),
            };
            let results = results.and_then(|results| {
                baseline.verify(reader)?;
                Ok(results)
            });
            let results = match results {
                Ok(results) => results,
                Err(error) => {
                    batch.source_gap(bundle, keys.into_keys(), GapCode::IncoherentSource, error);
                    continue;
                }
            };
            batch.sources.insert(bundle, Ok(baseline.source(None)));
            for (key, payload) in keys.into_keys().zip(results) {
                let passage = match payload {
                    Ok(text) => json!({
                        "status": "delivered",
                        "source": baseline.source(Some(&key.id)),
                        "text": text
                    }),
                    Err(gap) => gap.value(),
                };
                batch.passages.insert(key, passage);
            }
        }
        batch
    }

    fn attribute(&self, report: &mut Acquisition, reading: Value) -> Value {
        let declarations = match reading {
            Value::Array(entries) => entries,
            malformed => {
                report.complete = false;
                return json!([{"declared": malformed, "malformed": true}]);
            }
        };
        Value::Array(
            declarations
                .into_iter()
                .map(|declared| {
                    if let Some((bundle, _)) =
                        declared["concept"].as_str().and_then(qualified_locator)
                    {
                        report.request(bundle);
                    }
                    let Some(key) = ReadingKey::from_declaration(&declared) else {
                        report.complete = false;
                        return json!({"declared": declared, "malformed": true});
                    };
                    let source = self
                        .sources
                        .get(&key.bundle)
                        .expect("acquire settled every bundle of the attributed declarations");
                    match source {
                        Ok(source) => {
                            report.examined.insert(key.bundle.clone(), source.clone());
                        }
                        Err(reason) => report.unavailable(&key.bundle, reason),
                    }
                    let passage = self
                        .passages
                        .get(&key)
                        .expect("acquire settled every passage of the attributed declarations");
                    if passage["status"] != "delivered" {
                        report.complete = false;
                    }
                    json!({"declared": declared, "passage": passage})
                })
                .collect(),
        )
    }

    fn source_gap(
        &mut self,
        bundle: String,
        keys: impl IntoIterator<Item = ReadingKey>,
        code: GapCode,
        error: anyhow::Error,
    ) {
        let gap = Gap {
            code,
            reason: format!("{error:#}"),
        };
        let value = gap.value();
        self.sources.insert(bundle, Err(gap.reason));
        for key in keys {
            self.passages.insert(key, value.clone());
        }
    }
}

struct Gap {
    code: GapCode,
    reason: String,
}

impl Gap {
    fn incomplete(reason: String) -> Self {
        Self {
            code: GapCode::IncompleteContent,
            reason,
        }
    }

    fn value(&self) -> Value {
        json!({"status": "unavailable", "code": self.code, "reason": self.reason})
    }
}

type Passage = std::result::Result<String, Gap>;

struct ExactRead<'a> {
    key: &'a ReadingKey,
    purpose: &'a str,
    index: usize,
    /// The native read row for this passage, built once for sizing and for the request.
    request: Value,
}

impl<'a> ExactRead<'a> {
    fn new(index: usize, key: &'a ReadingKey, purpose: &'a str) -> Self {
        let mut request = json!({
            "key": format!("reading-{index}"),
            "id": key.id,
            "required": true,
            "purpose": purpose
        });
        match &key.heading {
            Some(heading) => request["section"] = json!(heading),
            None => request["body"] = json!(true),
        }
        Self {
            key,
            purpose,
            index,
            request,
        }
    }

    fn label(&self) -> String {
        format!("reading-{}", self.index)
    }
}

struct ExactOutcome {
    passage: Passage,
    limited: bool,
}

fn read_selected_passages(
    reader: &Reader<'_>,
    baseline: &Baseline,
    keys: &BTreeMap<ReadingKey, &str>,
) -> Result<Vec<Passage>> {
    // Choose every route up front. A failed exact acquisition never starts a legacy read
    // for the same selector, including when native limits are reached during subdivision.
    let (exact, legacy): (Vec<_>, Vec<_>) = keys
        .iter()
        .enumerate()
        .map(|(index, (key, purpose))| ExactRead::new(index, key, purpose))
        .partition(|read| exact_singleton_fits(baseline, read));
    let mut results: Vec<Option<Passage>> = (0..keys.len()).map(|_| None).collect();
    let expected_selection = match (&baseline.version, exact.first()) {
        (BaselineVersion::WorkingTree { .. }, Some(read)) => {
            observe_exact_selection(reader, baseline, read.key).map(Some)
        }
        _ => Ok(None),
    };
    let mut pending = Vec::new();
    if !exact.is_empty() {
        pending.push(exact);
    }
    while let Some(group) = pending.pop() {
        let outcomes = match expected_selection.as_ref() {
            Ok(selection) => read_exact(reader, baseline, selection.as_deref(), &group),
            Err(error) => Err(anyhow::anyhow!("{error:#}")),
        };
        let outcomes = match outcomes {
            Ok(outcomes) => outcomes,
            Err(error) if error.is::<ChangedBaseline>() => return Err(error),
            Err(error) => group
                .iter()
                .map(|_| ExactOutcome {
                    passage: Err(Gap::incomplete(format!("{error:#}"))),
                    limited: false,
                })
                .collect(),
        };
        let group_size = group.len();
        let mut retry = Vec::new();
        for (read, outcome) in group.into_iter().zip(outcomes) {
            if outcome.limited && group_size > 1 {
                retry.push(read);
            } else {
                results[read.index] = Some(outcome.passage);
            }
        }
        if retry.len() == group_size {
            // The native limit yielded no progress. Keep both child requests strictly
            // smaller than the parent, including for an attributable request-level limit.
            let upper = retry.split_off(retry.len() / 2);
            pending.push(upper);
        }
        if !retry.is_empty() {
            pending.push(retry);
        }
        if !pending.is_empty() {
            baseline.verify(reader)?;
        }
    }
    if !legacy.is_empty() {
        baseline.verify(reader)?;
        for read in legacy {
            let key = read.key;
            results[read.index] = Some(read_payload(
                reader,
                baseline,
                &key.id,
                key.heading.as_deref(),
            ));
        }
    }
    Ok(results
        .into_iter()
        .map(|row| row.expect("every exact read settled"))
        .collect())
}

fn exact_singleton_fits(baseline: &Baseline, read: &ExactRead<'_>) -> bool {
    // The minimum supported OKF release defaults to 8 MiB of retained passage bytes
    // and a 32 MiB encoded result limit. A source of at most 4 MiB bounds the Markdown
    // to 24 MiB under worst-case JSON escaping, leaving headroom for selector metadata.
    const SOURCE_LIMIT: u64 = 4 * 1024 * 1024;
    const SELECTOR_LIMIT: usize = 16 * 1024;
    let Ok(root) = Path::new(&baseline.selection.root).canonicalize() else {
        return false;
    };
    let Some(relative) = read.key.id.strip_prefix('/') else {
        return false;
    };
    read.request.to_string().len() <= SELECTOR_LIMIT
        && root
            .join(format!("{relative}.md"))
            .canonicalize()
            .ok()
            .filter(|path| path.starts_with(&root))
            .and_then(|path| fs::metadata(path).ok())
            .is_some_and(|metadata| metadata.is_file() && metadata.len() <= SOURCE_LIMIT)
}

fn read_exact(
    reader: &Reader<'_>,
    baseline: &Baseline,
    expected_selection: Option<&str>,
    reads: &[ExactRead<'_>],
) -> Result<Vec<ExactOutcome>> {
    let selected = &baseline.selection;
    #[derive(Serialize)]
    struct Request<'a> {
        reads: Vec<&'a Value>,
        request_version: u8,
    }
    let request = serde_json::to_vec(&Request {
        reads: reads.iter().map(|read| &read.request).collect(),
        request_version: 1,
    })?;
    let binding = match &baseline.version {
        BaselineVersion::WorkingTree { .. } => ("--selection", selected.token.as_str()),
        BaselineVersion::Revision { commit } => ("--revision", commit.as_str()),
    };
    let stream = reader.run_with_input(
        &selected.bundle,
        Some(binding),
        "read",
        &["read", "--from", "-"],
        Some(&request),
    )?;
    let result = exact_result(&stream, baseline)?;
    let source = verify_exact_scope(baseline, &stream, result)?;
    if let Some(expected) = expected_selection {
        ensure!(
            source["selection_sha256"] == expected,
            "{} reported a different exact-read selection",
            stream.label
        );
    }
    let outcome = &result["outcome"];
    ensure!(
        matches!(
            outcome["satisfaction"].as_str(),
            Some("passed" | "failed" | "unknown")
        ) && (stream.end["exit_code"] == 0) == (outcome["satisfaction"] == "passed")
            && if outcome["satisfaction"] == "passed" {
                stream.end["outcome"] == "ok"
                    && stream.complete("examination")
                    && stream.complete("content")
                    && stream.complete("expansion")
            } else {
                stream.end["outcome"] == "failed"
            },
        "{} returned a contradictory required exact-read result",
        stream.label
    );
    exact_outcomes(result, reads)
}

fn observe_exact_selection(
    reader: &Reader<'_>,
    baseline: &Baseline,
    key: &ReadingKey,
) -> Result<String> {
    // The selection receipt is checked by OKF. A metadata-only invocation also exposes
    // the opaque digest to compare with every separate passage response, even if a
    // bundle has no guidance origins. It acquires no text.
    let request = json!({
        "request_version": 1,
        "reads": [{"key": "selection", "id": key.id, "project": ["$id"], "required": false}]
    })
    .to_string();
    let stream = baseline
        .selection
        .run_selected(reader, "read", &["read", "--from", &request])?;
    let result = exact_result(&stream, baseline)?;
    let source = verify_exact_scope(baseline, &stream, result)?;
    let outcomes = required_array(result, "request_outcomes")?;
    ensure!(
        stream.end["exit_code"] == 0
            && stream.complete("examination")
            && result["outcome"]["satisfaction"] == "not-applicable"
            && result["passages"] == json!([])
            && matches!(outcomes.as_slice(), [row]
                if row["key"] == "selection"
                    && row["bundle"] == key.bundle
                    && row["id"] == key.id
                    && row["required"] == false
                    && row["project"] == json!(["$id"])
                    && row["body"] == false
                    && row["section"].is_null()
                    && row["passage_id"].is_null()),
        "{} did not establish the exact-read selection without passages",
        stream.label
    );
    Ok(required_string(source, "selection_sha256")?.to_owned())
}

fn exact_result<'a>(stream: &'a Stream, baseline: &Baseline) -> Result<&'a Value> {
    stream.require_no_pending_recovery()?;
    ensure!(
        matches!(stream.end["exit_code"].as_i64(), Some(0 | 1)) && stream.complete("delivery"),
        "{} did not deliver a complete exact result ({}): {}",
        stream.label,
        stream.end["reasons"],
        stream.diagnostic
    );
    ensure!(
        stream.payloads.iter().all(|row| matches!(
            row["kind"].as_str(),
            Some("query-result" | "snapshot-context" | "guidance" | "guidance-scope")
        )),
        "{} returned an unexpected exact-read record",
        stream.label
    );
    let artifact = stream.one("query-result").with_context(|| {
        format!(
            "{}: {} {}",
            stream.label, stream.end["reasons"], stream.diagnostic
        )
    })?;
    let result = &artifact["result"];
    let outcome = &result["outcome"];
    ensure!(
        artifact["schema_version"] == 1
            && result["artifact"] == "okf-query-result"
            && result["artifact_version"] == 1
            && result["query_contract"] == 2
            && result["query"]["kind"] == "exact"
            && result["query"]["owner"] == baseline.selection.bundle
            && outcome["execution"] == "completed"
            && matches!(
                outcome["examination"].as_str(),
                Some("complete" | "partial")
            )
            && stream.end["completeness"]["examination"] == outcome["examination"]
            && result["baseline"]["coverage"] == *outcome,
        "{} returned an incompatible exact result or terminal outcome",
        stream.label
    );
    Ok(result)
}

fn verify_exact_scope<'a>(
    baseline: &Baseline,
    stream: &Stream,
    result: &'a Value,
) -> Result<&'a Value> {
    let selected = &baseline.selection;
    let scope = required_array(&result["baseline"], "scope")?;
    ensure!(
        matches!(scope.as_slice(), [source]
        if source["bundle"] == selected.bundle
            && source["available"] == true
                && source["observed_version"] == baseline.version_label()
                && match &baseline.version {
                    BaselineVersion::WorkingTree { .. } => {
                        source["requested_version"].is_null()
                    }
                    BaselineVersion::Revision { commit } => {
                        source["requested_version"] == *commit
                    }
                }),
        "{} examined an unexpected exact-read scope",
        stream.label
    );
    // The mutable invocation is bound by the native receipt. Where the selected
    // operation emits public guidance origins, check those against the same root.
    let effective_root = match &baseline.version {
        BaselineVersion::WorkingTree { .. } => {
            ensure!(
                stream.end["completeness"]["consistency"] == "working-tree"
                    && stream.records("snapshot-context").next().is_none(),
                "{} did not use the selected working tree",
                stream.label
            );
            selected.root.as_str()
        }
        BaselineVersion::Revision { commit } => {
            let snapshot = stream.one("snapshot-context")?;
            let evidence = required_array(snapshot, "evidence")?;
            ensure!(
                stream.end["completeness"]["consistency"] == "immutable-revision"
                    && matches!(evidence.as_slice(), [entry]
                        if entry["bundle"] == selected.bundle
                            && entry["source_root"] == selected.root
                            && entry["root"] == selected.root
                            && entry["commit"] == *commit
                            && entry["lock_divergence"] == false),
                "{} did not use the selected immutable source",
                stream.label
            );
            required_string(&evidence[0], "root")?
        }
    };
    for guidance in stream.records("guidance") {
        ensure!(
            guidance["origin"]["bundle"] == selected.bundle
                && guidance["origin"]["root"] == effective_root,
            "{} reported guidance from an unexpected root",
            stream.label
        );
    }
    Ok(&scope[0])
}

fn exact_outcomes(result: &Value, reads: &[ExactRead<'_>]) -> Result<Vec<ExactOutcome>> {
    let outcomes = exact_index(
        required_array(result, "request_outcomes")?,
        |row| &row["key"],
    )?;
    let requirements = exact_index(required_array(result, "requirements")?, |row| {
        &row["population"]["key"]
    })?;
    let passages = exact_index(required_array(result, "passages")?, |row| &row["id"])?;
    let passage_evidence = exact_index(required_array(&result["baseline"], "passages")?, |row| {
        &row["id"]
    })?;
    let diagnostics = exact_index(required_array(result, "diagnostics")?, |row| &row["id"])?;
    let sources = exact_index(required_array(result, "sources")?, |row| &row["id"])?;
    let dependencies = exact_index(
        required_array(&result["baseline"], "dependencies")?,
        |row| &row["id"],
    )?;
    if sources
        .values()
        .chain(dependencies.values())
        .any(|source| source["check"] == "changed")
    {
        return Err(ChangedBaseline("OKF detected a source change during exact read").into());
    }
    ensure!(
        sources == dependencies,
        "OKF reported contradictory exact-read source evidence"
    );
    ensure!(
        passages.len() == passage_evidence.len()
            && passages.iter().all(|(id, passage)| {
                passage_evidence.get(id).is_some_and(|observed| {
                    [
                        "bytes",
                        "payload_sha256",
                        "selector",
                        "source",
                        "source_dependency_ids",
                    ]
                    .iter()
                    .all(|field| passage[*field] == observed[*field])
                })
            }),
        "OKF reported contradictory exact passage evidence"
    );
    if outcomes.is_empty()
        && requirements.is_empty()
        && passages.is_empty()
        && result["outcome"]["examination"] == "partial"
        && result["outcome"]["acquisition"] == "partial"
        && result["outcome"]["satisfaction"] == "unknown"
    {
        let [diagnostic] = diagnostics.values().copied().collect::<Vec<_>>()[..] else {
            bail!("OKF omitted attributable exact-read outcomes");
        };
        let affected = required_array(diagnostic, "affected")?;
        let labels: BTreeSet<_> = reads.iter().map(ExactRead::label).collect();
        let explicitly_scoped = affected.as_slice() == [json!(reads[0].key.bundle)]
            || affected.len() == labels.len()
                && affected
                    .iter()
                    .map(Value::as_str)
                    .collect::<Option<BTreeSet<_>>>()
                    == Some(labels.iter().map(String::as_str).collect());
        return reads
            .iter()
            .map(|_| {
                Ok(ExactOutcome {
                    passage: Err(Gap::incomplete(
                        required_string(diagnostic, "message")?.to_owned(),
                    )),
                    limited: diagnostic["code"] == "resource-limit" && explicitly_scoped,
                })
            })
            .collect();
    }
    ensure!(
        outcomes.len() == reads.len() && requirements.len() == reads.len(),
        "OKF returned a different number of outcomes than selected exact reads"
    );
    let mut used_passages = BTreeSet::new();
    let mut rows = Vec::with_capacity(reads.len());
    let mut failed = false;
    for read in reads {
        let key = read.key;
        let label = read.label();
        let outcome = outcomes
            .get(label.as_str())
            .context("missing exact outcome")?;
        let requirement = requirements
            .get(label.as_str())
            .context("missing exact requirement")?;
        let section = json!(key.heading);
        ensure!(
            outcome["id"] == key.id
                && outcome["bundle"] == key.bundle
                && outcome["purpose"] == read.purpose
                && outcome["required"] == true
                && outcome["body"] == key.heading.is_none()
                && outcome["section"] == section
                && outcome["project"] == json!([])
                && outcome["projection_id"].is_null()
                && requirement["rule"] == "exact-acquisition"
                && requirement["evidence"]["key"] == label
                && requirement["evidence"]["passage_id"] == outcome["passage_id"]
                && requirement["evidence"]["projection_id"].is_null()
                && requirement["diagnostic_ids"] == outcome["diagnostic_ids"],
            "OKF returned a different exact selector or requirement for {label}"
        );
        let row = match outcome["status"].as_str() {
            Some("acquired") => {
                let id = required_string(outcome, "passage_id")?;
                ensure!(
                    used_passages.insert(id)
                        && requirement["status"] == "passed"
                        && outcome["diagnostic_ids"] == json!([]),
                    "OKF returned a contradictory acquired outcome for {label}"
                );
                let passage = passages.get(id).context("missing acquired passage")?;
                let text = verify_exact_passage(passage, &sources, read, result)?;
                ExactOutcome {
                    passage: Ok(text),
                    limited: false,
                }
            }
            Some(status @ ("failed" | "unknown")) => {
                ensure!(
                    requirement["status"] == status && outcome["passage_id"].is_null(),
                    "OKF returned a contradictory failed outcome for {label}"
                );
                failed |= status == "failed";
                exact_gap(outcome, &diagnostics, &label)?
            }
            _ => bail!("OKF returned an unsupported exact-read status for {label}"),
        };
        rows.push(row);
    }
    let complete = used_passages.len() == reads.len();
    let satisfaction = if complete {
        "passed"
    } else if failed {
        "failed"
    } else {
        "unknown"
    };
    ensure!(
        passages.len() == used_passages.len()
            && result["outcome"]["satisfaction"] == satisfaction
            && result["outcome"]["acquisition"] == if complete { "complete" } else { "partial" },
        "OKF reported contradictory required exact-read coverage"
    );
    Ok(rows)
}

fn verify_exact_passage(
    passage: &Value,
    sources: &BTreeMap<&str, &Value>,
    read: &ExactRead<'_>,
    result: &Value,
) -> Result<String> {
    let key = read.key;
    let selector = &passage["selector"];
    let expected = match &key.heading {
        Some(heading) => selector["kind"] == "section" && selector["titles"] == json!(heading),
        None => selector["kind"] == "body",
    };
    let text = passage["text"]
        .as_str()
        .context("missing exact passage text")?;
    let digest =
        Sha256::digest(text.as_bytes())
            .iter()
            .fold(String::with_capacity(64), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            });
    ensure!(
        expected
            && passage["source"]["bundle"] == key.bundle
            && passage["source"]["id"] == key.id
            && passage["bytes"].as_u64() == Some(text.len() as u64)
            && passage["payload_sha256"] == digest,
        "OKF returned invalid exact passage identity or content for {}",
        read.label()
    );
    let locator = format!("okf://{}{}", key.bundle, key.id);
    let immutable = result["baseline"]["scope"][0]["observed_version"] != "working-tree";
    let [dependency] = required_array(passage, "source_dependency_ids")?.as_slice() else {
        bail!(
            "OKF did not identify the exact passage document for {}",
            read.label()
        );
    };
    let source = dependency
        .as_str()
        .and_then(|id| sources.get(id))
        .context("missing passage source evidence")?;
    ensure!(
        source["kind"] == "document"
            && source["locator"] == locator
            && source["state"] == "present"
            && source["check"] == "unchanged"
            && source["consumers"]
                .as_array()
                .is_some_and(|keys| keys.contains(&json!(read.label())))
            && source["source_sha256"].as_str().is_some()
            && if immutable {
                source["observation_method"] == "immutable-revision"
            } else {
                source["observation_method"] == "working-tree-rechecked"
                    && source["source_sha256"] == source["checked_sha256"]
            },
        "OKF did not verify the exact passage document for {}",
        read.label()
    );
    Ok(text.to_owned())
}

fn exact_gap(
    outcome: &Value,
    diagnostics: &BTreeMap<&str, &Value>,
    label: &str,
) -> Result<ExactOutcome> {
    let mut code = GapCode::IncompleteContent;
    let mut reasons = Vec::new();
    let mut limited = outcome["status"] == "unknown";
    for id in required_array(outcome, "diagnostic_ids")? {
        let diagnostic = id
            .as_str()
            .and_then(|id| diagnostics.get(id))
            .context("missing exact-read diagnostic")?;
        let kind = required_string(diagnostic, "code")?;
        limited &= kind == "resource-limit"
            && required_array(diagnostic, "affected")?
                .iter()
                .any(|key| key == label);
        // A missing document explains every other gap in it, so the most specific code wins
        // regardless of the order native OKF emits its diagnostics.
        code = match (kind, code) {
            ("missing-document", _) => GapCode::ConceptUnavailable,
            ("missing-section", GapCode::IncompleteContent) => GapCode::HeadingUnavailable,
            _ => code,
        };
        reasons.push(required_string(diagnostic, "message")?);
    }
    ensure!(!reasons.is_empty(), "OKF omitted diagnostics for {label}");
    Ok(ExactOutcome {
        passage: Err(Gap {
            code,
            reason: reasons.join("; "),
        }),
        limited,
    })
}

fn exact_index(
    rows: &[Value],
    identity: impl Fn(&Value) -> &Value,
) -> Result<BTreeMap<&str, &Value>> {
    let mut index = BTreeMap::new();
    for row in rows {
        let id = identity(row)
            .as_str()
            .context("OKF omitted an exact-read identity")?;
        ensure!(
            index.insert(id, row).is_none(),
            "OKF repeated exact-read ID {id}"
        );
    }
    Ok(index)
}

fn read_payload(
    reader: &Reader<'_>,
    baseline: &Baseline,
    id: &str,
    heading: Option<&[String]>,
) -> std::result::Result<String, Gap> {
    let incomplete = |error: anyhow::Error| Gap {
        code: GapCode::IncompleteContent,
        reason: format!("{error:#}"),
    };
    let mut args = vec!["show", id];
    let path;
    if let Some(heading) = heading {
        path = json!(heading).to_string();
        args.extend(["--section", &path]);
    } else {
        args.push("--body");
    }
    let stream = baseline.run(reader, "show", &args).map_err(incomplete)?;
    let unavailable = |code: GapCode, reason: &str| Gap {
        code,
        reason: reason.to_owned(),
    };
    if stream.usage_error("okf: usage error: concept not found: ") {
        return Err(unavailable(GapCode::ConceptUnavailable, &stream.diagnostic));
    }
    if heading.is_some() && stream.usage_error("okf: usage error: heading path ") {
        return Err(unavailable(GapCode::HeadingUnavailable, &stream.diagnostic));
    }
    stream.require_success().map_err(incomplete)?;
    let complete = stream.complete("examination") && stream.complete("delivery");
    if let Some(heading) = heading {
        let expected_partial = stream.end["outcome"] == "partial"
            && stream.end["completeness"]["content"] == "partial"
            && stream.end["reasons"] == json!(["section-only"]);
        let complete_content = stream.end["outcome"] == "ok" && stream.complete("content");
        if !complete || !(expected_partial || complete_content) {
            return Err(unavailable(
                GapCode::IncompleteContent,
                "OKF did not deliver a complete selected section.",
            ));
        }
        let section = stream.one("section").map_err(incomplete)?;
        if section["id"] != id || section["path"] != json!(heading) {
            return Err(unavailable(
                GapCode::IncompleteContent,
                "OKF returned a different concept or heading than the selected section.",
            ));
        }
        section["text"].as_str().map(str::to_owned).ok_or_else(|| {
            unavailable(
                GapCode::IncompleteContent,
                "OKF omitted the selected section text.",
            )
        })
    } else {
        if !complete || stream.end["outcome"] != "ok" || !stream.complete("content") {
            return Err(unavailable(
                GapCode::IncompleteContent,
                "OKF did not deliver a complete selected body.",
            ));
        }
        let body = stream.one("body").map_err(incomplete)?;
        if body["id"] != id {
            return Err(unavailable(
                GapCode::IncompleteContent,
                "OKF returned a different concept than the selected body.",
            ));
        }
        body["body"].as_str().map(str::to_owned).ok_or_else(|| {
            unavailable(
                GapCode::IncompleteContent,
                "OKF omitted the selected body text.",
            )
        })
    }
}

fn selection_finding(
    selector: &Value,
    status: SelectionStatus,
    reason: &str,
    matches: &[Value],
) -> Value {
    let mut finding = json!({"selector": selector, "status": status, "reason": reason});
    if !matches.is_empty() {
        finding["matches"] = json!(matches);
    }
    finding
}

fn identity(bundle: &str, id: &str) -> Value {
    json!({"bundle": bundle, "id": id})
}

fn required_string<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .filter(|value| nonblank(value))
        .with_context(|| format!("Missing or invalid {key:?}"))
}

fn required_array<'a>(value: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    value[key]
        .as_array()
        .with_context(|| format!("Missing or invalid {key:?} array"))
}

fn nonblank(value: &str) -> bool {
    !value.trim().is_empty()
}

pub(crate) fn qualified_locator(value: &str) -> Option<(&str, &str)> {
    let locator = value.strip_prefix("okf://")?;
    let slash = locator.find('/')?;
    let (bundle, id) = locator.split_at(slash);
    (valid_bundle_id(bundle)
        && valid_concept_id(id)
        && !id
            .chars()
            .any(|character| character.is_whitespace() || matches!(character, '?' | '#')))
    .then_some((bundle, id))
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, serde::Deserialize)]
pub(crate) struct ConceptIdentity {
    pub bundle: String,
    pub id: String,
}

impl ConceptIdentity {
    fn new(bundle: &str, id: &str) -> Self {
        Self {
            bundle: bundle.to_owned(),
            id: id.to_owned(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum EdgeKind {
    PartOf,
    DependsOn,
    NeedsMemberOutcome,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(crate) struct PlanningEdge {
    pub from: ConceptIdentity,
    pub kind: EdgeKind,
    pub to: ConceptIdentity,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum RecordType {
    WorkItem,
    Increment,
}

impl RecordType {
    /// The recorded `type` value.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::WorkItem => "WorkItem",
            Self::Increment => "Increment",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(crate) enum State {
    Planned,
    Active,
    Done,
    Cancelled,
}

impl State {
    fn read(value: Option<&str>) -> Option<Self> {
        match value? {
            "Planned" => Some(Self::Planned),
            "Active" => Some(Self::Active),
            "Done" => Some(Self::Done),
            "Cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// The recorded `state` value.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "Planned",
            Self::Active => "Active",
            Self::Done => "Done",
            Self::Cancelled => "Cancelled",
        }
    }
}

impl fmt::Display for State {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Clone)]
pub(crate) struct PlanningRecord {
    pub kind: RecordType,
    pub planning_id: Option<String>,
    pub state: Option<State>,
    // Later graph consumers use the same verified projection.
    #[allow(dead_code)]
    pub wave: Option<u64>,
    #[allow(dead_code)]
    pub write_resources: Option<Vec<String>>,
    pub parent: Option<ConceptIdentity>,
    /// Whether the record stores a `parent` value, usable or not.
    pub declares_parent: bool,
    pub dependencies: Vec<ConceptIdentity>,
    pub invalid_dependency: bool,
    brief: Option<Projection>,
}

#[derive(Clone, Default)]
pub(crate) struct PlanningGraph {
    pub records: BTreeMap<ConceptIdentity, PlanningRecord>,
    pub issued: BTreeMap<String, Vec<ConceptIdentity>>,
    pub edges: BTreeMap<PlanningEdge, Option<String>>,
    pub members: BTreeMap<ConceptIdentity, Vec<ConceptIdentity>>,
    pub population_complete: bool,
    /// Whether the native search delivered every WorkItem and Increment, regardless of whether
    /// each one has a usable Planning ID.
    pub records_complete: bool,
    pub edges_complete: bool,
    pub findings: Vec<Value>,
    exact_types: BTreeMap<ConceptIdentity, Option<String>>,
    exact_findings: BTreeMap<ConceptIdentity, String>,
}

/// The outcome of resolving one Planning selector against a [`PlanningGraph`]. It serializes to
/// the selection object that reports carry.
pub(crate) enum RecordSelection {
    Resolved {
        selector: Value,
        record: ConceptIdentity,
        planning_id: String,
    },
    Unresolved {
        selector: Value,
        status: SelectionStatus,
        reason: String,
        matches: Vec<Value>,
    },
}

impl RecordSelection {
    fn unresolved(
        selector: &Value,
        status: SelectionStatus,
        reason: &str,
        matches: Vec<Value>,
    ) -> Self {
        Self::Unresolved {
            selector: selector.clone(),
            status,
            reason: reason.to_owned(),
            matches,
        }
    }

    /// The selected record, when the selector resolved to one.
    pub(crate) fn record(&self) -> Option<&ConceptIdentity> {
        match self {
            Self::Resolved { record, .. } => Some(record),
            Self::Unresolved { .. } => None,
        }
    }

    /// Why the selector did not resolve to a record.
    pub(crate) fn reason(&self) -> Option<&str> {
        match self {
            Self::Resolved { .. } => None,
            Self::Unresolved { reason, .. } => Some(reason),
        }
    }

    pub(crate) fn selection_status(&self) -> SelectionStatus {
        match self {
            Self::Resolved { .. } => SelectionStatus::Resolved,
            Self::Unresolved { status, .. } => *status,
        }
    }

    pub(crate) fn status(&self) -> &'static str {
        self.selection_status().as_str()
    }

    pub(crate) fn selector(&self) -> &Value {
        match self {
            Self::Resolved { selector, .. } | Self::Unresolved { selector, .. } => selector,
        }
    }
}

impl Serialize for RecordSelection {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("selector", self.selector())?;
        map.serialize_entry("status", &self.selection_status())?;
        match self {
            Self::Resolved {
                record,
                planning_id,
                ..
            } => {
                map.serialize_entry("record", record)?;
                map.serialize_entry("planning_id", planning_id)?;
            }
            Self::Unresolved {
                reason, matches, ..
            } => {
                map.serialize_entry("reason", reason)?;
                if !matches.is_empty() {
                    map.serialize_entry("matches", matches)?;
                }
            }
        }
        map.end()
    }
}

/// Why an ownership walk stopped before reaching a record without an owner declaration.
pub(crate) enum AncestryIssue {
    /// The last record in the chain has no usable owner declaration.
    Undeclared,
    /// The `part-of` relationship to the declared owner is not established.
    Unestablished(PlanningEdge),
    /// The established relationship leads back to a record already in the chain.
    Cycle(PlanningEdge),
}

/// A record and the owners reached from it through established `part-of` relationships.
pub(crate) struct Ancestry<'a> {
    /// The starting record followed by each established owner, nearest first.
    pub chain: Vec<&'a ConceptIdentity>,
    pub issue: Option<AncestryIssue>,
}

impl Ancestry<'_> {
    /// The last record reached, whose owner declaration ended the walk.
    pub(crate) fn last(&self) -> &ConceptIdentity {
        self.chain.last().expect("an ancestry starts at its record")
    }

    /// The owners above the starting record, nearest first.
    pub(crate) fn owners(&self) -> &[&ConceptIdentity] {
        &self.chain[1..]
    }
}

/// A prerequisite that gates a record's start, declared by the record itself or inherited from
/// an owning Increment.
pub(crate) struct Prerequisite<'a> {
    /// The record that declares the prerequisite: the record itself or one of its owners.
    pub declared_by: &'a ConceptIdentity,
    /// The established `part-of` relationships from the record up to `declared_by`, nearest
    /// first. Empty for the record's own declaration.
    pub ownership: Vec<PlanningEdge>,
    pub target: &'a ConceptIdentity,
}

impl Prerequisite<'_> {
    /// Whether an owning Increment declares the prerequisite.
    pub(crate) fn inherited(&self) -> bool {
        !self.ownership.is_empty()
    }
}

impl PlanningGraph {
    /// Whether the reader established the recorded relationship without a gap.
    pub(crate) fn is_verified(
        &self,
        from: &ConceptIdentity,
        kind: EdgeKind,
        to: &ConceptIdentity,
    ) -> bool {
        self.edge_verified(&PlanningEdge {
            from: from.clone(),
            kind,
            to: to.clone(),
        })
    }

    /// Whether the reader established the recorded relationship without a gap.
    pub(crate) fn edge_verified(&self, edge: &PlanningEdge) -> bool {
        matches!(self.edges.get(edge), Some(None))
    }

    /// Whether the reader recorded an unusable value for the record's field.
    pub(crate) fn field_invalid(&self, record: &ConceptIdentity, field: &str) -> bool {
        self.findings.iter().any(|finding| {
            finding["record"]["id"] == record.id
                && finding["record"]["bundle"] == record.bundle
                && finding["field"] == field
        })
    }

    /// Follow the recorded owner of `record`, then that of each owner, along established
    /// `part-of` relationships. The walk ends at a record without an owner declaration or at the
    /// issue that prevents it from continuing. `record` must be a record of this graph.
    pub(crate) fn ancestry<'a>(&'a self, record: &'a ConceptIdentity) -> Ancestry<'a> {
        let mut chain = vec![record];
        loop {
            let current = *chain.last().expect("an ancestry starts at its record");
            let current_record = self
                .records
                .get(current)
                .expect("every record in an ancestry belongs to the graph");
            let Some(parent) = &current_record.parent else {
                // The reader also records an unusable parent for every WorkItem without one.
                let issue = (current_record.kind == RecordType::WorkItem
                    || self.field_invalid(current, "parent"))
                .then_some(AncestryIssue::Undeclared);
                return Ancestry { chain, issue };
            };
            let edge = || PlanningEdge {
                from: current.clone(),
                kind: EdgeKind::PartOf,
                to: parent.clone(),
            };
            // An established part-of relationship targets a current Increment of this graph.
            if !self.is_verified(current, EdgeKind::PartOf, parent) {
                let issue = Some(AncestryIssue::Unestablished(edge()));
                return Ancestry { chain, issue };
            }
            if chain.contains(&parent) {
                let issue = Some(AncestryIssue::Cycle(edge()));
                return Ancestry { chain, issue };
            }
            chain.push(parent);
        }
    }

    /// The prerequisites that gate the start of `record`: its own declarations followed by those
    /// of each owner reached along established `part-of` relationships, nearest owner first.
    /// Every member of an Increment inherits the Increment's prerequisites. `record` must be a
    /// record of this graph.
    pub(crate) fn effective_prerequisites<'a>(
        &'a self,
        record: &'a ConceptIdentity,
    ) -> Vec<Prerequisite<'a>> {
        let ancestry = self.ancestry(record);
        let mut ownership = Vec::new();
        let mut prerequisites = Vec::new();
        for (index, &declarer) in ancestry.chain.iter().enumerate() {
            if index > 0 {
                ownership.push(PlanningEdge {
                    from: ancestry.chain[index - 1].clone(),
                    kind: EdgeKind::PartOf,
                    to: declarer.clone(),
                });
            }
            for target in &self.records[declarer].dependencies {
                prerequisites.push(Prerequisite {
                    declared_by: declarer,
                    ownership: ownership.clone(),
                    target,
                });
            }
        }
        prerequisites
    }

    /// A copy of the graph in which `record` declares exactly `targets` as its prerequisites,
    /// in order. A retained declaration keeps its established or unestablished relationship. A
    /// new one is established when its target is a current record of the graph. `record` must
    /// be a record of this graph.
    pub(crate) fn with_prerequisites(
        &self,
        record: &ConceptIdentity,
        targets: &[ConceptIdentity],
    ) -> Self {
        let mut graph = self.clone();
        let declared: Vec<_> = graph
            .edges
            .keys()
            .filter(|edge| edge.from == *record && edge.kind == EdgeKind::DependsOn)
            .cloned()
            .collect();
        let mut retained = BTreeMap::new();
        for edge in declared {
            let gap = graph.edges.remove(&edge).flatten();
            retained.insert(edge.to, gap);
        }
        for target in targets {
            let gap = retained.remove(target).unwrap_or_else(|| {
                (!graph.records.contains_key(target)).then(|| {
                    "The target is missing from the examined WorkItem and Increment records."
                        .to_owned()
                })
            });
            let edge = PlanningEdge {
                from: record.clone(),
                kind: EdgeKind::DependsOn,
                to: target.clone(),
            };
            graph.edges.insert(edge, gap);
        }
        let current = graph
            .records
            .get_mut(record)
            .expect("the changed record belongs to the graph");
        current.dependencies = targets.to_vec();
        current.invalid_dependency = false;
        graph
    }

    pub fn resolve(&self, selector: &Value, allowed: &[RecordType]) -> RecordSelection {
        let bundle = selector["bundle"]
            .as_str()
            .expect("normalized Planning selector");
        let (matches, complete) = if let Some(id) = selector["planning_id"].as_str() {
            (
                self.issued.get(id).cloned().unwrap_or_default(),
                self.population_complete,
            )
        } else {
            let identity = ConceptIdentity::new(
                bundle,
                selector["id"]
                    .as_str()
                    .expect("normalized exact concept path"),
            );
            if let Some(reason) = self.exact_findings.get(&identity) {
                return RecordSelection::unresolved(
                    selector,
                    SelectionStatus::Unresolved,
                    reason,
                    Vec::new(),
                );
            }
            let matches = match self.exact_types.get(&identity) {
                Some(None) => {
                    return RecordSelection::unresolved(
                        selector,
                        SelectionStatus::NotFound,
                        "The exact concept path does not select a current record.",
                        Vec::new(),
                    );
                }
                Some(Some(_)) => vec![identity],
                None if self.records.contains_key(&identity) => vec![identity],
                None => Vec::new(),
            };
            let verified = !matches.is_empty();
            (matches, verified || self.population_complete)
        };
        let finding = |status, reason| {
            let identities = matches
                .iter()
                .map(|record| identity(bundle, &record.id))
                .collect::<Vec<_>>();
            RecordSelection::unresolved(selector, status, reason, identities)
        };
        match matches.as_slice() {
            [_, _, ..] => finding(
                SelectionStatus::Ambiguous,
                "Multiple current Planning records use the requested Planning ID.",
            ),
            _ if !complete => finding(
                SelectionStatus::Unresolved,
                "Native lookup did not establish complete matching and delivery.",
            ),
            [] => finding(
                SelectionStatus::NotFound,
                "No current Planning record matches the requested selector.",
            ),
            [identity] => match self.records.get(identity) {
                Some(record) if allowed.contains(&record.kind) => {
                    if let Some(id) = &record.planning_id {
                        RecordSelection::Resolved {
                            selector: selector.clone(),
                            record: identity.clone(),
                            planning_id: id.clone(),
                        }
                    } else {
                        finding(
                            SelectionStatus::Unresolved,
                            "The selected record has no usable Planning ID.",
                        )
                    }
                }
                _ => finding(
                    SelectionStatus::WrongType,
                    "The selected concept is not of the required Planning type.",
                ),
            },
        }
    }
}

pub(crate) struct GraphAcquisition {
    pub scope: Value,
    pub graph: PlanningGraph,
    pub bundle_root: Option<std::path::PathBuf>,
}

impl GraphAcquisition {
    pub(crate) fn unavailable(bundle: &str, reason: &str) -> Self {
        let mut scope = Acquisition::new(bundle);
        scope.unavailable(bundle, reason);
        Self {
            scope: scope.scope(),
            graph: PlanningGraph::default(),
            bundle_root: None,
        }
    }
}

pub(crate) struct PreparationRead<'a> {
    reader: Reader<'a>,
    baseline: Baseline,
}

#[derive(Default)]
pub(crate) struct ValidationSources {
    pub(crate) examined: Vec<Value>,
    pub(crate) unavailable: Vec<Value>,
}

impl<'a> PreparationRead<'a> {
    pub(crate) fn open(
        cwd: &'a Path,
        bundle: &str,
    ) -> Result<std::result::Result<Self, anyhow::Error>> {
        Self::open_selected(cwd, bundle, false)
    }

    pub(crate) fn open_for_write(
        cwd: &'a Path,
        bundle: &str,
    ) -> Result<std::result::Result<Self, anyhow::Error>> {
        Self::open_selected(cwd, bundle, true)
    }

    fn open_selected(
        cwd: &'a Path,
        bundle: &str,
        require_writable_baseline: bool,
    ) -> Result<std::result::Result<Self, anyhow::Error>> {
        let reader = Reader { cwd };
        let selection = match reader.select(bundle) {
            Ok(selection) => selection,
            Err(SelectionError::Unavailable(error)) => return Ok(Err(error)),
            Err(SelectionError::Execution(error)) => return Err(error),
        };
        if require_writable_baseline && selection.immutable {
            return Ok(Err(anyhow::anyhow!(
                "The selected Planning source is immutable"
            )));
        }
        let opened = selection
            .open(&reader)
            .map(|baseline| Self { reader, baseline });
        if require_writable_baseline {
            Ok(Ok(opened?))
        } else {
            Ok(opened)
        }
    }

    pub(crate) fn graph(&self, selectors: &[&Value]) -> GraphAcquisition {
        let bundle = &self.baseline.selection.bundle;
        if let Err(error) = verify_planning_types(&self.reader, &self.baseline) {
            return GraphAcquisition::unavailable(bundle, &format!("{error:#}"));
        }
        let graph = acquire_graph(&self.reader, &self.baseline, selectors, true);
        let mut scope = Acquisition::new(bundle);
        scope.examined(&self.baseline);
        scope.complete =
            graph.population_complete && graph.edges_complete && graph.findings.is_empty();
        GraphAcquisition {
            scope: scope.scope(),
            graph,
            bundle_root: Some(self.baseline.selection.root.clone().into()),
        }
    }

    pub(crate) fn verify(&self) -> Result<()> {
        self.baseline.verify(&self.reader)
    }

    pub(crate) fn body(&self, identity: &ConceptIdentity) -> Result<String> {
        let baseline = &self.baseline;
        ensure!(
            identity.bundle == baseline.selection.bundle,
            "Cannot read a Planning body outside the selected bundle"
        );
        let stream = baseline.run(&self.reader, "show", &["show", &identity.id, "--body"])?;
        stream.require_complete()?;
        ensure!(
            stream.complete("content"),
            "Native body delivery was incomplete"
        );
        let body = stream.one("body")?;
        ensure!(
            body["id"] == identity.id,
            "Native OKF returned a different body"
        );
        body["body"]
            .as_str()
            .map(str::to_owned)
            .context("Native OKF omitted the selected body text")
    }

    pub(crate) fn checkpoint(&self, identity: &ConceptIdentity) -> Result<Option<Value>> {
        ensure!(
            identity.bundle == self.baseline.selection.bundle,
            "Cannot read a checkpoint outside the selected Planning bundle"
        );
        let record = self
            .baseline
            .project(&self.reader, &identity.id, &["checkpoint"])?
            .context("The selected Increment disappeared during checkpoint acquisition")?;
        Ok(record.value("checkpoint").cloned())
    }

    pub(crate) fn fields(
        &self,
        id: &str,
        fields: &[&str],
    ) -> Result<Option<BTreeMap<String, Value>>> {
        Ok(self
            .baseline
            .project(&self.reader, id, fields)?
            .map(|record| {
                record
                    .fields
                    .into_iter()
                    .filter_map(|(field, value)| value.map(|value| (field, value)))
                    .collect()
            }))
    }

    pub(crate) fn run_changeset(
        &self,
        operation: &str,
        args: &[&str],
        document: &[u8],
    ) -> Result<Stream> {
        let selection = &self.baseline.selection;
        ensure!(
            !selection.immutable,
            "The selected Planning source is immutable"
        );
        self.reader.run_with_input(
            &selection.bundle,
            Some(("--selection", &selection.token)),
            operation,
            args,
            Some(document),
        )
    }

    pub(crate) fn validation_bundles(&self) -> Result<Vec<String>> {
        self.validation_bundles_with(&[])
    }

    pub(crate) fn validation_bundles_with(&self, proposed: &[String]) -> Result<Vec<String>> {
        let baseline = &self.baseline;
        let stream = baseline.run(&self.reader, "graph", &["graph"])?;
        stream.require_complete()?;
        ensure!(
            baseline.examined_scope(&stream)?,
            "Native graph did not examine the selected Planning bundle"
        );
        let bundle = &baseline.selection.bundle;
        let mut bundles: BTreeSet<_> = proposed
            .iter()
            .filter(|id| *id != bundle)
            .cloned()
            .collect();
        for edge in stream.records("bundle-edge") {
            if edge["reference_rule"].as_str().is_none() {
                continue;
            }
            ensure!(
                edge["source"]["bundle"] == *bundle,
                "Unexpected native reference source"
            );
            // Native write validation covers retained ontology references throughout the bundle.
            // Reading declarations and prose links have no reference rule.
            let resource = required_string(edge, "resource")?;
            if resource.starts_with("okf://") {
                let (target, _) = qualified_locator(resource)
                    .with_context(|| format!("Unusable typed reference {resource:?}"))?;
                if target != bundle {
                    bundles.insert(target.to_owned());
                }
            }
        }
        Ok(bundles.into_iter().collect())
    }

    pub(crate) fn validation_sources(&self, bundles: &[String]) -> Result<ValidationSources> {
        let mut sources = ValidationSources::default();
        for bundle in bundles {
            let source = match self.reader.select(bundle) {
                Ok(selection) if selection.immutable => selection
                    .selected_revision(&self.reader)
                    .map(|commit| json!({"bundle": bundle, "revision": commit})),
                Ok(_) => Ok(json!({"bundle": bundle, "working_tree": true})),
                Err(SelectionError::Unavailable(error)) => Err(error),
                Err(SelectionError::Execution(error)) => return Err(error),
            };
            match source {
                Ok(source) => sources.examined.push(source),
                Err(error) => {
                    sources
                        .unavailable
                        .push(json!({"bundle": bundle, "reason": format!("{error:#}")}));
                }
            }
        }
        Ok(sources)
    }

    pub(crate) fn open_guard(&self, bundles: &[String]) -> Result<String> {
        let BaselineVersion::WorkingTree { digest } = &self.baseline.version else {
            bail!("An immutable Planning source cannot supply a write baseline");
        };
        if bundles.is_empty() {
            return Ok(digest.clone());
        }
        self.baseline.selection.scoped_digest(&self.reader, bundles)
    }

    pub(crate) fn verify_guard(&self, bundles: &[String], digest: &str) -> Result<()> {
        self.verify_guard_with(&[], bundles, digest)
    }

    pub(crate) fn verify_guard_with(
        &self,
        proposed: &[String],
        bundles: &[String],
        digest: &str,
    ) -> Result<()> {
        if self.validation_bundles_with(proposed)? != bundles {
            return Err(ChangedBaseline(
                "The required reference-validation scope changed during acquisition",
            )
            .into());
        }
        if self
            .baseline
            .selection
            .scoped_digest(&self.reader, bundles)?
            != digest
        {
            return Err(ChangedBaseline(
                "The reference-validation baseline changed during acquisition",
            )
            .into());
        }
        Ok(())
    }

    pub(crate) fn contexts<'b>(
        &self,
        graph: &PlanningGraph,
        selections: impl IntoIterator<Item = (&'b Value, &'b ConceptIdentity, &'b Value)>,
    ) -> Result<BTreeMap<ConceptIdentity, Value>> {
        let baseline = &self.baseline;
        let bundle = &baseline.selection.bundle;
        let mut briefs = Vec::new();
        for (selection, identity, prerequisite_assessment) in selections {
            let record = graph
                .records
                .get(identity)
                .context("Native graph did not acquire the selected record")?;
            let prepared = record
                .brief
                .as_ref()
                .context("Native graph did not acquire the selected brief fields")
                .and_then(|projection| {
                    let mut brief = read_brief(
                        &self.reader,
                        baseline,
                        projection,
                        &selection["record"],
                        |record, value, findings| {
                            let target = ConceptIdentity::new(bundle, value.as_str()?);
                            let chain = json!([{
                                "from": identity,
                                "kind": "depends-on", "to": target,
                            }]);
                            Some(prepared_prerequisite(
                                graph,
                                record,
                                target,
                                &chain,
                                prerequisite_assessment,
                                findings,
                            ))
                        },
                    )?;
                    let rows = graph
                        .effective_prerequisites(identity)
                        .into_iter()
                        .filter(Prerequisite::inherited)
                        .map(|prerequisite| {
                            let mut chain = prerequisite.ownership.clone();
                            chain.push(PlanningEdge {
                                from: prerequisite.declared_by.clone(),
                                kind: EdgeKind::DependsOn,
                                to: prerequisite.target.clone(),
                            });
                            let mut row = prepared_prerequisite(
                                graph,
                                &json!(prerequisite.declared_by),
                                prerequisite.target.clone(),
                                &json!(chain),
                                prerequisite_assessment,
                                &mut brief.findings,
                            );
                            row["inherited_from"] = json!(prerequisite.declared_by);
                            row
                        })
                        .collect();
                    append_prerequisites(&mut brief.value, rows);
                    Ok(brief)
                });
            briefs.push((selection, identity, prepared));
        }
        // Do not follow a declared reading until its Planning locator is verified.
        self.verify()?;
        let passages = ReadingBatch::acquire(
            &self.reader,
            baseline,
            briefs
                .iter()
                .filter_map(|(_, _, brief)| brief.as_ref().ok()?.reading.as_ref()),
        );
        let mut contexts = BTreeMap::new();
        for (selection, identity, prepared) in briefs {
            let mut scope = Acquisition::new(bundle);
            scope.examined(baseline);
            let context = match prepared {
                Ok(mut brief) => {
                    if !brief.findings.is_empty() {
                        scope.complete = false;
                        brief.value["findings"] = json!(brief.findings);
                    }
                    if let Some(reading) = brief.reading.take() {
                        brief.reading = Some(passages.attribute(&mut scope, reading));
                    }
                    scope.finish(selection.clone(), Some(brief))
                }
                Err(error) => {
                    scope.complete = false;
                    scope.finish(
                        selection_finding(
                            &selection["selector"],
                            SelectionStatus::Unresolved,
                            &format!("{error:#}"),
                            &[],
                        ),
                        None,
                    )
                }
            };
            contexts.insert(identity.clone(), context);
        }
        Ok(contexts)
    }
}

/// The brief row for one prerequisite, taken from the readiness finding whose chain is exactly
/// `chain`: the dependent's own `depends-on` edge, or the `part-of` path to the declaring owner
/// followed by its edge.
fn prepared_prerequisite(
    graph: &PlanningGraph,
    record: &Value,
    target: ConceptIdentity,
    chain: &Value,
    assessment: &Value,
    findings: &mut Vec<Value>,
) -> Value {
    let fact = assessment["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|fact| fact["chain"] == *chain);
    let mut row = json!({"record": target});
    if let Some(planning_id) = graph
        .records
        .get(&target)
        .and_then(|record| record.planning_id.as_deref())
    {
        row["planning_id"] = json!(planning_id);
    }
    let Some(fact) = fact else {
        let reason = "Readiness did not establish the declared prerequisite outcome.";
        findings
            .push(json!({"code": "unresolved-prerequisite", "record": record, "reason": reason}));
        row["disposition"] = json!(Disposition::Unknown);
        row["reason"] = json!(reason);
        return row;
    };
    for field in ["disposition", "reason", "observations"] {
        if let Some(value) = fact.get(field) {
            row[field] = value.clone();
        }
    }
    // Preserve the standalone context wording for the ordinary Done case.
    if fact["recorded_state"] == "Done" && fact["disposition"] == "met" {
        row["reason"] = json!("The recorded prerequisite is Done.");
    }
    row
}

pub(crate) struct RetirementReferences {
    pub scope: Value,
    pub selection: Value,
    pub incoming: Vec<Value>,
    pub bundle_root: Option<String>,
}

pub(crate) fn read_retirement_references(
    cwd: &Path,
    bundle: &str,
    selector: &Value,
) -> Result<RetirementReferences> {
    let reader = Reader { cwd };
    let mut acquisition = Acquisition::new(bundle);
    let mut bundle_root = None;
    let mut incoming = Vec::new();
    let selection = match reader.select(bundle) {
        Ok(selected) => {
            bundle_root = Some(selected.root.clone());
            match selected.open(&reader).and_then(|baseline| {
                verify_planning_types(&reader, &baseline)?;
                let (selection, complete) = select_retirement_record(&reader, &baseline, selector)?;
                acquisition.examined(&baseline);
                if !complete {
                    acquisition.unavailable(bundle, "Record selection was incomplete.");
                }
                let references = if let Some(id) = selection["record"]["id"].as_str() {
                    match retirement_backlinks(&reader, &baseline, id) {
                        Ok((found, complete)) => {
                            if !complete {
                                acquisition.unavailable(
                                    bundle,
                                    "Native backlink or dependent-state evidence was incomplete.",
                                );
                            }
                            found
                        }
                        Err(error) => {
                            acquisition.unavailable(bundle, &format!("{error:#}"));
                            Vec::new()
                        }
                    }
                } else {
                    Vec::new()
                };
                baseline.verify(&reader)?;
                incoming = references;
                Ok(selection)
            }) {
                Ok(selection) => selection,
                Err(error) => {
                    let reason = format!("{error:#}");
                    acquisition.unavailable(bundle, &reason);
                    selection_finding(selector, SelectionStatus::Unresolved, &reason, &[])
                }
            }
        }
        Err(SelectionError::Unavailable(error)) => {
            let reason = format!("{error:#}");
            acquisition.unavailable(bundle, &reason);
            selection_finding(selector, SelectionStatus::Unresolved, &reason, &[])
        }
        Err(SelectionError::Execution(error)) => return Err(error),
    };
    Ok(RetirementReferences {
        scope: acquisition.scope(),
        selection,
        incoming,
        bundle_root,
    })
}

fn select_retirement_record(
    reader: &Reader<'_>,
    baseline: &Baseline,
    selector: &Value,
) -> Result<(Value, bool)> {
    let (records, complete) = if let Some(id) = selector["planning_id"].as_str() {
        search_planning_id(reader, baseline, id)?
    } else {
        let id = required_string(selector, "id")?;
        let record = baseline.project(reader, id, &["type", "planning_id"])?;
        (record.into_iter().collect(), true)
    };
    let bundle = &baseline.selection.bundle;
    let identities: Vec<_> = records
        .iter()
        .map(|record| identity(bundle, &record.id))
        .collect();
    let (status, reason) = match records.as_slice() {
        [_, _, ..] => (
            SelectionStatus::Ambiguous,
            "Multiple records use the requested Planning ID.",
        ),
        _ if !complete => (
            SelectionStatus::Unresolved,
            "Native selection coverage was incomplete.",
        ),
        [] => (
            SelectionStatus::NotFound,
            "The selector found no current Planning record.",
        ),
        [record]
            if matches!(
                record.string("type"),
                Some("WorkItem" | "Increment" | "Defect" | "Lesson")
            ) =>
        {
            let mut selection = json!({
                "selector": selector, "status": SelectionStatus::Resolved, "record": identities[0],
            });
            if matches!(record.string("type"), Some("WorkItem" | "Increment")) {
                let planning_id = record
                    .string("planning_id")
                    .context("Selected record has no usable Planning ID")?;
                selection["planning_id"] = json!(planning_id);
            }
            return Ok((selection, complete));
        }
        [_] => (
            SelectionStatus::WrongType,
            "The exact concept is outside the supported Planning record types.",
        ),
    };
    Ok((
        selection_finding(selector, status, reason, &identities),
        complete,
    ))
}

fn retirement_backlinks(
    reader: &Reader<'_>,
    baseline: &Baseline,
    id: &str,
) -> Result<(Vec<Value>, bool)> {
    let stream = baseline.run(
        reader,
        "backlinks",
        &["backlinks", id, "--details", "--full-scan"],
    )?;
    stream.require_success()?;
    let scope_complete = baseline.examined_scope(&stream)?;
    let bundle = &baseline.selection.bundle;
    let version = baseline.version_label();
    let mut incoming = Vec::new();
    let mut dependent_states = BTreeMap::new();
    let mut states_complete = true;
    for edge in stream.records("bundle-edge") {
        let source = required_string(&edge["source"], "id")?;
        for field in ["location", "status", "evidence"] {
            required_string(edge, field)?;
        }
        ensure!(
            valid_concept_id(source)
                && edge["source"]["bundle"] == *bundle
                && edge["source"]["version"] == version
                && edge["target"] == json!({"bundle": bundle, "id": id, "version": version}),
            "Native backlinks returned an unexpected endpoint or version"
        );
        let mut occurrence = json!({"edge": edge});
        if edge["relationship"].is_object() {
            let (state, complete) = dependent_states.entry(source).or_insert_with(
                || match baseline.project(reader, source, &["type", "planning_id", "state"]) {
                    Ok(Some(record)) => {
                        let mut observed = json!({"type": record.string("type")});
                        if let Some(id) = record.string("planning_id") {
                            observed["planning_id"] = json!(id);
                        }
                        match record.value("state") {
                            Some(Value::String(state)) if nonblank(state) => {
                                observed["state"] = json!(state)
                            }
                            None => {
                                observed["reason"] = json!("The dependent has no recorded state.")
                            }
                            Some(_) => {
                                observed["reason"] =
                                    json!("The dependent's recorded state is unusable.");
                                return (observed, false);
                            }
                        }
                        (observed, true)
                    }
                    Ok(None) => (
                        json!({"reason": "The dependent did not resolve by its returned path."}),
                        false,
                    ),
                    Err(error) => (json!({"reason": format!("{error:#}")}), false),
                },
            );
            occurrence["dependent"] = state.clone();
            states_complete &= *complete;
        }
        incoming.push(occurrence);
    }
    let summary = stream.one("relationship-query-summary")?;
    let complete = scope_complete
        && states_complete
        && summary["scan_complete"] == true
        && summary["delivery_complete"] == true
        && summary["unresolved_candidates"] == 0
        && summary["matched_occurrences"] == incoming.len()
        && summary["total_matches"] == incoming.len()
        && stream.end["outcome"] == "ok"
        && stream.complete("examination")
        && stream.complete("delivery");
    Ok((incoming, complete))
}

pub(crate) fn read_graph(
    cwd: &Path,
    bundle: &str,
    selectors: &[&Value],
) -> Result<GraphAcquisition> {
    let reader = Reader { cwd };
    let mut scope = Acquisition::new(bundle);
    let unavailable = |mut scope: Acquisition, code: GapCode, error: &anyhow::Error| {
        scope.unavailable(bundle, &format!("{code}: {error:#}"));
        GraphAcquisition {
            scope: scope.scope(),
            graph: PlanningGraph::default(),
            bundle_root: None,
        }
    };
    let selection = match reader.select(bundle) {
        Ok(selection) => selection,
        Err(SelectionError::Unavailable(error)) => {
            return Ok(unavailable(scope, GapCode::BundleUnavailable, &error));
        }
        Err(SelectionError::Execution(error)) => return Err(error),
    };
    let baseline = match selection.open(&reader) {
        Ok(baseline) => baseline,
        Err(error) => return Ok(unavailable(scope, GapCode::IncoherentSource, &error)),
    };
    let graph = verify_planning_types(&reader, &baseline)
        .map(|()| acquire_graph(&reader, &baseline, selectors, false));
    if let Err(error) = baseline.verify(&reader) {
        return Ok(unavailable(scope, GapCode::IncoherentSource, &error));
    }
    let graph = match graph {
        Ok(graph) => graph,
        Err(error) => return Ok(unavailable(scope, GapCode::BundleUnavailable, &error)),
    };
    scope.examined(&baseline);
    scope.complete = graph.population_complete && graph.edges_complete && graph.findings.is_empty();
    Ok(GraphAcquisition {
        scope: scope.scope(),
        graph,
        bundle_root: Some(baseline.selection.root.into()),
    })
}

fn acquire_graph(
    reader: &Reader<'_>,
    baseline: &Baseline,
    selectors: &[&Value],
    include_briefs: bool,
) -> PlanningGraph {
    let bundle = &baseline.selection.bundle;
    let mut graph = PlanningGraph::default();
    let mut fields = vec![
        "type",
        "planning_id",
        "state",
        "wave",
        "write_resources",
        "parent",
        "depends_on",
    ];
    if include_briefs {
        fields.extend(["specifications", "reading"]);
    }
    match search_planning(reader, baseline, &fields, None) {
        Ok((records, complete)) => {
            graph.population_complete = complete;
            graph.records_complete = complete;
            if !complete {
                record_graph_gap(
                    &mut graph.findings,
                    "incomplete-population",
                    "The Planning search did not establish complete matching and delivery.",
                );
            }
            for projection in records {
                graph.push_record(bundle, projection);
            }
        }
        Err(error) => record_graph_gap(
            &mut graph.findings,
            "population-unavailable",
            &format!("{error:#}"),
        ),
    }

    for selector in selectors {
        let Some(id) = selector["id"].as_str() else {
            continue;
        };
        let identity = ConceptIdentity::new(bundle, id);
        if graph.records.contains_key(&identity)
            || graph.exact_types.contains_key(&identity)
            || graph.exact_findings.contains_key(&identity)
        {
            continue;
        }
        match baseline.project(reader, id, &fields) {
            Ok(projected) => {
                let kind = projected.as_ref().and_then(|record| record.string("type"));
                match kind {
                    Some("WorkItem" | "Increment") if !graph.population_complete => {
                        graph.push_record(
                            bundle,
                            projected.expect("exact lookup supplied the type"),
                        );
                    }
                    Some("WorkItem" | "Increment") => {
                        graph.exact_findings.insert(
                            identity,
                            "Exact lookup did not agree with the complete Planning population."
                                .to_owned(),
                        );
                    }
                    None if projected.is_some() => {
                        graph.exact_findings.insert(
                            identity,
                            "Exact lookup returned no usable concept type.".to_owned(),
                        );
                    }
                    kind => {
                        graph.exact_types.insert(identity, kind.map(str::to_owned));
                    }
                }
            }
            Err(error) => {
                graph.exact_findings.insert(identity, format!("{error:#}"));
            }
        }
    }

    let result = read_native_edges(reader, baseline);
    if let Ok((_, complete)) = &result {
        graph.edges_complete = *complete;
    }
    let mut native = match result {
        Ok((edges, true)) => edges,
        Ok((edges, false)) => {
            record_graph_gap(
                &mut graph.findings,
                "incomplete-relationships",
                "Native graph examination or delivery was incomplete.",
            );
            edges
        }
        Err(error) => {
            record_graph_gap(
                &mut graph.findings,
                "relationships-unavailable",
                &format!("{error:#}"),
            );
            BTreeMap::new()
        }
    };
    // Check the authored fields as well as native relationship evidence. This preserves an
    // affected edge even when native graph delivery omitted it or the target was unresolved.
    for (from, record) in &graph.records {
        for (kind, to) in record
            .parent
            .iter()
            .map(|parent| (EdgeKind::PartOf, parent))
            .chain(
                record
                    .dependencies
                    .iter()
                    .map(|dependency| (EdgeKind::DependsOn, dependency)),
            )
        {
            let edge = PlanningEdge {
                from: from.clone(),
                kind,
                to: to.clone(),
            };
            let failure = match (native.remove(&edge), graph.records.get(to)) {
                (Some(Some(reason)), _) => Some(reason),
                (None, _) => {
                    Some("Native graph did not establish the recorded relationship.".to_owned())
                }
                (Some(None), None) => Some(
                    "The target is missing from the examined WorkItem and Increment records."
                        .to_owned(),
                ),
                (Some(None), Some(target))
                    if kind == EdgeKind::PartOf && target.kind != RecordType::Increment =>
                {
                    Some("The recorded parent is not an Increment.".to_owned())
                }
                (Some(None), Some(_)) => None,
            };
            if let Some(reason) = &failure {
                graph.findings.push(
                    json!({"code": "unresolved-relationship", "edge": edge, "reason": reason}),
                );
            } else if kind == EdgeKind::PartOf {
                graph
                    .members
                    .entry(to.clone())
                    .or_default()
                    .push(from.clone());
            }
            graph.edges.insert(edge, failure);
        }
    }
    for (edge, _) in native {
        if graph.records.contains_key(&edge.from) || graph.records.contains_key(&edge.to) {
            graph.findings.push(json!({
                "code":"unexpected-relationship", "edge":edge,
                "reason":"Native graph relationship does not agree with a projected Planning declaration."
            }));
            graph.edges_complete = false;
        }
    }
    for (record, reason) in &graph.exact_findings {
        graph
            .findings
            .push(json!({"code":"unavailable-exact-record", "record":record, "reason":reason}));
    }
    graph
}

impl PlanningGraph {
    fn push_record(&mut self, bundle: &str, projection: Projection) {
        let identity = ConceptIdentity::new(bundle, &projection.id);
        let kind = match projection.string("type") {
            Some("WorkItem") => RecordType::WorkItem,
            Some("Increment") => RecordType::Increment,
            _ => unreachable!("native search checked WorkItem and Increment projections"),
        };
        let planning_id = projection.string("planning_id").map(str::to_owned);
        if let Some(id) = &planning_id {
            self.issued
                .entry(id.clone())
                .or_default()
                .push(identity.clone());
        } else {
            self.population_complete = false;
        }
        let state = State::read(projection.string("state"));
        let wave = projection
            .value("wave")
            .and_then(Value::as_u64)
            .filter(|wave| *wave > 0);
        let write_resources: Option<Vec<_>> = projection
            .value("write_resources")
            .and_then(Value::as_array)
            .and_then(|items| {
                items
                    .iter()
                    .map(|value| {
                        value
                            .as_str()
                            .filter(|text| nonblank(text))
                            .map(str::to_owned)
                    })
                    .collect()
            });
        let parent = projection
            .string("parent")
            .filter(|id| valid_concept_id(id))
            .map(|id| ConceptIdentity::new(bundle, id));
        let invalid_parent = parent.is_none()
            && (projection.value("parent").is_some() || kind == RecordType::WorkItem);
        let mut dependencies = Vec::new();
        let mut invalid_dependency = false;
        if let Some(declared) = projection.value("depends_on") {
            match declared.as_array() {
                // WorkItems and Increments both declare prerequisites. An Increment's
                // prerequisites gate the start of every member under it.
                Some(values) => {
                    for value in values {
                        if let Some(id) = value.as_str().filter(|id| valid_concept_id(id)) {
                            let target = ConceptIdentity::new(bundle, id);
                            if !dependencies.contains(&target) {
                                dependencies.push(target);
                            }
                        } else {
                            invalid_dependency = true;
                        }
                    }
                }
                _ => invalid_dependency = true,
            }
        }
        for (invalid, field) in [
            (planning_id.is_none(), "planning_id"),
            (state.is_none(), "state"),
            (wave.is_none() && projection.value("wave").is_some(), "wave"),
            (
                write_resources.is_none() && projection.value("write_resources").is_some(),
                "write_resources",
            ),
            (invalid_parent, "parent"),
            (invalid_dependency, "depends_on"),
        ] {
            if invalid {
                self.findings.push(json!({
                    "code":"invalid-planning-field", "record":identity, "field":field,
                    "reason": format!("The stored {field} does not supply a usable Planning value.")
                }));
            }
        }
        self.records.insert(
            identity,
            PlanningRecord {
                kind,
                planning_id,
                state,
                wave,
                write_resources,
                parent,
                declares_parent: projection.value("parent").is_some(),
                dependencies,
                invalid_dependency,
                brief: projection
                    .fields
                    .contains_key("reading")
                    .then_some(projection),
            },
        );
    }
}

fn record_graph_gap(findings: &mut Vec<Value>, code: &str, reason: &str) {
    findings.push(json!({ "code": code, "reason": reason }));
}

fn read_native_edges(
    reader: &Reader<'_>,
    baseline: &Baseline,
) -> Result<(BTreeMap<PlanningEdge, Option<String>>, bool)> {
    let stream = baseline.run(
        reader,
        "graph",
        &["graph", "--kind", "part-of", "--kind", "depends-on"],
    )?;
    stream.require_success()?;
    let expected_scope = baseline.examined_scope(&stream)?;
    let version = baseline.version_label();
    let bundle = &baseline.selection.bundle;
    let decode_identity = |value: &Value| -> Result<ConceptIdentity> {
        let id = required_string(value, "id")?;
        ensure!(
            value["bundle"] == *bundle && value["version"] == version && valid_concept_id(id),
            "OKF graph returned an unexpected endpoint"
        );
        Ok(ConceptIdentity::new(bundle, id))
    };
    let mut edges = BTreeMap::new();
    let mut delivered = 0;
    for row in stream.records("bundle-edge") {
        delivered += 1;
        let relationship = &row["relationship"];
        let kind = match relationship["authored_kind"].as_str() {
            Some("part-of") if row["reference_rule"] == "parent" => EdgeKind::PartOf,
            Some("depends-on") if row["reference_rule"] == "depends_on" => EdgeKind::DependsOn,
            _ => bail!("OKF graph returned an unexpected Planning relationship"),
        };
        let from = decode_identity(&row["source"])?;
        let to = decode_identity(&row["target"])?;
        let canonical_resource = row["resource"]
            .as_str()
            .filter(|resource| valid_concept_id(resource));
        let reason = if relationship["source"] != from.id
            || relationship["target"] != to.id
            || relationship["status"] != row["status"]
            || canonical_resource.is_some_and(|resource| resource != to.id)
        {
            Some("Native graph returned inconsistent endpoint or status evidence for this relationship.".to_owned())
        } else {
            match row["status"].as_str() {
                Some("resolved") => None,
                Some(status) => Some(format!("Native relationship is unresolved ({status}).")),
                None => Some("Native graph did not identify the relationship status.".to_owned()),
            }
        };
        edges
            .entry(PlanningEdge { from, kind, to })
            .and_modify(|previous| {
                if *previous != reason {
                    *previous = Some(
                        "Native graph returned conflicting evidence for the same relationship."
                            .to_owned(),
                    );
                }
            })
            .or_insert(reason);
    }
    let summary = stream.one("relationship-query-summary")?;
    let complete = expected_scope
        && summary["scan_complete"] == true
        && summary["delivery_complete"] == true
        && summary["unresolved_candidates"] == 0
        && summary["matched_occurrences"] == delivered
        && summary["total_matches"] == delivered
        && stream.end["outcome"] == "ok"
        && stream.complete("examination")
        && stream.complete("delivery");
    Ok((edges, complete))
}

#[cfg(test)]
mod tests;
