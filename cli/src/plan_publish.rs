use crate::UsageError;
use crate::plan_exchange::valid_bundle_id;
use crate::plan_read::{
    ChangedBaseline, ConceptIdentity, GraphAcquisition, PendingRecovery, PlanningGraph,
    PreparationRead, Stream,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt::{self, Write};
use std::path::Path;

/// The result of a guarded Planning write, as its report states it.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum WriteStatus {
    Preview,
    Committed,
    Rejected,
    AlreadyRecorded,
}

impl WriteStatus {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Preview => "preview",
            Self::Committed => "committed",
            Self::Rejected => "rejected",
            Self::AlreadyRecorded => "already-recorded",
        }
    }
}

/// A guarded write's report and the status it states.
pub(crate) struct WriteOutcome {
    pub status: WriteStatus,
    pub report: Value,
}

/// The wording one guarded write uses for the shared steps.
pub(crate) struct WriteLabels {
    /// The command as messages name it, such as `plan start`.
    pub command: &'static str,
    /// The usage error for a supplied base that cannot be decoded for the selected bundle.
    pub invalid_base: &'static str,
    /// The finding reason when the recorded reference-validation scope differs from the base.
    pub changed_scope: &'static str,
    /// The finding reason when the guarded baseline differs from the supplied base.
    pub changed_base: &'static str,
}

/// One Planning write that `write` publishes under a native guard. `write` decodes the supplied
/// base, opens the writable Planning source, establishes the guarded reference-validation scope
/// and acquires the graph. It then lets the operation assess and build its change, re-verifies
/// the guard and publishes the change with `changeset plan` and, unless previewing,
/// `changeset apply`.
pub(crate) trait GuardedWrite {
    const LABELS: WriteLabels;

    /// Whether a supplied base must carry the reference-validation scope the bundle currently
    /// records. An operation that proposes new references compares the whole base instead.
    const BASE_FIXES_SCOPE: bool = true;

    /// Whether a rejection for an unavailable reference-validation source re-verifies the
    /// Planning baseline and reports the sources that were examined.
    const REPORT_EXAMINED_SOURCES: bool = false;

    /// Check the inputs an apply requires before any native read.
    fn require_apply_inputs(&self, dry_run: bool, base: Option<&str>) -> Result<()> {
        ensure!(
            dry_run || base.is_some(),
            "{} apply requires a checked write base",
            Self::LABELS.command
        );
        Ok(())
    }

    /// Bundles the requested change adds to the native reference-validation scope.
    fn proposed_bundles(&self) -> Vec<String> {
        Vec::new()
    }

    /// The selectors the graph acquisition must resolve exactly.
    fn selectors(&self) -> Vec<&Value>;

    /// Assess what the graph alone establishes, before the validation scope is checked.
    fn assess_graph(&mut self, _graph: &PlanningGraph) -> Result<()> {
        Ok(())
    }

    /// Assess the change once the guarded base is established.
    fn assess(&mut self, _read: &PreparationRead<'_>, _acquired: &GraphAcquisition) -> Result<()> {
        Ok(())
    }

    fn findings(&mut self) -> &mut Vec<Value>;

    /// Whether the requested change is already recorded as requested.
    fn already_recorded(&self) -> bool {
        false
    }

    /// The native change document, once the assessment has no findings.
    fn document(&mut self, read: &PreparationRead<'_>) -> Result<Option<Value>>;

    /// Drop the assessment after the baseline changed during acquisition.
    fn discard(&mut self);

    fn report(
        self,
        scope: Value,
        graph: &PlanningGraph,
        status: WriteStatus,
        base: Option<String>,
    ) -> Value;
}

/// Run one guarded write against `bundle`. `base` is the encoded base a preview returned; an
/// apply requires it.
pub(crate) fn write<W: GuardedWrite>(
    cwd: &Path,
    bundle: &str,
    base: Option<&str>,
    dry_run: bool,
    mut operation: W,
) -> Result<WriteOutcome> {
    let labels = W::LABELS;
    operation.require_apply_inputs(dry_run, base)?;
    let supplied = base
        .map(|base| Base::decode(base, bundle).context(UsageError(labels.invalid_base)))
        .transpose()?;
    let read = match PreparationRead::open_for_write(cwd, bundle)? {
        Ok(read) => read,
        Err(error) if error.is::<PendingRecovery>() => return Err(error),
        Err(error) => {
            let reason = format!("{error:#}");
            let GraphAcquisition { scope, graph, .. } =
                GraphAcquisition::unavailable(bundle, &reason);
            operation
                .findings()
                .push(finding("planning-unavailable", &reason));
            return Ok(rejected(operation, scope, &graph));
        }
    };
    let proposed = operation.proposed_bundles();
    let bundles = read.validation_bundles_with(&proposed)?;
    let expected_scope = match &supplied {
        Some(base) if W::BASE_FIXES_SCOPE => &base.validation_bundles,
        _ => &bundles,
    };
    let guard = if expected_scope == &bundles {
        match read.open_guard(expected_scope) {
            Err(error) if error.is::<PendingRecovery>() => return Err(error),
            outcome => Some(outcome),
        }
    } else {
        None
    };
    let mut acquired = read.graph(&operation.selectors());
    operation.assess_graph(&acquired.graph)?;
    acquired.scope["requested"]
        .as_array_mut()
        .context("requested scope")?
        .extend(
            expected_scope
                .iter()
                .map(|target| json!({"bundle": target})),
        );
    let Some(guard) = guard else {
        read.verify()?;
        acquired.scope["complete"] = json!(false);
        operation
            .findings()
            .push(finding("changed-baseline", labels.changed_scope));
        return Ok(rejected(operation, acquired.scope, &acquired.graph));
    };
    // Establish each native source attribution between the scoped baseline observations.
    let sources = read.validation_sources(expected_scope)?;
    if !sources.unavailable.is_empty() {
        if W::REPORT_EXAMINED_SOURCES {
            read.verify()?;
            examined(&mut acquired.scope)?.extend(sources.examined);
        }
        acquired.scope["complete"] = json!(false);
        acquired.scope["unavailable"] = json!(sources.unavailable);
        operation.findings().push(finding(
            "validation-scope-unavailable",
            "Native OKF could not establish a required reference-validation source.",
        ));
        return Ok(rejected(operation, acquired.scope, &acquired.graph));
    }
    let current = Base::new(bundle, bundles, guard?);
    let base = supplied.as_ref().unwrap_or(&current);
    operation.assess(&read, &acquired)?;
    let settled = operation.already_recorded();
    let document = if settled {
        None
    } else {
        if base != &current {
            operation
                .findings()
                .push(finding("changed-baseline", labels.changed_base));
        }
        if operation.findings().is_empty() {
            operation.document(&read)?
        } else {
            None
        }
    };
    if let Err(error) = read.verify_guard_with(
        &proposed,
        &current.validation_bundles,
        &current.native_guard,
    ) {
        if !error.is::<ChangedBaseline>() {
            return Err(error);
        }
        acquired.scope["complete"] = json!(false);
        operation.discard();
        operation
            .findings()
            .push(finding("changed-baseline", format_args!("{error:#}")));
        return Ok(rejected(operation, acquired.scope, &acquired.graph));
    }
    examined(&mut acquired.scope)?.extend(sources.examined);
    let (status, preview_base) = if settled {
        (WriteStatus::AlreadyRecorded, None)
    } else {
        match document {
            Some(document) => match publish(&read, base, &document, dry_run)? {
                Publication::Preview => (WriteStatus::Preview, Some(base.encode()?)),
                Publication::Committed => (WriteStatus::Committed, None),
                Publication::Rejected { code, reason } => {
                    operation.findings().push(finding(code, reason));
                    (WriteStatus::Rejected, None)
                }
            },
            None => (WriteStatus::Rejected, None),
        }
    };
    Ok(WriteOutcome {
        status,
        report: operation.report(acquired.scope, &acquired.graph, status, preview_base),
    })
}

fn rejected<W: GuardedWrite>(operation: W, scope: Value, graph: &PlanningGraph) -> WriteOutcome {
    WriteOutcome {
        status: WriteStatus::Rejected,
        report: operation.report(scope, graph, WriteStatus::Rejected, None),
    }
}

fn examined(scope: &mut Value) -> Result<&mut Vec<Value>> {
    scope["examined"].as_array_mut().context("examined scope")
}

/// A report finding without a record.
pub(crate) fn finding(code: &str, reason: impl fmt::Display) -> Value {
    json!({"code": code, "reason": reason.to_string()})
}

/// A report finding about a current record of `graph`, with its Planning ID and state.
pub(crate) fn record_finding(
    graph: &PlanningGraph,
    record: &ConceptIdentity,
    code: &str,
    reason: &str,
) -> Value {
    let current = graph.records.get(record);
    json!({
        "code": code, "reason": reason, "record": record,
        "planning_id": current.and_then(|current| current.planning_id.as_deref()),
        "state": current.and_then(|current| current.state),
    })
}

/// Write the scope section of a write report. `evidence` also shows an entry's evidence text.
pub(crate) fn format_scope(text: &mut String, scope: &Value, evidence: bool) -> Result<()> {
    writeln!(
        text,
        "Scope · {}",
        if scope["complete"] == true {
            "complete"
        } else {
            "incomplete"
        }
    )?;
    for field in ["requested", "examined", "unavailable"] {
        for entry in scope[field].as_array().context("report scope")? {
            let bundle = entry["bundle"].as_str().context("report scope bundle")?;
            write!(text, "  {field} {bundle}")?;
            if entry["working_tree"] == true {
                write!(text, " · working tree")?;
            } else if let Some(revision) = entry["revision"].as_str() {
                write!(text, " · Git revision {revision}")?;
            } else if let Some(detail) = entry["evidence"]
                .as_str()
                .filter(|_| evidence)
                .or_else(|| entry["reason"].as_str())
            {
                write!(text, " · {detail}")?;
            }
            text.push('\n');
        }
    }
    Ok(())
}

/// A Markdown code span that contains `value` verbatim.
pub(crate) fn code_span(value: &str) -> String {
    let mut fence = String::from("`");
    while value.contains(&fence) {
        fence.push('`');
    }
    format!("{fence} {value} {fence}")
}

/// Link to a record from the body of another record in the selected Planning bundle. Start and
/// Complete resolve both records in that bundle's graph. Native OKF treats scheme-qualified
/// self-links as out of scope in a standalone bundle.
pub(crate) fn same_bundle_record_link(
    source: &ConceptIdentity,
    target: &ConceptIdentity,
) -> String {
    debug_assert_eq!(source.bundle, target.bundle);
    // Native links read query and fragment delimiters structurally and do not decode percent escapes.
    // Keep the exact path usable as a selector in the same bundle when a link cannot represent it.
    if target.id.contains(['?', '#']) {
        return code_span(&target.id);
    }

    let (source_directory, _) = source.id.rsplit_once('/').expect("absolute concept path");
    let (target_directory, name) = target.id.rsplit_once('/').expect("absolute concept path");
    let [source_segments, target_segments] =
        [source_directory, target_directory].map(|directory| {
            directory
                .split('/')
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
        });
    let common = source_segments
        .iter()
        .zip(&target_segments)
        .take_while(|(source, target)| source == target)
        .count();

    let mut destination = "../".repeat(source_segments.len() - common);
    for part in &target_segments[common..] {
        destination.push_str(part);
        destination.push('/');
    }
    destination.push_str(name);
    destination.push_str(".md");
    if destination
        .split('/')
        .next()
        .is_some_and(|part| part.contains(':'))
    {
        destination.insert_str(0, "./");
    }
    let label = escape_markdown(name, r"\[]<>*&_`");
    if destination
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"/-._".contains(&byte))
    {
        format!("[{label}]({destination})")
    } else {
        let destination = escape_markdown(&destination, r"\<>&");
        format!("[{label}](<{destination}>)")
    }
}

fn escape_markdown(text: &str, specials: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if specials.contains(character) {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

/// End a nonempty Markdown body with a blank line before the next block.
pub(crate) fn separate_block(body: &mut String) {
    if !body.is_empty() && !body.ends_with('\n') {
        body.push('\n');
    }
    if !body.is_empty() && !body.ends_with("\n\n") {
        body.push('\n');
    }
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Base {
    version: u8,
    planning_bundle: String,
    pub(crate) validation_bundles: Vec<String>,
    pub(crate) native_guard: String,
}

impl Base {
    pub(crate) fn new(bundle: &str, validation_bundles: Vec<String>, native_guard: String) -> Self {
        Self {
            version: 1,
            planning_bundle: bundle.to_owned(),
            validation_bundles,
            native_guard,
        }
    }

    pub(crate) fn decode(encoded: &str, bundle: &str) -> Result<Self> {
        let base: Self = serde_json::from_str(encoded).context("Invalid Planning write base")?;
        ensure!(base.version == 1, "Unsupported Planning write base version");
        ensure!(
            base.planning_bundle == bundle,
            "Write base selects a different Planning bundle"
        );
        ensure!(
            base.native_guard.len() == 64
                && base
                    .native_guard
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
            "Invalid native guard in Planning write base"
        );
        ensure!(
            base.validation_bundles
                .iter()
                .all(|id| { id != bundle && valid_bundle_id(id) })
                && base
                    .validation_bundles
                    .windows(2)
                    .all(|pair| pair[0] < pair[1]),
            "Invalid reference-validation scope in Planning write base"
        );
        Ok(base)
    }

    pub(crate) fn encode(&self) -> Result<String> {
        serde_json::to_string(self).context("Encode Planning write base")
    }
}

pub(crate) enum Publication {
    Preview,
    Committed,
    Rejected { code: &'static str, reason: String },
}

pub(crate) fn publish(
    reader: &PreparationRead<'_>,
    base: &Base,
    document: &Value,
    dry_run: bool,
) -> Result<Publication> {
    let document = serde_json::to_vec(document).context("Encode native change document")?;
    let scope: Vec<_> = base
        .validation_bundles
        .iter()
        .map(|bundle| format!("--scope-bundle={bundle}"))
        .collect();
    let run = |verb: &str| {
        let mut args = vec![
            "changeset",
            verb,
            "--require-ontology-gate",
            "--expect",
            &base.native_guard,
            "--from",
            "-",
        ];
        args.extend(scope.iter().map(String::as_str));
        reader.run_changeset(&format!("changeset {verb}"), &args, &document)
    };
    let preview = run("plan")?;
    preview.require_no_pending_recovery()?;
    if let Some(rejected) = rejection(&preview) {
        return Ok(rejected);
    }
    let planned = verify_completion(&preview, base, false)?;
    if dry_run {
        return Ok(Publication::Preview);
    }

    let apply = || {
        let stream = run("apply")?;
        stream.require_no_pending_recovery()?;
        if let Some(rejected) = rejection(&stream) {
            return Ok(rejected);
        }
        let applied = verify_completion(&stream, base, true)?;
        ensure!(
            planned == applied,
            "Native preview and publication report different changes"
        );
        Ok(Publication::Committed)
    };
    apply().with_context(|| {
        format!(
            "Publication for {} is unresolved. Inspect the native transaction, run native OKF recovery if pending, and reconcile current records before retrying",
            base.planning_bundle
        )
    })
}

fn rejection(stream: &Stream) -> Option<Publication> {
    if stream.end["publication"] != "not-published"
        || stream.end["outcome"] != "failed"
        || !stream.complete("delivery")
        || stream.records("changeset-summary").next().is_some()
    {
        return None;
    }
    let code = match stream.end["reasons"].as_array()?.as_slice() {
        [reason] if reason == "baseline-conflict" => "changed-baseline",
        [reason]
            if reason == "usage-error"
                || reason == "write-gate-rejected"
                || reason == "write-gate-incomplete" =>
        {
            "native-precondition"
        }
        _ => return None,
    };
    Some(Publication::Rejected {
        code,
        reason: stream.diagnostic.clone(),
    })
}

fn verify_completion(stream: &Stream, base: &Base, applied: bool) -> Result<Vec<Value>> {
    stream.require_complete()?;
    let publication = if applied {
        "committed"
    } else {
        "not-published"
    };
    ensure!(
        stream.end["publication"] == publication
            && stream.end["completeness"]["consistency"] == "guarded-baseline",
        "Native changeset did not establish {publication} under a guarded baseline"
    );
    let summary = stream.one("changeset-summary")?;
    let changes: Vec<_> = stream.records("changeset-file").cloned().collect();
    ensure!(
        summary["base_digest"] == base.native_guard
            && summary["applied"] == applied
            && summary["publication"] == "journaled-per-file"
            && summary["files"].as_u64() == Some(changes.len() as u64)
            && !changes.is_empty(),
        "Native changeset summary did not identify the expected guarded change"
    );
    if !base.validation_bundles.is_empty() {
        let bundles = json!(
            std::iter::once(&base.planning_bundle)
                .chain(&base.validation_bundles)
                .collect::<Vec<_>>()
        );
        ensure!(
            summary["scope"]["requested"] == bundles
                && summary["scope"]["examined"] == bundles
                && summary["scope"]["unavailable"] == json!([]),
            "Native changeset did not establish the expected reference-validation scope"
        );
    }
    Ok(changes)
}
