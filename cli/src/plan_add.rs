use crate::plan_check::{affected_records, cycle_witnesses, inherited_steps, structural_edges};
use crate::plan_exchange::{AddKind, AddRequest, valid_increment_id};
use crate::plan_publish::{
    GuardedWrite, WriteLabels, WriteOutcome, WriteStatus, finding, format_scope, write,
};
use crate::plan_read::{
    AncestryIssue, ConceptIdentity, EdgeKind, GraphAcquisition, PendingRecovery, PlanningEdge,
    PlanningGraph, PreparationRead, RecordType, State,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

const RESERVATION: &str = "/identity-reservations";
const RESERVATION_TYPE: &str = "PlanningIdentityReservations";
const CREATION_FIELDS: &[&str] = &[
    "type",
    "state",
    "planning_id",
    "title",
    "parent",
    "depends_on",
    "specifications",
    "wave",
    "complexity",
    "write_resources",
    "reading",
    "checkpoint",
];

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Counter {
    owner: String,
    last_issued: i64,
}

struct Reservations {
    increments: BTreeSet<String>,
    counters: BTreeMap<String, i64>,
}

impl Reservations {
    fn read(read: &PreparationRead<'_>) -> Result<Self> {
        let mut fields = read
            .fields(
                RESERVATION,
                &["type", "increment_ids", "work_item_counters"],
            )?
            .context("The selected Planning bundle has no identity reservation")?;
        ensure!(
            fields.get("type").and_then(Value::as_str) == Some(RESERVATION_TYPE),
            "The selected identity reservation has an unexpected type"
        );
        let increment_ids: Vec<String> = serde_json::from_value(
            fields
                .remove("increment_ids")
                .context("Missing increment_ids")?,
        )
        .context("Invalid increment_ids")?;
        let rows: Vec<Counter> = serde_json::from_value(
            fields
                .remove("work_item_counters")
                .context("Missing work_item_counters")?,
        )
        .context("Invalid work_item_counters")?;
        let mut increments = BTreeSet::new();
        for id in increment_ids {
            ensure!(
                valid_increment_id(&id) && increments.insert(id),
                "Reserved Increment IDs must be valid and unique"
            );
        }
        let mut counters = BTreeMap::new();
        for row in rows {
            ensure!(
                row.last_issued > 0
                    && increments.contains(&row.owner)
                    && counters.insert(row.owner, row.last_issued).is_none(),
                "Each counter row must cover a distinct issued Increment and give a positive counter"
            );
        }
        Ok(Self {
            increments,
            counters,
        })
    }

    fn last(&self, owner: &str) -> i64 {
        self.counters.get(owner).copied().unwrap_or_default()
    }

    fn check_owner(&self, graph: &PlanningGraph, owner: &str, kind: RecordType) -> Result<()> {
        ensure!(
            self.increments.contains(owner),
            "The current Increment {owner} is outside the reservation"
        );
        if kind == RecordType::WorkItem {
            for (planning_id, records) in &graph.issued {
                let Some((prefix, counter)) = planning_id.rsplit_once('-') else {
                    continue;
                };
                if prefix != owner
                    || !records
                        .iter()
                        .any(|record| graph.records[record].kind == RecordType::WorkItem)
                {
                    continue;
                }
                ensure!(
                    counter_value(counter).is_some_and(|counter| counter <= self.last(owner)),
                    "The live WorkItem {planning_id} is outside the reservation for {owner}"
                );
            }
        }
        Ok(())
    }

    fn reserve(&mut self, kind: RecordType, planning_id: &str) -> Option<Value> {
        let (path, value) =
            match kind {
                RecordType::WorkItem => {
                    let (owner, counter) = planning_id.rsplit_once('-')?;
                    let counter = counter_value(counter)?;
                    if counter <= self.last(owner) {
                        return None;
                    }
                    self.counters.insert(owner.to_owned(), counter);
                    let rows: Vec<_> = self.counters.iter()
                    .map(|(owner, last_issued)| json!({"owner":owner, "last_issued":last_issued}))
                    .collect();
                    ("/work_item_counters", json!(rows))
                }
                RecordType::Increment => {
                    if !self.increments.insert(planning_id.to_owned()) {
                        return None;
                    }
                    ("/increment_ids", json!(self.increments))
                }
            };
        Some(json!({"op":"edit", "concept":RESERVATION,
            "patch":[{"op":"replace", "path":path, "value":value}]}))
    }
}

fn counter_value(counter: &str) -> Option<i64> {
    if counter.starts_with('0') || !counter.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    counter.parse().ok().filter(|value| *value > 0)
}

#[derive(Default)]
struct Addition {
    record: Option<ConceptIdentity>,
    planning_id: Option<String>,
    before: Option<State>,
    findings: Vec<Value>,
    document: Option<Value>,
    equivalent: bool,
}

impl Addition {
    fn reject(&mut self, code: &str, reason: impl std::fmt::Display) {
        self.findings.push(finding(code, reason));
    }

    fn select(
        &mut self,
        graph: &PlanningGraph,
        selector: &Value,
        allowed: &[RecordType],
        code: &str,
    ) -> Option<ConceptIdentity> {
        let selection = graph.resolve(selector, allowed);
        if selection.record().is_none() {
            self.findings
                .push(json!({"code":code, "reason":selection.reason(), "selection":selection}));
        }
        selection.record().cloned()
    }

    fn calculate(
        &mut self,
        read: &PreparationRead<'_>,
        snapshot: &GraphAcquisition,
        request: &AddRequest,
    ) -> Result<()> {
        let graph = &snapshot.graph;
        let kind = record_type(&request.kind);
        let explicit = request.planning_id.as_deref();
        let live = explicit.and_then(|id| graph.issued.get(id));
        if let Some(records) = live
            && records.len() > 1
        {
            self.findings.push(json!({
                "code":"identity-conflict", "reason":"Multiple current records use the selected Planning ID.",
                "planning_id":explicit, "records":records,
            }));
        }
        if !graph.population_complete || !graph.edges_complete {
            self.reject(
                "planning-incomplete",
                "Native OKF did not establish all Planning identities and relationships.",
            );
        }
        if !self.findings.is_empty() {
            return Ok(());
        }
        let existing = live.and_then(|records| records.first());
        if let Some(record) = existing {
            self.record = Some(record.clone());
            self.planning_id = explicit.map(str::to_owned);
            self.before = graph.records[record].state;
        }

        let parent = if let Some(selector) = &request.parent {
            let Some(parent) = self.select(
                graph,
                selector,
                &[RecordType::Increment],
                "unresolved-owner",
            ) else {
                return Ok(());
            };
            Some(parent)
        } else {
            None
        };
        let owner = parent
            .as_ref()
            .and_then(|record| graph.records[record].planning_id.as_deref());
        let mut dependencies = BTreeSet::new();
        let mut ordered_dependencies = Vec::new();
        for selector in &request.depends_on {
            if let Some(target) = self.select(
                graph,
                selector,
                &[RecordType::WorkItem, RecordType::Increment],
                "unresolved-prerequisite",
            ) {
                if dependencies.insert(target.clone()) {
                    ordered_dependencies.push(target);
                } else {
                    self.reject(
                        "duplicate-prerequisite",
                        "Multiple selectors identify the same prerequisite.",
                    );
                }
            }
        }
        if !self.findings.is_empty() {
            return Ok(());
        }

        let explicit_owner_matches = match (kind, owner, explicit) {
            (RecordType::Increment, Some(owner), Some(id)) => id
                .strip_prefix(owner)
                .and_then(|suffix| suffix.strip_prefix('-'))
                .is_some_and(valid_increment_id),
            (RecordType::WorkItem, Some(owner), Some(id)) => {
                id.rsplit_once('-').is_some_and(|(prefix, counter)| {
                    owner == prefix && counter_value(counter).is_some()
                })
            }
            (RecordType::WorkItem, Some(_), None) | (RecordType::Increment, None, Some(_)) => true,
            _ => false,
        };
        if !explicit_owner_matches {
            self.reject("identity-conflict", "The selected Planning ID does not match the creation owner or supported counter range.");
            return Ok(());
        }

        if let (Some(record), Some(id)) = (existing, explicit) {
            let expected =
                creation_fields(request, kind, id, parent.as_ref(), &ordered_dependencies);
            let actual = read.fields(&record.id, CREATION_FIELDS)?;
            let matches = graph.records[record].kind == kind
                && self.before == Some(State::Planned)
                && actual.is_some_and(|actual| equivalent_fields(&actual, &expected));
            let equivalent = matches && read.body(record)? == request.body;
            if equivalent {
                self.equivalent = true;
            } else {
                self.reject("identity-conflict", "The selected Planning ID already identifies different or transitioned work. Inspect the current record.");
            }
            return Ok(());
        }

        let mut reservations = match Reservations::read(read).and_then(|reservations| {
            if let Some(owner) = owner {
                reservations.check_owner(graph, owner, kind)?;
            }
            Ok(reservations)
        }) {
            Ok(reservations) => reservations,
            Err(error) => {
                if error.is::<PendingRecovery>() {
                    return Err(error);
                }
                self.reject("issuance-history-unavailable", format_args!("{error:#}. Reconcile the selected bundle's issuance history before issuing an ID."));
                return Ok(());
            }
        };
        let planning_id = if let Some(id) = explicit {
            id.to_owned()
        } else {
            let owner = owner.context("normalized WorkItem has no verified parent")?;
            let Some(counter) = reservations.last(owner).checked_add(1) else {
                self.reject(
                    "identity-conflict",
                    "The creation prefix has exhausted its supported counter range.",
                );
                return Ok(());
            };
            format!("{owner}-{counter}")
        };
        let root = parent
            .as_ref()
            .map_or("/increments", |record| record.id.as_str());
        let id = match kind {
            RecordType::WorkItem => format!("{root}/tasks/{planning_id}-{}", request.slug),
            RecordType::Increment => format!("{root}/{}", request.slug),
        };
        let record = ConceptIdentity {
            bundle: request.bundle.clone(),
            id,
        };
        self.record = Some(record.clone());
        self.planning_id = Some(planning_id.clone());
        let Some(reservation_edit) = reservations.reserve(kind, &planning_id) else {
            self.reject("identity-conflict", "The selected Planning ID is already reserved or below the recorded issuance bound.");
            return Ok(());
        };

        let path = format!("{}.md", record.id.trim_start_matches('/'));
        if let Some(bundle_root) = &snapshot.bundle_root {
            match bundle_root.join(&path).symlink_metadata() {
                Ok(_) => {
                    self.reject(
                        "destination-conflict",
                        "The selected record destination is already occupied.",
                    );
                    return Ok(());
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error).context("Inspect the proposed record destination"),
            }
        }
        self.check_execution_graph(graph, &record, parent.as_ref(), &ordered_dependencies);
        if self.findings.is_empty() {
            let fields = creation_fields(
                request,
                kind,
                &planning_id,
                parent.as_ref(),
                &ordered_dependencies,
            );
            self.document = Some(json!({"version":1, "operations":[
                {"op":"create", "path":path, "frontmatter":fields, "body":request.body},
                reservation_edit,
            ]}));
        }
        Ok(())
    }

    fn check_execution_graph(
        &mut self,
        graph: &PlanningGraph,
        record: &ConceptIdentity,
        parent: Option<&ConceptIdentity>,
        dependencies: &[ConceptIdentity],
    ) {
        let (mut containment, mut execution) = structural_edges(graph);
        if let Some(parent) = parent {
            let ancestry = graph.ancestry(parent);
            for &owner in &ancestry.chain {
                let current = &graph.records[owner];
                if matches!(current.state, Some(State::Cancelled | State::Done)) {
                    self.findings.push(json!({
                        "code":"owner-terminal", "reason":"The selected owner ancestry contains a terminal Increment.",
                        "record":owner, "planning_id":current.planning_id,
                    }));
                }
                if current.state.is_none()
                    || graph
                        .issued
                        .get(current.planning_id.as_deref().unwrap_or_default())
                        .is_none_or(|matches| matches.len() != 1)
                {
                    self.reject(
                        "unresolved-owner",
                        "An owner has an unknown state or unresolved Planning ID.",
                    );
                }
            }
            if let Some(AncestryIssue::Cycle(_)) = ancestry.issue {
                self.reject(
                    "planning-cycle",
                    "The current owner ancestry contains a cycle.",
                );
                return;
            }
            containment
                .entry(record.clone())
                .or_default()
                .push(vec![PlanningEdge {
                    from: record.clone(),
                    kind: EdgeKind::PartOf,
                    to: parent.clone(),
                }]);
            execution
                .entry(parent.clone())
                .or_default()
                .push(vec![PlanningEdge {
                    from: parent.clone(),
                    kind: EdgeKind::NeedsMemberOutcome,
                    to: record.clone(),
                }]);
        }
        for dependency in dependencies {
            execution
                .entry(record.clone())
                .or_default()
                .push(vec![PlanningEdge {
                    from: record.clone(),
                    kind: EdgeKind::DependsOn,
                    to: dependency.clone(),
                }]);
        }
        // The new record inherits the prerequisites of its owner ancestry.
        execution
            .entry(record.clone())
            .or_default()
            .extend(inherited_steps(graph, record, parent));
        let affected = affected_records(record, &containment, &execution);
        let unknown_edge = graph.edges.iter().any(|(edge, gap)| {
            gap.is_some()
                && (affected.contains(&edge.from)
                    || (edge.kind == EdgeKind::PartOf && affected.contains(&edge.to)))
        });
        let invalid_field = affected.iter().any(|record| {
            ["parent", "depends_on", "state"]
                .iter()
                .any(|field| graph.field_invalid(record, field))
        });
        if unknown_edge || invalid_field {
            self.reject(
                "planning-incomplete",
                "Native OKF did not establish all affected execution relationships and states.",
            );
        }
        for edges in [&containment, &execution] {
            for cycle in cycle_witnesses(edges, &affected) {
                self.findings.push(json!({
                    "code":"planning-cycle", "reason":"The affected execution or ownership relationships contain a cycle.",
                    "cycle":cycle,
                }));
            }
        }
    }

    fn report(self, scope: Value, status: WriteStatus, base: Option<String>) -> Value {
        let records: Vec<_> = self.record.into_iter().map(|record| {
            let before = self.before;
            let after = if status == WriteStatus::Rejected { before } else { Some(State::Planned) };
            json!({"record":record, "planning_id":self.planning_id, "before":before, "after":after})
        }).collect();
        let mut result =
            json!({"status":status.as_str(), "records":records, "findings":self.findings});
        if let Some(base) = base {
            result["base"] = json!(base);
        }
        json!({"operation":"add", "scope":scope, "result":result})
    }
}

fn record_type(kind: &AddKind) -> RecordType {
    match kind {
        AddKind::WorkItem => RecordType::WorkItem,
        AddKind::Increment => RecordType::Increment,
    }
}

fn creation_fields(
    request: &AddRequest,
    kind: RecordType,
    planning_id: &str,
    parent: Option<&ConceptIdentity>,
    dependencies: &[ConceptIdentity],
) -> BTreeMap<String, Value> {
    let kind = match kind {
        RecordType::WorkItem => "WorkItem",
        RecordType::Increment => "Increment",
    };
    let mut fields = BTreeMap::from([
        ("type".to_owned(), json!(kind)),
        ("state".to_owned(), json!(State::Planned)),
        ("planning_id".to_owned(), json!(planning_id)),
        ("title".to_owned(), json!(request.title)),
    ]);
    if let Some(owner) = parent {
        fields.insert("parent".to_owned(), json!(owner.id));
    }
    if !dependencies.is_empty() {
        let paths: Vec<_> = dependencies.iter().map(|target| &target.id).collect();
        fields.insert("depends_on".to_owned(), json!(paths));
    }
    if !request.specifications.is_empty() {
        let references: Vec<_> = request
            .specifications
            .iter()
            .map(|specification| format!("okf://{}{}", specification.bundle, specification.id))
            .collect();
        fields.insert("specifications".to_owned(), json!(references));
    }
    for (&field, value) in &request.optional_fields {
        fields.insert(field.to_owned(), value.clone());
    }
    fields
}

fn equivalent_fields(actual: &BTreeMap<String, Value>, expected: &BTreeMap<String, Value>) -> bool {
    CREATION_FIELDS.iter().all(|field| {
        let stored = actual.get(*field);
        let requested = expected.get(*field);
        if stored == requested {
            return true;
        }
        if matches!(*field, "depends_on" | "specifications")
            && requested.is_none()
            && stored.and_then(Value::as_array).is_some_and(Vec::is_empty)
        {
            return true;
        }
        if matches!(*field, "depends_on" | "specifications" | "write_resources")
            && let (Some(stored), Some(requested)) = (
                stored.and_then(Value::as_array),
                requested.and_then(Value::as_array),
            )
        {
            return stored.len() == requested.len()
                && requested.iter().all(|value| stored.contains(value));
        }
        false
    })
}

struct Add<'a> {
    request: &'a AddRequest,
    addition: Addition,
}

impl GuardedWrite for Add<'_> {
    const LABELS: WriteLabels = WriteLabels {
        command: "plan add",
        invalid_base: "Invalid plan add base",
        changed_scope: "The guarded baseline or native validation scope changed since preview.",
        changed_base: "The guarded baseline or native validation scope changed since preview.",
    };
    // A base from preview already covers the proposed Specification bundles.
    const BASE_FIXES_SCOPE: bool = false;
    const REPORT_EXAMINED_SOURCES: bool = true;

    fn require_apply_inputs(&self, dry_run: bool, _base: Option<&str>) -> Result<()> {
        self.request.ensure_base(dry_run)
    }

    fn proposed_bundles(&self) -> Vec<String> {
        self.request
            .specifications
            .iter()
            .map(|target| target.bundle.clone())
            .collect()
    }

    fn selectors(&self) -> Vec<&Value> {
        self.request
            .parent
            .iter()
            .chain(&self.request.depends_on)
            .collect()
    }

    fn assess(&mut self, read: &PreparationRead<'_>, acquired: &GraphAcquisition) -> Result<()> {
        self.addition.calculate(read, acquired, self.request)
    }

    fn findings(&mut self) -> &mut Vec<Value> {
        &mut self.addition.findings
    }

    fn already_recorded(&self) -> bool {
        self.addition.equivalent
    }

    fn document(&mut self, _read: &PreparationRead<'_>) -> Result<Option<Value>> {
        Ok(self.addition.document.take())
    }

    fn discard(&mut self) {
        self.addition = Addition::default();
    }

    fn report(
        self,
        scope: Value,
        _graph: &PlanningGraph,
        status: WriteStatus,
        base: Option<String>,
    ) -> Value {
        self.addition.report(scope, status, base)
    }
}

pub(crate) fn assess(cwd: &Path, request: &AddRequest, dry_run: bool) -> Result<WriteOutcome> {
    let add = Add {
        request,
        addition: Addition::default(),
    };
    write(cwd, &request.bundle, request.base.as_deref(), dry_run, add)
}

pub(crate) fn format_add(report: &Value) -> Result<String> {
    let result = &report["result"];
    let status = result["status"].as_str().context("Add status")?;
    let mut text = format!("Plan add · {status}\n");
    format_scope(&mut text, &report["scope"], false)?;
    for row in result["records"].as_array().context("Add records")? {
        let bundle = row["record"]["bundle"]
            .as_str()
            .context("Add record bundle")?;
        let id = row["record"]["id"].as_str().context("Add record path")?;
        let planning_id = row["planning_id"].as_str().context("Add Planning ID")?;
        let before = row["before"].as_str().unwrap_or("absent");
        let after = row["after"].as_str().unwrap_or("absent");
        writeln!(text, "  {bundle}:{id} ({planning_id}) · {before} → {after}")?;
    }
    for row in result["findings"].as_array().context("Add findings")? {
        let code = row["code"].as_str().context("Add finding code")?;
        let reason = row["reason"].as_str().context("Add finding reason")?;
        writeln!(text, "  {code} · {reason}")?;
        if let Some(selector) = row["selection"].get("selector") {
            let bundle = selector["bundle"].as_str().context("Add selector bundle")?;
            let identity = selector["planning_id"]
                .as_str()
                .or_else(|| selector["id"].as_str())
                .context("Add selector identity")?;
            writeln!(text, "    {bundle}:{identity}")?;
        }
        for record in row
            .get("record")
            .into_iter()
            .chain(row["records"].as_array().into_iter().flatten())
        {
            let bundle = record["bundle"].as_str().context("Add finding bundle")?;
            let id = record["id"].as_str().context("Add finding path")?;
            writeln!(text, "    {bundle}:{id}")?;
        }
        for edge in row["cycle"].as_array().into_iter().flatten() {
            let kind = edge["kind"].as_str().context("Add relationship kind")?;
            let from = edge["from"]["id"]
                .as_str()
                .context("Add relationship source")?;
            let to = edge["to"]["id"]
                .as_str()
                .context("Add relationship target")?;
            writeln!(text, "    {from} {kind} {to}")?;
        }
    }
    if let Some(base) = result["base"].as_str() {
        writeln!(text, "Base {base}")?;
    }
    Ok(text)
}
