use crate::git::git;
use crate::plan_exchange::{CompleteRequest, CompletionDisposition};
use crate::plan_publish::{
    GuardedWrite, WriteLabels, WriteOutcome, WriteStatus, code_span, finding, format_scope,
    record_finding, same_bundle_record_link, separate_block, write,
};
use crate::plan_read::{
    AncestryIssue, ConceptIdentity, EdgeKind, GraphAcquisition, PlanningGraph, PreparationRead,
    RecordSelection, RecordType, State,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs::File;
use std::path::{Component, Path, PathBuf};

fn check_ancestry(graph: &PlanningGraph, record: &ConceptIdentity) -> Option<Value> {
    let ancestry = graph.ancestry(record);
    for &owner in ancestry.owners() {
        if graph.records[owner].state != Some(State::Active) {
            return Some(record_finding(
                graph,
                owner,
                "owner-not-active",
                "The owning Increment must have a recorded Active state.",
            ));
        }
    }
    let reason = match ancestry.issue.as_ref()? {
        AncestryIssue::Undeclared => "The record has no usable current owner declaration.",
        AncestryIssue::Unestablished(_) | AncestryIssue::Cycle(_) => {
            "The current ownership chain is incomplete or cyclic."
        }
    };
    Some(record_finding(
        graph,
        ancestry.last(),
        "unresolved-owner",
        reason,
    ))
}

/// Checks the record's effective prerequisites: its own and those its owning Increments declare.
fn check_prerequisites(graph: &PlanningGraph, record: &ConceptIdentity, findings: &mut Vec<Value>) {
    let current = &graph.records[record];
    if current.invalid_dependency {
        findings.push(record_finding(
            graph,
            record,
            "unresolved-prerequisite",
            "The record has an unusable prerequisite declaration.",
        ));
    }
    for &owner in graph.ancestry(record).owners() {
        if graph.records[owner].invalid_dependency {
            let mut finding = record_finding(
                graph,
                owner,
                "unresolved-prerequisite",
                "An owning Increment has an unusable prerequisite declaration.",
            );
            finding["inherited_from"] = json!(owner);
            findings.push(finding);
        }
    }
    for prerequisite in graph.effective_prerequisites(record) {
        let (declarer, target) = (prerequisite.declared_by, prerequisite.target);
        let mut finding = if !graph.is_verified(declarer, EdgeKind::DependsOn, target) {
            json!({
                "code": "unresolved-prerequisite", "record": declarer, "prerequisite": target,
                "reason": "The recorded prerequisite could not be established.",
            })
        } else if graph.records[target].state != Some(State::Done) {
            record_finding(
                graph,
                target,
                "prerequisite-not-done",
                "The prerequisite has no recorded Done outcome.",
            )
        } else {
            continue;
        };
        if prerequisite.inherited() {
            finding["inherited_from"] = json!(declarer);
        }
        findings.push(finding);
    }
}

fn checkpoint(read: &PreparationRead<'_>, record: &ConceptIdentity) -> Result<Value> {
    let checkpoint = read
        .checkpoint(record)?
        .context("No checkpoint is declared")?;
    for field in ["outcome", "integration_check"] {
        ensure!(
            checkpoint[field]
                .as_str()
                .is_some_and(|value| !value.trim().is_empty()),
            "The declared checkpoint has no usable {field}"
        );
    }
    Ok(checkpoint)
}

// A fragment distinguishes observations in a shared report. Its meaning is checked by the caller.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
struct Evidence {
    source: EvidenceSource,
    fragment: String,
}

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
enum EvidenceSource {
    Record(ConceptIdentity),
    File(PathBuf),
}

/// Reads completion evidence in the selected Planning bundle and its owning repository, keeping
/// each Planning body it reads.
#[derive(Default)]
struct EvidenceReader {
    bundle: String,
    bundle_root: Option<PathBuf>,
    repo_root: Option<PathBuf>,
    bodies: BTreeMap<ConceptIdentity, String>,
}

impl EvidenceReader {
    fn new(bundle: &str, root: Option<PathBuf>) -> Self {
        Self {
            bundle: bundle.to_owned(),
            repo_root: root.as_deref().and_then(repository),
            bundle_root: root.and_then(|root| root.canonicalize().ok()),
            bodies: BTreeMap::new(),
        }
    }

    fn body(&mut self, read: &PreparationRead<'_>, record: &ConceptIdentity) -> Result<&str> {
        if !self.bodies.contains_key(record) {
            self.bodies.insert(record.clone(), read.body(record)?);
        }
        Ok(&self.bodies[record])
    }

    fn locator(&mut self, read: &PreparationRead<'_>, locator: &str) -> Result<Evidence> {
        let (path, fragment) = locator.split_once('#').unwrap_or((locator, ""));
        let source = if let Some(resource) = path.strip_prefix("okf://") {
            let (bundle, id) = resource
                .split_once('/')
                .context("Missing qualified concept path")?;
            ensure!(
                bundle == self.bundle,
                "Evidence must use the selected Planning bundle"
            );
            let id = id.strip_suffix(".md").unwrap_or(id);
            ensure!(relative_path(id), "Invalid Planning evidence concept path");
            let record = ConceptIdentity {
                bundle: bundle.to_owned(),
                id: format!("/{id}"),
            };
            self.body(read, &record)?;
            EvidenceSource::Record(record)
        } else {
            ensure!(
                relative_path(path),
                "Evidence must be a repository-relative file or a qualified Planning record"
            );
            let root = self
                .repo_root
                .as_ref()
                .context("Cannot establish the repository owning the Planning bundle")?;
            let file = root
                .join(path)
                .canonicalize()
                .context("Evidence file is unavailable")?;
            ensure!(
                file.starts_with(root) && file.is_file(),
                "Evidence must name a regular file inside the owning repository"
            );
            File::open(&file).context("Evidence file is unreadable")?;
            if let Some(record) = self.record_from_file(&file) {
                // Use the same identity when evidence names a member's Markdown file directly.
                EvidenceSource::Record(record)
            } else {
                EvidenceSource::File(file)
            }
        };
        Ok(Evidence {
            source,
            fragment: fragment.to_owned(),
        })
    }

    fn record_from_file(&self, file: &Path) -> Option<ConceptIdentity> {
        let path = file
            .strip_prefix(self.bundle_root.as_ref()?)
            .ok()?
            .to_str()?;
        let id = path.strip_suffix(".md")?;
        Some(ConceptIdentity {
            bundle: self.bundle.clone(),
            id: format!("/{id}"),
        })
    }
}

fn relative_path(path: &str) -> bool {
    !path.is_empty()
        && !path.contains(['\\', ':'])
        && Path::new(path)
            .components()
            .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
}

fn repository(bundle_root: &Path) -> Option<PathBuf> {
    let output = git(bundle_root, &["rev-parse", "--show-toplevel"]).ok()?;
    if !output.status.success() {
        return None;
    }
    let root = String::from_utf8(output.stdout).ok()?;
    Path::new(root.strip_suffix('\n')?).canonicalize().ok()
}

#[derive(Default)]
struct Completion {
    selected: Option<ConceptIdentity>,
    remaining: Option<Value>,
    dispositions: BTreeMap<ConceptIdentity, (String, Evidence)>,
    findings: Vec<Value>,
    evidence: EvidenceReader,
}

impl Completion {
    fn assess(
        &mut self,
        graph: &PlanningGraph,
        read: &PreparationRead<'_>,
        request: &CompleteRequest,
    ) -> Result<()> {
        if !graph.population_complete || !graph.edges_complete {
            self.findings.push(finding(
                "planning-incomplete",
                "Native OKF did not establish current Planning identities and relationships.",
            ));
        }
        let selection = graph.resolve(
            &request.record,
            &[RecordType::WorkItem, RecordType::Increment],
        );
        let RecordSelection::Resolved {
            record,
            planning_id,
            ..
        } = &selection
        else {
            self.findings.push(json!({"code":"unresolved-completion", "reason":selection.reason(), "selection":selection}));
            return Ok(());
        };
        self.selected = Some(record.clone());
        let current = &graph.records[record];
        if current.state != Some(State::Active) {
            self.findings.push(record_finding(graph, record, "inspect-existing-effect", "The record is not Active. Inspect its current outcome and evidence before reconciling completion."));
            return Ok(());
        }
        if graph.issued.get(planning_id).map_or(0, Vec::len) != 1 {
            self.findings.push(record_finding(
                graph,
                record,
                "ambiguous-planning-id",
                "The selected record's Planning ID is not unique.",
            ));
        }
        let ancestry_issue = check_ancestry(graph, record);
        let ancestry_verified = ancestry_issue.is_none();
        if let Some(issue) = ancestry_issue {
            self.findings.push(issue);
        }
        check_prerequisites(graph, record, &mut self.findings);
        let observed: Vec<_> = request
            .evidence
            .iter()
            .filter_map(|locator| self.locator(read, locator))
            .collect();
        if current.kind == RecordType::Increment {
            if let Err(error) = checkpoint(read, record) {
                self.findings.push(finding(
                    "checkpoint-unavailable",
                    format_args!("The Increment's combined checkpoint is unavailable: {error:#}"),
                ));
            }
            self.check_members(graph, read, record, &request.member_dispositions, &observed);
        } else {
            if !request.member_dispositions.is_empty() {
                self.findings.push(finding(
                    "dispositions-require-increment",
                    "Member dispositions apply only to an Increment completion.",
                ));
            }
            if let Some(owner) = current.parent.as_ref().filter(|_| ancestry_verified) {
                let mut remaining = json!({"record": owner, "planning_id": graph.records[owner].planning_id, "state": State::Active});
                match checkpoint(read, owner) {
                    Ok(checkpoint) => remaining["checkpoint"] = checkpoint,
                    Err(error) => {
                        remaining["reason"] = json!(format!(
                            "The owning Increment's checkpoint is unavailable: {error:#}"
                        ))
                    }
                }
                self.remaining = Some(remaining);
            }
        }
        Ok(())
    }

    fn locator(&mut self, read: &PreparationRead<'_>, locator: &str) -> Option<Evidence> {
        match self.evidence.locator(read, locator) {
            Ok(observed) => Some(observed),
            Err(error) => {
                self.findings.push(json!({"code":"evidence-unavailable", "evidence":locator, "reason":format!("{locator}: {error:#}")}));
                None
            }
        }
    }

    fn check_members(
        &mut self,
        graph: &PlanningGraph,
        read: &PreparationRead<'_>,
        record: &ConceptIdentity,
        supplied: &[CompletionDisposition],
        outcome_evidence: &[Evidence],
    ) {
        let members = graph
            .members
            .get(record)
            .map(Vec::as_slice)
            .unwrap_or_default();
        for edge in graph
            .edges
            .keys()
            .filter(|edge| edge.kind == EdgeKind::PartOf && edge.to == *record)
        {
            if !members.contains(&edge.from) {
                self.findings.push(record_finding(
                    graph,
                    &edge.from,
                    "unresolved-member",
                    "The Increment's declared membership could not be established.",
                ));
            }
        }
        let mut selected = BTreeSet::new();
        for disposition in supplied {
            let selection = graph.resolve(
                &disposition.record,
                &[RecordType::WorkItem, RecordType::Increment],
            );
            let Some(member) = selection.record().cloned() else {
                self.findings.push(json!({"code":"unresolved-member-disposition", "reason":selection.reason(), "selection":selection}));
                continue;
            };
            if !members.contains(&member) || !selected.insert(member.clone()) {
                self.findings.push(record_finding(
                    graph,
                    &member,
                    "invalid-member-disposition",
                    "Each disposition must select a distinct direct member of the Increment.",
                ));
                continue;
            }
            let locator = &disposition.evidence;
            if let Some(observed) = self.locator(read, locator) {
                self.dispositions
                    .insert(member, (locator.clone(), observed));
            }
        }
        for member in members {
            if self.dispositions.contains_key(member) {
                continue;
            }
            if graph.records[member].state != Some(State::Done) {
                self.findings.push(record_finding(graph, member, "member-outcome-pending", "The direct member needs a recorded Done outcome or an applicable authorized disposition."));
                continue;
            }
            match self.evidence.body(read, member) {
                Ok(body) if !body.trim().is_empty() => {}
                result => {
                    let reason = match result {
                        Ok(_) => "The direct member's recorded body is empty.".to_owned(),
                        Err(error) => format!("The direct member's body is unavailable: {error:#}"),
                    };
                    self.findings.push(record_finding(
                        graph,
                        member,
                        "member-outcome-unavailable",
                        &reason,
                    ));
                }
            }
        }
        if !outcome_evidence.is_empty()
            && !outcome_evidence.iter().any(|item| {
                !matches!(&item.source, EvidenceSource::Record(record) if members.contains(record))
                    && !self
                        .dispositions
                        .values()
                        .any(|(_, disposition)| disposition == item)
            })
        {
            self.findings.push(finding("separate-checkpoint-evidence-required", "Supply evidence of the Increment's combined checkpoint beyond member records and disposition evidence."));
        }
    }

    fn document(&mut self, read: &PreparationRead<'_>, request: &CompleteRequest) -> Result<Value> {
        let record = self
            .selected
            .as_ref()
            .context("No record selected for completion")?;
        let mut body = self.evidence.body(read, record)?.to_owned();
        separate_block(&mut body);
        body.push_str("## Observed completion\n\n");
        body.push_str(&request.outcome);
        separate_block(&mut body);
        body.push_str("Evidence\n\n");
        for locator in &request.evidence {
            writeln!(body, "- {}", code_span(locator))?;
        }
        if !self.dispositions.is_empty() {
            body.push_str("\nMember dispositions\n\n");
            for (member, (locator, _)) in &self.dispositions {
                writeln!(
                    body,
                    "- {} · {}",
                    same_bundle_record_link(record, member),
                    code_span(locator)
                )?;
            }
        }
        Ok(json!({"version":1, "operations":[{
            "op":"edit", "concept":record.id,
            "patch":[{"op":"replace", "path":"/state", "value":State::Done}], "body":body,
        }]}))
    }

    fn report(
        self,
        scope: Value,
        graph: &PlanningGraph,
        status: WriteStatus,
        base: Option<String>,
    ) -> Value {
        let records: Vec<_> = self.selected.into_iter().map(|record| {
            let current = &graph.records[&record];
            let before = current.state;
            let after = if status == WriteStatus::Rejected { before } else { Some(State::Done) };
            json!({"record": record, "planning_id": current.planning_id, "before": before, "after": after})
        }).collect();
        let mut result =
            json!({"status":status.as_str(), "records":records, "findings":self.findings});
        if let Some(base) = base {
            result["base"] = json!(base);
        }
        if let Some(remaining) = self.remaining {
            result["remaining"] = remaining;
        }
        json!({"operation":"complete", "scope":scope, "result":result})
    }
}

struct Complete<'a> {
    request: &'a CompleteRequest,
    completion: Completion,
}

impl GuardedWrite for Complete<'_> {
    const LABELS: WriteLabels = WriteLabels {
        command: "plan complete",
        invalid_base: "Invalid plan complete base",
        changed_scope: "The required reference-validation scope changed since preview.",
        changed_base: "The guarded baseline changed since preview.",
    };

    fn selectors(&self) -> Vec<&Value> {
        std::iter::once(&self.request.record)
            .chain(
                self.request
                    .member_dispositions
                    .iter()
                    .map(|disposition| &disposition.record),
            )
            .collect()
    }

    fn assess(&mut self, read: &PreparationRead<'_>, acquired: &GraphAcquisition) -> Result<()> {
        self.completion.evidence =
            EvidenceReader::new(&self.request.bundle, acquired.bundle_root.clone());
        self.completion.assess(&acquired.graph, read, self.request)
    }

    fn findings(&mut self) -> &mut Vec<Value> {
        &mut self.completion.findings
    }

    fn document(&mut self, read: &PreparationRead<'_>) -> Result<Option<Value>> {
        self.completion.document(read, self.request).map(Some)
    }

    fn discard(&mut self) {
        self.completion = Completion::default();
    }

    fn report(
        self,
        scope: Value,
        graph: &PlanningGraph,
        status: WriteStatus,
        base: Option<String>,
    ) -> Value {
        self.completion.report(scope, graph, status, base)
    }
}

pub(crate) fn assess(cwd: &Path, request: &CompleteRequest, dry_run: bool) -> Result<WriteOutcome> {
    let complete = Complete {
        request,
        completion: Completion::default(),
    };
    write(
        cwd,
        &request.bundle,
        request.base.as_deref(),
        dry_run,
        complete,
    )
}

pub(crate) fn format_complete(report: &Value) -> Result<String> {
    let result = &report["result"];
    let mut text = format!(
        "Plan complete · {}\n",
        result["status"].as_str().context("completion status")?
    );
    format_scope(&mut text, &report["scope"], false)?;
    for row in result["records"].as_array().context("completion records")? {
        write!(text, "  ")?;
        format_record(&mut text, row)?;
        writeln!(
            text,
            " · {} → {}",
            row["before"].as_str().unwrap_or("unknown"),
            row["after"].as_str().unwrap_or("unknown")
        )?;
    }
    for row in result["findings"]
        .as_array()
        .context("completion findings")?
    {
        writeln!(
            text,
            "  {} · {}",
            row["code"].as_str().context("completion finding code")?,
            row["reason"]
                .as_str()
                .context("completion finding reason")?
        )?;
        if row.get("record").is_some() {
            write!(text, "    ")?;
            format_record(&mut text, row)?;
            if let Some(state) = row["state"].as_str() {
                write!(text, " · {state}")?;
            }
            text.push('\n');
        } else if let Some(selector) = row["selection"].get("selector") {
            writeln!(
                text,
                "    {}:{}",
                selector["bundle"]
                    .as_str()
                    .context("completion selector bundle")?,
                selector["id"]
                    .as_str()
                    .or_else(|| selector["planning_id"].as_str())
                    .context("completion selector identity")?
            )?;
        }
        if let Some(prerequisite) = row.get("prerequisite") {
            writeln!(
                text,
                "    Prerequisite {}:{}",
                prerequisite["bundle"]
                    .as_str()
                    .context("completion prerequisite bundle")?,
                prerequisite["id"]
                    .as_str()
                    .context("completion prerequisite identity")?
            )?;
        }
        if let Some(owner) = row.get("inherited_from") {
            writeln!(
                text,
                "    Inherited from {}:{}",
                owner["bundle"]
                    .as_str()
                    .context("completion owner bundle")?,
                owner["id"].as_str().context("completion owner identity")?
            )?;
        }
    }
    if let Some(remaining) = result.get("remaining") {
        write!(text, "  Remaining checkpoint · ")?;
        format_record(&mut text, remaining)?;
        writeln!(text, " · Active")?;
        if let Some(reason) = remaining["reason"].as_str() {
            writeln!(text, "    {reason}")?;
        } else {
            writeln!(
                text,
                "    Outcome: {}\n    Integration check: {}",
                remaining["checkpoint"]["outcome"]
                    .as_str()
                    .context("checkpoint outcome")?,
                remaining["checkpoint"]["integration_check"]
                    .as_str()
                    .context("checkpoint check")?
            )?;
        }
    }
    if let Some(base) = result["base"].as_str() {
        writeln!(text, "Base {base}")?;
    }
    Ok(text)
}

fn format_record(text: &mut String, row: &Value) -> Result<()> {
    write!(
        text,
        "{}:{}",
        row["record"]["bundle"]
            .as_str()
            .context("completion record bundle")?,
        row["record"]["id"]
            .as_str()
            .context("completion record path")?
    )?;
    if let Some(id) = row["planning_id"].as_str() {
        write!(text, " · {id}")?;
    }
    Ok(())
}
