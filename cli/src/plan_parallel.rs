use crate::git::git;
use crate::plan_available::compile_available;
use crate::plan_check::{Overlap, OverlapStatus, WriteComparison};
use crate::plan_exchange::{
    Assignment, CandidateObservation, ExecutionInput, Hold, ParallelRequest, ScopeSettlement,
};
use crate::plan_read::{ConceptIdentity, PlanningGraph, RecordType, read_graph};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};

const BATCH_BASIS: &str = concat!(
    "Primary and alternative batches are separate choices for the same free slots. ",
    "Batch order and wave numbers establish no start precedence. ",
    "For declared write overlaps, confirm the actual writes, where they occur and ",
    "whether they overlap in time before handoff."
);

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Status {
    Ready,
    Unknown,
    Blocked,
}

#[derive(Serialize)]
pub(crate) struct Finding {
    code: &'static str,
    pub status: Status,
    reason: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    evidence: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<Value>,
}

impl Finding {
    pub(crate) fn new(code: &'static str, status: Status, reason: impl Into<String>) -> Self {
        Self {
            code,
            status,
            reason: reason.into(),
            evidence: Vec::new(),
            detail: None,
        }
    }

    /// The serialized finding, moving its detail instead of copying it.
    pub(crate) fn into_value(self) -> Value {
        let mut value = json!({"code": self.code, "status": self.status, "reason": self.reason});
        if !self.evidence.is_empty() {
            value["evidence"] = json!(self.evidence);
        }
        if let Some(detail) = self.detail {
            value["detail"] = detail;
        }
        value
    }
}

pub(crate) struct Candidate {
    pub work_item: ConceptIdentity,
    pub planning_id: String,
    pub status: Status,
    pub findings: Vec<Finding>,
    pub resources: Option<Vec<String>>,
    wave: Option<u64>,
    parent: Option<ConceptIdentity>,
    conditional: bool,
}

pub(crate) fn assess(cwd: &Path, request: &ParallelRequest) -> Result<Value> {
    let requested = request.requested_scope()?;
    let bundle = request.bundle.as_str();
    let builders = request.builders.get();
    let alternatives = request.alternatives;
    let increment = request
        .increment
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .context("cannot encode the increment selector")?;
    let dispositions = request
        .prerequisite_dispositions
        .iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .context("cannot encode the prerequisite dispositions")?;
    let execution = request.execution.as_ref();
    let candidate_selectors = observation_selectors(execution)?;
    let selectors: Vec<_> = increment
        .iter()
        .chain(
            dispositions
                .iter()
                .flat_map(|row| [&row["dependent"], &row["prerequisite"]]),
        )
        .chain(candidate_selectors.iter())
        .collect();
    let acquired = read_graph(cwd, bundle, &selectors)?;
    let graph = acquired.graph;
    let mut available =
        compile_available(&graph, acquired.scope, increment.as_ref(), &dispositions)?;
    let mut scope = available["scope"].take();
    let namespace =
        comparison_namespace(cwd, &requested, acquired.bundle_root.as_deref(), &mut scope)?;
    let comparison = WriteComparison::new(namespace.as_deref(), &request.resource_kinds);
    let (execution_evidence, evidence_findings) = ExecutionEvidence::resolve(&graph, execution)?;
    let inconsistent = InconsistentPrerequisites::index(&graph);
    let Value::Array(work_items) = available["result"]["work_items"].take() else {
        anyhow::bail!("assessed WorkItems");
    };
    let mut candidates = Vec::new();
    for row in work_items {
        candidates.push(assess_indexed_candidate(
            &graph,
            &inconsistent,
            row,
            &execution_evidence,
            &comparison,
            namespace.is_some(),
        )?);
    }

    let mut pairs = PairComparisons {
        candidates: &candidates,
        comparison: &comparison,
        cached: BTreeMap::new(),
    };
    let confirmed = pairs.groups(builders, alternatives, false);
    let conditional = pairs.groups(builders, alternatives, true);
    let batch = confirmed.first().map_or(&[][..], Vec::as_slice);
    let omissions = (0..candidates.len())
        .map(|index| {
            let primary = pairs.omission(index, batch, false);
            let conditional = conditional
                .first()
                .and_then(|batch| pairs.omission(index, batch, true));
            (primary, conditional)
        })
        .collect::<Vec<_>>();
    let mut result = json!({
        "basis": BATCH_BASIS,
        "comparison_repository": namespace.as_ref().map(|path| path.display().to_string()),
        "builders": builders,
        "batch": batch_identities(&candidates, batch),
        "alternatives": group_identities(&candidates, confirmed.get(1..).unwrap_or_default()),
    });
    if let Some((batch, alternatives)) = conditional.split_first() {
        result["conditional_batch"] = json!(batch_identities(&candidates, batch));
        result["conditional_alternatives"] = json!(group_identities(&candidates, alternatives));
    }
    // Move each candidate's findings, including its prerequisite row, into the report.
    result["candidates"] = candidates
        .into_iter()
        .zip(omissions)
        .map(|(candidate, (primary, conditional))| candidate_row(candidate, primary, conditional))
        .collect();
    if let Some(selection) = available["result"].get_mut("selection") {
        result["selection"] = selection.take();
    }
    let mut findings = match available["result"]["findings"].take() {
        Value::Array(findings) => findings,
        _ => Vec::new(),
    };
    findings.extend(evidence_findings);
    if !findings.is_empty() {
        result["findings"] = Value::Array(findings);
    }
    let mut report = json!({"operation": "parallel-work"});
    report["scope"] = scope;
    report["result"] = result;
    Ok(report)
}

pub(crate) fn observation_selectors(execution: Option<&ExecutionInput>) -> Result<Vec<Value>> {
    execution
        .into_iter()
        .flat_map(ExecutionInput::candidates)
        .map(CandidateObservation::selector)
        .collect()
}

pub(crate) fn comparison_namespace(
    cwd: &Path,
    requested: &[Value],
    bundle_root: Option<&Path>,
    scope: &mut Value,
) -> Result<Option<PathBuf>> {
    let Some(path) = requested
        .iter()
        .find_map(|entry| entry["repository"].as_str())
    else {
        return Ok(bundle_root.and_then(owning_repository));
    };
    let namespace: PathBuf = cwd.join(path).components().collect();
    scope["requested"] = json!(requested);
    scope["examined"]
        .as_array_mut()
        .context("examined scope")?
        .push(json!({
            "repository": path,
            "namespace": namespace.display().to_string(),
            "evidence": "Caller-supplied repository context for write comparisons.",
        }));
    Ok(Some(namespace))
}

fn owning_repository(bundle_root: &Path) -> Option<PathBuf> {
    let output = git(bundle_root, &["rev-parse", "--show-toplevel"]).ok()?;
    if !output.status.success() {
        return None;
    }
    let root = String::from_utf8(output.stdout).ok()?;
    let path = PathBuf::from(root.strip_suffix('\n')?);
    path.is_absolute().then_some(path)
}

/// Graph findings that report a recorded prerequisite the native relationships contradict,
/// grouped by the WorkItem or Increment the relationship starts from.
pub(crate) struct InconsistentPrerequisites<'a>(BTreeMap<String, Vec<&'a Value>>);

impl<'a> InconsistentPrerequisites<'a> {
    pub(crate) fn index(graph: &'a PlanningGraph) -> Self {
        let mut by_work_item: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
        for finding in &graph.findings {
            if finding["code"] == "unexpected-relationship"
                && finding["edge"]["kind"] == "depends-on"
            {
                by_work_item
                    .entry(finding["edge"]["from"].to_string())
                    .or_default()
                    .push(finding);
            }
        }
        Self(by_work_item)
    }

    fn for_record(&self, record: &Value) -> &[&'a Value] {
        self.0
            .get(&record.to_string())
            .map_or(&[][..], Vec::as_slice)
    }
}

pub(crate) fn assess_indexed_candidate(
    graph: &PlanningGraph,
    inconsistent: &InconsistentPrerequisites<'_>,
    row: Value,
    execution: &ExecutionEvidence<'_>,
    comparison: &WriteComparison<'_>,
    namespace_known: bool,
) -> Result<Candidate> {
    let work_item =
        ConceptIdentity::deserialize(&row["work_item"]).context("assessed WorkItem identity")?;
    let record = graph
        .records
        .get(&work_item)
        .with_context(|| format!("assessed WorkItem {work_item:?} is missing from the graph"))?;
    let planning_id = row["planning_id"]
        .as_str()
        .context("assessed Planning ID")?
        .to_owned();
    let issued = graph
        .issued
        .get(&planning_id)
        .with_context(|| format!("issued Planning ID {planning_id} is missing from the graph"))?;
    let prerequisites = match row["prerequisites"].as_str() {
        Some("met") => Status::Ready,
        Some("unmet") => Status::Blocked,
        _ => Status::Unknown,
    };
    let mut findings = vec![Finding::new(
        "prerequisites",
        prerequisites,
        row["reason"]
            .as_str()
            .context("assessed prerequisite reason")?,
    )];
    let unique = graph.population_complete && issued.len() == 1;
    if !unique {
        let mut finding = Finding::new(
            "unresolved-candidate-identity",
            Status::Unknown,
            "The issued Planning ID was not verified as unique within the selected bundle.",
        );
        finding.detail = Some(json!({"matches": issued}));
        findings.push(finding);
    }
    // A WorkItem inherits the prerequisites its owning Increments declare.
    let mut contradicted = inconsistent.for_record(&row["work_item"]).to_vec();
    for owner in graph.ancestry(&work_item).owners() {
        contradicted.extend(inconsistent.for_record(&json!(owner)));
    }
    if !contradicted.is_empty() {
        let mut finding = Finding::new(
            "inconsistent-prerequisites",
            Status::Unknown,
            "Native relationships and the recorded prerequisite declarations disagree for this WorkItem.",
        );
        finding.detail = Some(json!(contradicted));
        findings.push(finding);
    }
    findings[0].detail = Some(row);
    let resources = record.write_resources.clone();
    if resources.is_none() {
        findings.push(Finding::new(
            "unassessed-write-scope",
            Status::Unknown,
            "The WorkItem has no usable declared write scope.",
        ));
    }
    let conditional = findings
        .iter()
        .all(|finding| finding.status == Status::Ready);
    findings.extend(execution.assess_candidate(
        &work_item,
        resources.as_deref(),
        comparison,
        namespace_known,
    ));
    let status = findings
        .iter()
        .map(|finding| finding.status)
        .max()
        .unwrap_or(Status::Ready);
    Ok(Candidate {
        work_item,
        planning_id,
        status,
        findings,
        resources,
        wave: record.wave,
        parent: record.parent.clone(),
        conditional,
    })
}

pub(crate) struct ExecutionEvidence<'a> {
    input: Option<&'a ExecutionInput>,
    candidates: BTreeMap<ConceptIdentity, Vec<&'a CandidateObservation>>,
}

impl<'a> ExecutionEvidence<'a> {
    pub(crate) fn resolve(
        graph: &PlanningGraph,
        input: Option<&'a ExecutionInput>,
    ) -> Result<(Self, Vec<Value>)> {
        let mut candidates: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let mut findings = Vec::new();
        for observation in input.into_iter().flat_map(ExecutionInput::candidates) {
            let selector = observation.selector()?;
            let selection = graph.resolve(&selector, &[RecordType::WorkItem]);
            if let Some(record) = selection.record() {
                candidates
                    .entry(record.clone())
                    .or_default()
                    .push(observation);
            } else {
                let mut finding = json!({
                    "code": "unresolved-execution-candidate",
                    "reason": "A supplied execution observation did not resolve to a verified WorkItem.",
                    "selection": selection,
                });
                if let Some(locator) = observation
                    .evidence
                    .as_deref()
                    .or_else(|| input.and_then(|input| input.evidence.as_deref()))
                {
                    finding["evidence"] = json!(locator);
                }
                findings.push(finding);
            }
        }
        findings.sort_by_cached_key(Value::to_string);
        Ok((Self { input, candidates }, findings))
    }

    pub(crate) fn assess_candidate(
        &self,
        identity: &ConceptIdentity,
        resources: Option<&[String]>,
        comparison: &WriteComparison<'_>,
        namespace_known: bool,
    ) -> Vec<Finding> {
        let rows = self.candidates.get(identity).map_or(&[][..], Vec::as_slice);
        let mut findings = self.candidate_facts(rows);
        match resources {
            Some([]) => findings.push(Finding::new(
                "current-writers",
                Status::Ready,
                "The WorkItem explicitly declares no writes, so it needs no writer comparison.",
            )),
            Some(resources) => {
                findings.extend(self.compare_writers(resources, comparison, namespace_known))
            }
            None => {}
        }
        findings
    }

    pub(crate) fn assess_unresolved_selector(&self, selector: &Value) -> Result<Vec<Finding>> {
        let mut rows = Vec::new();
        for observation in self.input.into_iter().flat_map(ExecutionInput::candidates) {
            if observation.selector()? == *selector {
                rows.push(observation);
            }
        }
        Ok(self.candidate_facts(&rows))
    }

    fn candidate_facts(&self, rows: &[&'a CandidateObservation]) -> Vec<Finding> {
        let inherited = self
            .input
            .and_then(|execution| execution.evidence.as_deref());
        let located = |row: &'a CandidateObservation| row.evidence.as_deref().or(inherited);
        let mut findings = vec![
            candidate_fact(
                "assignment",
                rows.iter()
                    .filter_map(|row| row.assignment.zip(located(row))),
                Assignment::Unassigned,
                "The WorkItem is observed unassigned.",
                "The WorkItem is observed assigned.",
                "Supply an attributed candidates row with the observed assignment. Readiness requires unassigned.",
            ),
            candidate_fact(
                "hold",
                rows.iter().filter_map(|row| row.hold.zip(located(row))),
                Hold::Clear,
                "The applicable hold is observed clear.",
                "The WorkItem has an observed hold.",
                "Supply an attributed candidates row with the observed hold. Readiness requires clear.",
            ),
            candidate_fact(
                "scope",
                rows.iter().filter_map(|row| row.scope.zip(located(row))),
                ScopeSettlement::Settled,
                "The assigned scope is observed settled.",
                "The assigned scope is observed unsettled.",
                "Supply an attributed candidates row with the observed scope. Readiness requires settled.",
            ),
        ];
        if rows.iter().any(|row| located(row).is_none()) {
            findings.push(Finding::new(
                "unattributed-candidate-observation", Status::Ready,
                "A supplied candidate observation has no evidence locator and establishes no live fact.",
            ));
        }
        findings
    }

    fn compare_writers(
        &self,
        resources: &[String],
        comparison: &WriteComparison<'_>,
        namespace_known: bool,
    ) -> Vec<Finding> {
        let mut findings = Vec::new();
        let shared = self
            .input
            .and_then(|execution| execution.evidence.as_deref());
        let inventory = self.input.and_then(ExecutionInput::active_writers);
        let complete = inventory.is_some()
            && shared.is_some()
            && self
                .input
                .is_some_and(|execution| execution.active_writers_complete == Some(true));
        let mut coverage = Finding::new(
            "current-writers",
            if complete {
                Status::Ready
            } else {
                Status::Unknown
            },
            if complete {
                "The evidence declares the supplied writer inventory complete."
            } else {
                concat!(
                    "Confirm complete current writer and reservation coverage for this comparison context. ",
                    "Supply active_writers, its evidence locator, and active_writers_complete set to true ",
                    "when coverage is complete. Use input.execution in the request or --execution-file."
                )
            },
        );
        coverage.evidence.extend(shared.map(str::to_owned));
        findings.push(coverage);
        if !namespace_known {
            findings.push(Finding::new(
                "writer-comparison-context", Status::Unknown,
                "The comparison repository is unavailable. Confirm the namespace for current writers.",
            ));
        }
        let mut writers: Vec<_> = inventory.into_iter().flatten().collect();
        writers.sort_by_key(|writer| &writer.identity);
        for writer in writers {
            let mut finding = if let Some(source) = writer.evidence.as_deref().or(shared) {
                let overlap =
                    comparison.compare(Some(resources), writer.write_resources.as_deref());
                let (status, reason) = match (overlap.status, namespace_known) {
                    (OverlapStatus::PossibleOverlap, true) => {
                        (Status::Blocked, "holds overlapping writes")
                    }
                    (OverlapStatus::NoDeclaredOverlap, _) => {
                        (Status::Ready, "has no declared overlap")
                    }
                    _ => (
                        Status::Unknown,
                        "has writes that could not be compared completely",
                    ),
                };
                let mut finding = Finding::new(
                    "active-writer",
                    status,
                    format!("Observed writer {} {reason}.", writer.identity),
                );
                finding.evidence.push(source.to_owned());
                finding.detail = Some(json!({"writer": writer.identity, "overlap": overlap}));
                finding
            } else {
                Finding::new(
                    "unattributed-writer",
                    Status::Unknown,
                    format!("Supply an evidence locator for writer {}.", writer.identity),
                )
            };
            if finding.detail.is_none() {
                finding.detail = Some(json!({"writer": writer.identity}));
            }
            findings.push(finding);
        }
        findings
    }
}

fn candidate_fact<'a, T: Ord + Serialize>(
    code: &'static str,
    facts: impl Iterator<Item = (T, &'a str)>,
    ready: T,
    confirmed_reason: &str,
    blocked_reason: &str,
    missing_reason: &str,
) -> Finding {
    let observations: BTreeMap<T, BTreeSet<_>> =
        facts.fold(BTreeMap::new(), |mut by_value, (value, locator)| {
            by_value.entry(value).or_default().insert(locator);
            by_value
        });
    let (status, reason) = match observations.len() {
        0 => (
            Status::Unknown,
            format!("{missing_reason} Use input.execution in the request or --execution-file."),
        ),
        1 if observations.contains_key(&ready) => (Status::Ready, confirmed_reason.to_owned()),
        1 => (Status::Blocked, blocked_reason.to_owned()),
        _ => (
            Status::Unknown,
            format!("Current {code} observations conflict. Reconcile the supplied observations."),
        ),
    };
    let mut finding = Finding::new(code, status, reason);
    if !observations.is_empty() {
        finding.evidence = observations
            .values()
            .flatten()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(str::to_owned)
            .collect();
        finding.detail = Some(json!(
            observations
                .iter()
                .map(|(value, evidence)| { json!({"value": value, "evidence": evidence}) })
                .collect::<Vec<_>>()
        ));
    }
    finding
}

struct PairComparisons<'a> {
    candidates: &'a [Candidate],
    comparison: &'a WriteComparison<'a>,
    cached: BTreeMap<(usize, usize), Overlap>,
}

impl PairComparisons<'_> {
    fn compare(&mut self, left: usize, right: usize) -> &Overlap {
        let (left, right) = (left.min(right), left.max(right));
        self.cached.entry((left, right)).or_insert_with(|| {
            self.comparison.compare(
                self.candidates[left].resources.as_deref(),
                self.candidates[right].resources.as_deref(),
            )
        })
    }

    fn greedy(&mut self, pool: &[usize], capacity: usize, seed: Option<usize>) -> Vec<usize> {
        let mut group: Vec<_> = seed.into_iter().collect();
        for &item in pool {
            if group.len() == capacity {
                break;
            }
            if Some(item) != seed
                && group.iter().all(|member| {
                    self.compare(item, *member).status == OverlapStatus::NoDeclaredOverlap
                })
            {
                group.push(item);
            }
        }
        group
    }

    fn groups(
        &mut self,
        capacity: usize,
        alternatives: usize,
        conditional: bool,
    ) -> Vec<Vec<usize>> {
        let pool: Vec<_> = self
            .candidates
            .iter()
            .enumerate()
            .filter_map(|(index, row)| {
                (row.status == Status::Ready
                    || (conditional && row.conditional && row.status == Status::Unknown))
                    .then_some(index)
            })
            .collect();
        let primary = self.greedy(&pool, capacity, None);
        let qualifies = |candidates: &[Candidate], group: &[usize]| {
            !conditional
                || group
                    .iter()
                    .any(|&item| candidates[item].status == Status::Unknown)
        };
        let mut groups = Vec::new();
        let mut seen = BTreeSet::new();
        if qualifies(self.candidates, &primary) {
            seen.insert(member_set(&primary));
            groups.push(primary.clone());
        }
        for &item in &pool {
            if groups.len() > alternatives {
                break;
            }
            if primary.contains(&item)
                || !primary.iter().any(|&member| {
                    self.compare(item, member).status == OverlapStatus::PossibleOverlap
                })
            {
                continue;
            }
            let group = self.greedy(&pool, capacity, Some(item));
            if qualifies(self.candidates, &group) && seen.insert(member_set(&group)) {
                groups.push(group);
            }
        }
        groups
    }

    fn omission(&mut self, item: usize, batch: &[usize], conditional: bool) -> Option<Value> {
        if batch.contains(&item) {
            return None;
        }
        let candidate = &self.candidates[item];
        if candidate.status != Status::Ready {
            if conditional {
                if !(candidate.conditional && candidate.status == Status::Unknown) {
                    return None;
                }
            } else {
                return Some(json!({
                    "kind": "individual-status",
                    "reason": if candidate.status == Status::Blocked {
                        "An established start condition prevents the WorkItem from starting."
                    } else {
                        "Required individual start conditions remain unresolved."
                    },
                }));
            }
        }
        let mut conflicts = Vec::new();
        let mut unknowns = Vec::new();
        for &member in batch {
            let left = &self.candidates[item.min(member)].work_item;
            let right = &self.candidates[item.max(member)].work_item;
            let other = &self.candidates[member].work_item;
            let overlap = self.compare(item, member);
            let pairs = match overlap.status {
                OverlapStatus::PossibleOverlap => &mut conflicts,
                OverlapStatus::Unknown => &mut unknowns,
                OverlapStatus::NoDeclaredOverlap => continue,
            };
            pairs.push(json!({"other": other, "left": left, "right": right, "overlap": overlap}));
        }
        let (kind, reason) = if !conflicts.is_empty() {
            (
                "conflict",
                "A batch member has overlapping declared writes.",
            )
        } else if !unknowns.is_empty() {
            (
                "unresolved-comparison",
                "Write compatibility with a batch member is unresolved.",
            )
        } else {
            (
                "capacity",
                "The batch filled the requested builder capacity.",
            )
        };
        let mut omission = json!({"kind": kind, "reason": reason});
        conflicts.extend(unknowns);
        if !conflicts.is_empty() {
            omission["pair_findings"] = json!(conflicts);
        }
        Some(omission)
    }
}

fn member_set(group: &[usize]) -> Vec<usize> {
    let mut sorted = group.to_vec();
    sorted.sort_unstable();
    sorted
}

fn batch_identities<'a>(candidates: &'a [Candidate], batch: &[usize]) -> Vec<&'a ConceptIdentity> {
    batch
        .iter()
        .map(|&index| &candidates[index].work_item)
        .collect()
}

fn group_identities<'a>(
    candidates: &'a [Candidate],
    groups: &[Vec<usize>],
) -> Vec<Vec<&'a ConceptIdentity>> {
    groups
        .iter()
        .map(|group| batch_identities(candidates, group))
        .collect()
}

fn candidate_row(
    candidate: Candidate,
    primary: Option<Value>,
    conditional: Option<Value>,
) -> Value {
    let mut row = json!({
        "work_item": candidate.work_item, "planning_id": candidate.planning_id,
        "status": candidate.status,
    });
    row["findings"] = candidate
        .findings
        .into_iter()
        .map(Finding::into_value)
        .collect();
    if let Some(omission) = primary {
        row["primary_omission"] = omission;
    }
    if let Some(omission) = conditional {
        row["conditional_omission"] = omission;
    }
    if let Some(wave) = candidate.wave {
        row["wave"] = json!(wave);
    }
    if let Some(parent) = &candidate.parent {
        row["parent"] = json!(parent);
    }
    if let Some(resources) = &candidate.resources {
        row["write_resources"] = json!(resources);
    }
    row
}

pub(crate) fn format_parallel(report: &Value) -> Result<String> {
    let result = &report["result"];
    let scope = &report["scope"];
    let selection = result.get("selection");
    let selector_label = selection.map(|selection| {
        let selector = &selection["selector"];
        selector["planning_id"]
            .as_str()
            .or_else(|| selector["id"].as_str())
            .unwrap_or_default()
    });
    let population = match selection {
        Some(selection) if selection["status"] == "resolved" => {
            format!(
                "Increment {} and its descendants",
                label(selection, "planning_id")
            )
        }
        Some(_) => format!("requested Increment {}", selector_label.unwrap_or_default()),
        None => {
            let bundle = rows(&scope["requested"])
                .find_map(|source| source["bundle"].as_str())
                .unwrap_or_default();
            format!("the entire Planning bundle {bundle}")
        }
    };
    let mut output = format!(
        "Parallel work for {population} ({} free slots)\n",
        result["builders"]
    );
    writeln!(
        output,
        "Comparison repository: {}",
        result["comparison_repository"]
            .as_str()
            .unwrap_or("unknown")
    )?;
    writeln!(
        output,
        "Evidence coverage {}",
        if scope["complete"] == true {
            "complete"
        } else {
            "incomplete"
        }
    )?;
    for key in ["requested", "examined", "unavailable"] {
        for source in rows(&scope[key]) {
            writeln!(output, "  {key} {}", scope_source(source))?;
        }
    }
    if let Some(selection) = selection {
        write!(
            output,
            "Increment selector {} · {}",
            selector_label.unwrap_or_default(),
            label(selection, "status")
        )?;
        if let Some(record) = selection.get("record") {
            write!(output, " · {}", qualified(record))?;
        }
        if let Some(reason) = selection["reason"].as_str() {
            write!(output, " · {reason}")?;
        }
        for matched in rows(&selection["matches"]) {
            write!(output, " · {}", qualified(matched))?;
        }
        writeln!(output)?;
    }
    let ids: BTreeMap<_, _> = rows(&result["candidates"])
        .map(|row| (qualified(&row["work_item"]), label(row, "planning_id")))
        .collect();
    let group = |batch: &Value| {
        let members = rows(batch)
            .map(|item| {
                let key = qualified(item);
                ids.get(&key).copied().unwrap_or(&key).to_owned()
            })
            .collect::<Vec<_>>();
        if members.is_empty() {
            "none".to_owned()
        } else {
            members.join(", ")
        }
    };
    writeln!(output, "Confirmed: {}", group(&result["batch"]))?;
    for alternative in rows(&result["alternatives"]) {
        writeln!(output, "Alternative: {}", group(alternative))?;
    }
    if let Some(batch) = result.get("conditional_batch") {
        writeln!(output, "Conditional: {}", group(batch))?;
        for alternative in rows(&result["conditional_alternatives"]) {
            writeln!(output, "Conditional alternative: {}", group(alternative))?;
        }
    }
    writeln!(output, "{}", label(result, "basis"))?;
    for row in rows(&result["candidates"]) {
        let id = label(row, "planning_id");
        writeln!(
            output,
            "{id} · {} · {}",
            label(row, "status"),
            qualified(&row["work_item"])
        )?;
        if let Some(wave) = row.get("wave") {
            writeln!(output, "  wave {wave} (planning context)")?;
        }
        if let Some(parent) = row.get("parent") {
            writeln!(output, "  parent {}", qualified(parent))?;
        }
        if let Some(resources) = row["write_resources"].as_array() {
            writeln!(
                output,
                "  declared writes: {}",
                if resources.is_empty() {
                    "none".to_owned()
                } else {
                    resources
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            )?;
        }
        for finding in rows(&row["findings"]) {
            writeln!(
                output,
                "  {} · {}",
                label(finding, "status"),
                label(finding, "reason")
            )?;
            for evidence in rows(&finding["evidence"]) {
                writeln!(
                    output,
                    "    evidence {}",
                    evidence.as_str().unwrap_or_default()
                )?;
            }
            if finding["code"] == "prerequisites" {
                let detail = &finding["detail"];
                // A row with path findings carries each chain in its finding.
                let mut printed = BTreeSet::new();
                let paths = rows(&detail["chains"])
                    .chain(rows(&detail["findings"]).map(|branch| &branch["chain"]))
                    .filter(|path| {
                        path.as_array().is_some_and(|edges| !edges.is_empty())
                            && printed.insert(path.to_string())
                    });
                for path in paths {
                    for edge in rows(path) {
                        writeln!(
                            output,
                            "    {} {} {}",
                            qualified(&edge["from"]),
                            label(edge, "kind"),
                            qualified(&edge["to"])
                        )?;
                    }
                }
                for branch in rows(&detail["findings"]) {
                    writeln!(
                        output,
                        "    {} · {}",
                        label(branch, "disposition"),
                        label(branch, "reason")
                    )?;
                    for observation in rows(&branch["observations"]) {
                        writeln!(
                            output,
                            "      {} · {}",
                            label(observation, "disposition"),
                            label(observation, "evidence")
                        )?;
                    }
                }
                for record in rows(&detail["read"]) {
                    writeln!(output, "    follow up {}", qualified(record))?;
                }
            } else if let Some(overlap) = finding["detail"].get("overlap") {
                write_pair_details(&mut output, overlap)?;
            } else if let Some(detail) = finding.get("detail") {
                writeln!(output, "    {detail}")?;
            }
        }
        for (field, group) in [
            ("primary_omission", "primary"),
            ("conditional_omission", "conditional"),
        ] {
            let Some(omission) = row.get(field) else {
                continue;
            };
            writeln!(
                output,
                "  omitted from {group} · {} · {}",
                label(omission, "kind"),
                label(omission, "reason")
            )?;
            for pair in rows(&omission["pair_findings"]) {
                let record = qualified(&pair["other"]);
                let other = ids.get(&record).copied().unwrap_or(&record);
                writeln!(output, "    compared with {other} · {record}")?;
                write_pair_details(&mut output, &pair["overlap"])?;
            }
        }
    }
    for finding in rows(&result["findings"]) {
        writeln!(
            output,
            "  {} · {}",
            label(finding, "code"),
            label(finding, "reason")
        )?;
        for (key, value) in finding.as_object().into_iter().flatten() {
            if !matches!(key.as_str(), "code" | "reason") && !value.is_null() {
                writeln!(output, "    {key} {value}")?;
            }
        }
    }
    Ok(output)
}

fn rows(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn label<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn qualified(record: &Value) -> String {
    format!("okf://{}{}", label(record, "bundle"), label(record, "id"))
}

fn scope_source(source: &Value) -> String {
    let mut text = source["bundle"]
        .as_str()
        .or_else(|| source["repository"].as_str())
        .unwrap_or_default()
        .to_owned();
    if source["working_tree"] == true {
        text.push_str(" (working tree)");
    }
    for key in ["revision", "namespace", "reason", "evidence"] {
        if let Some(value) = source[key].as_str() {
            text.push_str(" · ");
            text.push_str(value);
        }
    }
    text
}

fn write_pair_details(output: &mut String, overlap: &Value) -> Result<()> {
    for key in ["matches", "unknowns", "exclusions"] {
        for finding in rows(&overlap[key]) {
            writeln!(output, "      {}", label(finding, "reason"))?;
            for field in [
                "left",
                "right",
                "directory",
                "descendant",
                "resource",
                "repository",
            ] {
                if let Some(value) = finding[field].as_str() {
                    writeln!(output, "        {field} {value}")?;
                }
            }
            for field in [
                "left_evidence",
                "right_evidence",
                "directory_evidence",
                "descendant_evidence",
                "evidence",
            ] {
                for source in rows(&finding[field]) {
                    writeln!(
                        output,
                        "        {} · {} · {}",
                        label(source, "resource"),
                        label(source, "kind"),
                        label(source, "evidence")
                    )?;
                }
            }
        }
    }
    Ok(())
}
