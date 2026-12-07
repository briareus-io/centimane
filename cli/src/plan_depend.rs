//! Inspect or change the recorded prerequisites (`depends_on`) of one WorkItem or Increment.
//!
//! Inspection reads the record's own and inherited prerequisites and the records that wait on it.
//! A change applies every requested addition and removal as one guarded edit of the record's
//! `depends_on` after the execution-graph checks that `plan add` and `plan check` use.

use crate::plan_available::assess_selected;
use crate::plan_check::{Adjacency, Step, affected_records, cycle_witnesses, structural_edges};
use crate::plan_exchange::DependRequest;
use crate::plan_publish::{
    GuardedWrite, WriteLabels, WriteOutcome, WriteStatus, finding, format_scope, record_finding,
    write,
};
use crate::plan_read::{
    ConceptIdentity, EdgeKind, GraphAcquisition, PlanningEdge, PlanningGraph, PreparationRead,
    RecordSelection, RecordType, SelectionStatus, State, read_graph,
};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write;
use std::path::Path;

const DEPENDABLE: &[RecordType] = &[RecordType::WorkItem, RecordType::Increment];

/// A record row with the identity, Planning ID, type and state the graph establishes.
fn record_row(graph: &PlanningGraph, identity: &ConceptIdentity) -> Value {
    let mut row = json!({"record": identity});
    if let Some(record) = graph.records.get(identity) {
        row["planning_id"] = json!(record.planning_id);
        row["kind"] = json!(record.kind.as_str());
        row["state"] = json!(record.state);
    }
    row
}

/// A reference to a declaring or intermediate Increment.
fn owner_row(graph: &PlanningGraph, identity: &ConceptIdentity) -> Value {
    json!({
        "record": identity,
        "planning_id": graph.records.get(identity).and_then(|record| record.planning_id.as_deref()),
    })
}

fn prerequisite_row(
    graph: &PlanningGraph,
    declarer: &ConceptIdentity,
    target: &ConceptIdentity,
) -> Value {
    let mut row = record_row(graph, target);
    let edge = PlanningEdge {
        from: declarer.clone(),
        kind: EdgeKind::DependsOn,
        to: target.clone(),
    };
    if let Some(Some(reason)) = graph.edges.get(&edge) {
        row["reason"] = json!(reason);
    }
    row
}

fn sort_rows(rows: &mut [Value]) {
    rows.sort_by(|left, right| {
        let key = |row: &Value| {
            (
                row["planning_id"].as_str().map(str::to_owned),
                row["record"]["id"].as_str().map(str::to_owned),
                row["through"]["record"]["id"].as_str().map(str::to_owned),
            )
        };
        key(left).cmp(&key(right))
    });
}

/// Read-only report of the selected record's prerequisites and dependents.
pub(crate) fn inspect(cwd: &Path, request: &DependRequest) -> Result<Value> {
    let acquired = read_graph(cwd, &request.bundle, &[&request.record])?;
    let graph = &acquired.graph;
    let mut scope = acquired.scope;
    let selection = graph.resolve(&request.record, DEPENDABLE);
    if selection.status() == "unresolved" {
        scope["complete"] = json!(false);
    }
    let mut result = json!({"selection": selection});
    let mut findings: Vec<Value> = graph.findings.clone();
    if let Some(record) = selection.record() {
        result["record"] = record_row(graph, record);
        let prerequisites = graph.effective_prerequisites(record);
        let own: Vec<_> = prerequisites
            .iter()
            .filter(|prerequisite| !prerequisite.inherited())
            .map(|prerequisite| prerequisite_row(graph, record, prerequisite.target))
            .collect();
        let inherited: Vec<_> = prerequisites
            .iter()
            .filter(|prerequisite| prerequisite.inherited())
            .map(|prerequisite| {
                let mut row =
                    prerequisite_row(graph, prerequisite.declared_by, prerequisite.target);
                row["inherited_from"] = owner_row(graph, prerequisite.declared_by);
                row
            })
            .collect();
        result["prerequisites"] = json!(own);
        result["inherited"] = json!(inherited);
        result["dependents"] = json!(dependents(graph, record));
        // A root Increment without an owner declaration has no issue.
        let ancestry = graph.ancestry(record);
        if ancestry.issue.is_some() {
            findings.push(record_finding(
                graph,
                ancestry.last(),
                "unresolved-owner",
                "Ownership is not established, so inherited prerequisites may be incomplete.",
            ));
        }
    }
    if !findings.is_empty() {
        result["findings"] = json!(findings);
    }
    Ok(json!({"operation": "depend", "scope": scope, "result": result}))
}

/// Records whose own `depends_on` names `record`, followed by every record that waits on it
/// through an owning Increment's declaration, which `through` names.
fn dependents(graph: &PlanningGraph, record: &ConceptIdentity) -> Vec<Value> {
    let mut direct = Vec::new();
    let mut inherited = Vec::new();
    for dependent in graph.records.keys() {
        for prerequisite in graph.effective_prerequisites(dependent) {
            if prerequisite.target != record {
                continue;
            }
            let mut row = record_row(graph, dependent);
            if prerequisite.inherited() {
                row["through"] = owner_row(graph, prerequisite.declared_by);
                inherited.push(row);
            } else {
                direct.push(row);
            }
        }
    }
    sort_rows(&mut direct);
    sort_rows(&mut inherited);
    direct.extend(inherited);
    direct
}

/// The assessed change to one record's `depends_on`.
#[derive(Default)]
struct Change {
    record: Option<ConceptIdentity>,
    row: Value,
    /// The stored `depends_on` paths, in order, and whether the field is present.
    stored: Vec<String>,
    present: bool,
    proposed: Vec<String>,
    changes: Vec<Value>,
    effect: Vec<Value>,
    warnings: Vec<Value>,
    findings: Vec<Value>,
    unchanged: bool,
}

impl Change {
    fn reject(&mut self, code: &str, reason: impl std::fmt::Display) {
        self.findings.push(finding(code, reason));
    }

    fn unresolved(&mut self, selection: &RecordSelection) {
        let code = if selection.selection_status() == SelectionStatus::WrongType {
            "invalid-prerequisite-type"
        } else {
            "unresolved-prerequisite"
        };
        self.findings
            .push(json!({"code": code, "reason": selection.reason(), "selection": selection}));
    }

    fn assess(
        &mut self,
        read: &PreparationRead<'_>,
        graph: &PlanningGraph,
        request: &DependRequest,
    ) -> Result<()> {
        if !graph.population_complete || !graph.edges_complete {
            self.reject(
                "planning-incomplete",
                "Native OKF did not establish all Planning identities and relationships.",
            );
            return Ok(());
        }
        let selection = graph.resolve(&request.record, DEPENDABLE);
        let Some(record) = selection.record().cloned() else {
            self.findings.push(json!({
                "code": "unresolved-record", "reason": selection.reason(), "selection": selection,
            }));
            return Ok(());
        };
        self.row = record_row(graph, &record);
        self.record = Some(record.clone());
        let current = &graph.records[&record];
        match current.state {
            Some(State::Done | State::Cancelled) => self.findings.push(record_finding(
                graph,
                &record,
                "record-terminal",
                "A Done or Cancelled record keeps the prerequisites its outcome was recorded under.",
            )),
            Some(_) => {}
            None => self.findings.push(record_finding(
                graph,
                &record,
                "planning-incomplete",
                "The record has no usable state.",
            )),
        }
        let stored = read
            .fields(&record.id, &["depends_on"])?
            .context("The selected record disappeared during acquisition")?
            .remove("depends_on");
        self.present = stored.is_some();
        self.stored = match stored.map(serde_json::from_value::<Vec<String>>) {
            None => Vec::new(),
            Some(Ok(paths)) if !graph.field_invalid(&record, "depends_on") => paths,
            Some(_) => {
                self.findings.push(record_finding(
                    graph,
                    &record,
                    "planning-incomplete",
                    "The record's stored depends_on is not a usable list of concept paths.",
                ));
                return Ok(());
            }
        };

        let mut added = Vec::new();
        for selector in &request.add {
            let selection = graph.resolve(selector, DEPENDABLE);
            let Some(target) = selection.record() else {
                self.unresolved(&selection);
                continue;
            };
            if *target == record {
                self.findings.push(record_finding(
                    graph,
                    &record,
                    "self-dependency",
                    "A record cannot depend on itself.",
                ));
            } else if added.contains(target) {
                self.reject(
                    "duplicate-prerequisite",
                    "Multiple selectors identify the same prerequisite.",
                );
            } else {
                added.push(target.clone());
            }
        }
        let mut removed: Vec<ConceptIdentity> = Vec::new();
        for selector in &request.remove {
            let selection = graph.resolve(selector, DEPENDABLE);
            // A stored entry can still be removed by its exact path after its target is gone.
            let target = selection.record().cloned().or_else(|| {
                selector["id"]
                    .as_str()
                    .filter(|path| self.stored.iter().any(|stored| stored == path))
                    .map(|path| ConceptIdentity {
                        bundle: request.bundle.clone(),
                        id: path.to_owned(),
                    })
            });
            let Some(target) = target else {
                self.unresolved(&selection);
                continue;
            };
            if removed.contains(&target) {
                self.reject(
                    "duplicate-prerequisite",
                    "Multiple selectors identify the same prerequisite.",
                );
            } else if added.contains(&target) {
                self.reject(
                    "conflicting-change",
                    "The request adds and removes the same prerequisite.",
                );
            } else {
                removed.push(target);
            }
        }
        if !self.findings.is_empty() {
            return Ok(());
        }

        let mut proposed: Vec<String> = self
            .stored
            .iter()
            .filter(|path| !removed.iter().any(|target| target.id == **path))
            .cloned()
            .collect();
        for target in &added {
            let outcome = if proposed.contains(&target.id) {
                "already-present"
            } else {
                proposed.push(target.id.clone());
                "added"
            };
            self.changes.push(change_row(graph, "add", target, outcome));
        }
        let mut absent = false;
        for target in &removed {
            let outcome = if self.stored.contains(&target.id) {
                "removed"
            } else {
                absent = true;
                "already-absent"
            };
            self.changes
                .push(change_row(graph, "remove", target, outcome));
        }
        // A stored entry for a moved target no longer matches the target's current path.
        let stale: Vec<_> = self
            .stored
            .iter()
            .filter(|path| {
                let edge = PlanningEdge {
                    from: record.clone(),
                    kind: EdgeKind::DependsOn,
                    to: ConceptIdentity {
                        bundle: record.bundle.clone(),
                        id: (*path).clone(),
                    },
                };
                !graph.edge_verified(&edge)
            })
            .cloned()
            .collect();
        if absent && !stale.is_empty() {
            let mut warning = record_finding(
                graph,
                &record,
                "stale-prerequisite-entry",
                "A requested removal is absent, and the record stores unresolved prerequisite entries. Remove a stale entry by its exact stored path.",
            );
            warning["entries"] = json!(stale);
            self.warnings.push(warning);
        }
        self.unchanged = proposed == self.stored;
        self.proposed = proposed;
        if self.unchanged {
            return Ok(());
        }
        if current.state == Some(State::Active) {
            self.warnings.push(record_finding(
                graph,
                &record,
                "record-active",
                "The record is Active, so the change affects work in progress. Coordinate with its owner.",
            ));
        }
        let mut targets = Vec::new();
        for path in &self.proposed {
            let target = ConceptIdentity {
                bundle: record.bundle.clone(),
                id: path.clone(),
            };
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
        let changed = graph.with_prerequisites(&record, &targets);
        let new_edges: BTreeSet<_> = added
            .iter()
            .filter(|target| !self.stored.contains(&target.id))
            .map(|target| PlanningEdge {
                from: record.clone(),
                kind: EdgeKind::DependsOn,
                to: target.clone(),
            })
            .collect();
        self.check_execution_graph(&changed, &record, &new_edges);
        if self.findings.is_empty() {
            self.effect = effect(graph, &changed, &record);
        }
        Ok(())
    }

    /// Refuse a cycle that an added edge closes, directly or through members that inherit it.
    /// Report a remaining cycle without an added edge so a repair can proceed in steps.
    fn check_execution_graph(
        &mut self,
        changed: &PlanningGraph,
        record: &ConceptIdentity,
        new_edges: &BTreeSet<PlanningEdge>,
    ) {
        let (containment, execution) = structural_edges(changed);
        let affected = affected_records(record, &containment, &execution);
        if !new_edges.is_empty() {
            let unknown_edge = changed.edges.iter().any(|(edge, gap)| {
                gap.is_some()
                    && (affected.contains(&edge.from)
                        || (edge.kind == EdgeKind::PartOf && affected.contains(&edge.to)))
            });
            let invalid_field = affected.iter().any(|record| {
                ["parent", "depends_on", "state"]
                    .iter()
                    .any(|field| changed.field_invalid(record, field))
            });
            if unknown_edge || invalid_field {
                self.reject(
                    "planning-incomplete",
                    "Native OKF did not establish all affected execution relationships and states.",
                );
            }
        }
        // Every step the change adds: the record's own new edges and the inherited steps through
        // which its members gain them. A step closes a cycle when its target reaches its source.
        let added = |step: &Step| step.iter().any(|edge| new_edges.contains(edge));
        let mut closed = BTreeSet::new();
        for step in execution.values().flatten().filter(|step| added(step)) {
            let source = &step[0].from;
            let target = &step.last().expect("a step has an edge").to;
            if let Some(path) = path_between(&execution, target, source) {
                let cycle: Vec<PlanningEdge> = step.iter().chain(path).cloned().collect();
                if closed.insert(cycle.clone()) {
                    self.findings.push(json!({
                        "code": "planning-cycle",
                        "reason": "A requested prerequisite closes a cycle in the execution relationships.",
                        "cycle": cycle,
                    }));
                }
            }
        }
        let existing: Adjacency = execution
            .iter()
            .map(|(from, steps)| {
                let kept = steps.iter().filter(|step| !added(step)).cloned().collect();
                (from.clone(), kept)
            })
            .collect();
        for cycle in cycle_witnesses(&existing, &affected) {
            self.warnings.push(json!({
                "code": "existing-cycle",
                "reason": "An execution cycle that the requested change does not add remains among the affected records.",
                "cycle": cycle,
            }));
        }
    }

    fn document(&self) -> Result<Value> {
        let record = self.record.as_ref().context("No record selected")?;
        let patch = if self.proposed.is_empty() {
            json!({"op": "remove", "path": "/depends_on"})
        } else {
            let op = if self.present { "replace" } else { "add" };
            json!({"op": op, "path": "/depends_on", "value": self.proposed})
        };
        Ok(json!({"version": 1, "operations": [
            {"op": "edit", "concept": record.id, "patch": [patch]},
        ]}))
    }

    fn report(self, scope: Value, status: WriteStatus, base: Option<String>) -> Value {
        let applied = matches!(status, WriteStatus::Preview | WriteStatus::Committed);
        let records: Vec<_> = self
            .record
            .iter()
            .map(|_| {
                let mut row = self.row.clone();
                row["before"] = row["state"].clone();
                row["after"] = row["state"].clone();
                let after = if applied {
                    &self.proposed
                } else {
                    &self.stored
                };
                row["depends_on"] = json!({"before": self.stored, "after": after});
                row
            })
            .collect();
        let mut result = json!({
            "status": status.as_str(), "records": records, "changes": self.changes,
            "findings": self.findings,
        });
        if applied && !self.effect.is_empty() {
            result["effect"] = json!(self.effect);
        }
        if !self.warnings.is_empty() {
            result["warnings"] = json!(self.warnings);
        }
        if let Some(base) = base {
            result["base"] = json!(base);
        }
        json!({"operation": "depend", "scope": scope, "result": result})
    }
}

/// The shortest chain of steps from `from` to `to` in `execution`, flattened to its edges, or
/// `None` when `to` is unreachable. An empty chain means `from` is `to`.
fn path_between<'a>(
    execution: &'a Adjacency,
    from: &ConceptIdentity,
    to: &ConceptIdentity,
) -> Option<Vec<&'a PlanningEdge>> {
    let mut reached: BTreeMap<&ConceptIdentity, Option<&'a Step>> = BTreeMap::from([(from, None)]);
    let mut pending = VecDeque::from([from]);
    while let Some(node) = pending.pop_front() {
        if node == to {
            let mut steps = Vec::new();
            let mut current = node;
            while let Some(Some(step)) = reached.get(current) {
                steps.push(*step);
                current = &step[0].from;
            }
            return Some(steps.into_iter().rev().flatten().collect());
        }
        for step in execution.get(node).into_iter().flatten() {
            let next = &step.last().expect("a step has an edge").to;
            if !reached.contains_key(next) {
                reached.insert(next, Some(step));
                pending.push_back(next);
            }
        }
    }
    None
}

fn change_row(
    graph: &PlanningGraph,
    change: &str,
    target: &ConceptIdentity,
    outcome: &str,
) -> Value {
    let mut row = record_row(graph, target);
    row["change"] = json!(change);
    row["outcome"] = json!(outcome);
    row
}

/// Availability before and after the change for the affected `Planned` WorkItems: the record
/// itself, or every WorkItem under the record when it is an Increment.
fn effect(graph: &PlanningGraph, changed: &PlanningGraph, record: &ConceptIdentity) -> Vec<Value> {
    let selected: BTreeSet<_> = if graph.records[record].kind == RecordType::WorkItem {
        BTreeSet::from([record.clone()])
    } else {
        graph
            .records
            .iter()
            .filter(|(identity, item)| {
                item.kind == RecordType::WorkItem
                    && graph.ancestry(identity).owners().contains(&record)
            })
            .map(|(identity, _)| identity.clone())
            .collect()
    };
    let before = assess_selected(graph, &selected);
    let mut after = assess_selected(changed, &selected);
    let summary =
        |row: &Value| json!({"prerequisites": row["prerequisites"], "reason": row["reason"]});
    let mut rows: Vec<_> = before
        .iter()
        .filter_map(|(identity, previous)| {
            let next = after.remove(identity)?;
            Some(json!({
                "work_item": identity, "planning_id": previous["planning_id"],
                "before": summary(previous), "after": summary(&next),
            }))
        })
        .collect();
    rows.sort_by_key(|row| row["planning_id"].as_str().map(str::to_owned));
    rows
}

struct Depend<'a> {
    request: &'a DependRequest,
    change: Change,
}

impl GuardedWrite for Depend<'_> {
    const LABELS: WriteLabels = WriteLabels {
        command: "plan depend",
        invalid_base: "Invalid plan depend base",
        changed_scope: "The required reference-validation scope changed since preview.",
        changed_base: "The guarded baseline changed since preview.",
    };

    fn selectors(&self) -> Vec<&Value> {
        std::iter::once(&self.request.record)
            .chain(&self.request.add)
            .chain(&self.request.remove)
            .collect()
    }

    fn assess(&mut self, read: &PreparationRead<'_>, acquired: &GraphAcquisition) -> Result<()> {
        self.change.assess(read, &acquired.graph, self.request)
    }

    fn findings(&mut self) -> &mut Vec<Value> {
        &mut self.change.findings
    }

    fn already_recorded(&self) -> bool {
        self.change.unchanged && self.change.findings.is_empty()
    }

    fn document(&mut self, _read: &PreparationRead<'_>) -> Result<Option<Value>> {
        self.change.document().map(Some)
    }

    fn discard(&mut self) {
        self.change = Change::default();
    }

    fn report(
        self,
        scope: Value,
        _graph: &PlanningGraph,
        status: WriteStatus,
        base: Option<String>,
    ) -> Value {
        self.change.report(scope, status, base)
    }
}

pub(crate) fn assess(cwd: &Path, request: &DependRequest, dry_run: bool) -> Result<WriteOutcome> {
    let depend = Depend {
        request,
        change: Change::default(),
    };
    write(
        cwd,
        &request.bundle,
        request.base.as_deref(),
        dry_run,
        depend,
    )
}

fn label(row: &Value) -> Result<String> {
    let bundle = row["record"]["bundle"].as_str().context("record bundle")?;
    let id = row["record"]["id"].as_str().context("record path")?;
    let mut text = format!("{bundle}:{id}");
    if let Some(planning_id) = row["planning_id"].as_str() {
        write!(text, " ({planning_id})")?;
    }
    Ok(text)
}

fn described(row: &Value) -> Result<String> {
    let mut text = label(row)?;
    for field in ["kind", "state"] {
        if let Some(value) = row[field].as_str() {
            write!(text, " · {value}")?;
        }
    }
    if let Some(reason) = row["reason"].as_str() {
        write!(text, " · unresolved · {reason}")?;
    }
    Ok(text)
}

fn write_finding(text: &mut String, prefix: &str, row: &Value) -> Result<()> {
    let code = row["code"].as_str().context("finding code")?;
    let reason = row["reason"].as_str().unwrap_or_default();
    writeln!(text, "  {prefix}{code} · {reason}")?;
    if let Some(selector) = row["selection"].get("selector") {
        let bundle = selector["bundle"].as_str().context("selector bundle")?;
        let identity = selector["planning_id"]
            .as_str()
            .or_else(|| selector["id"].as_str())
            .context("selector identity")?;
        let status = row["selection"]["status"].as_str().unwrap_or_default();
        writeln!(text, "    {bundle}:{identity} · {status}")?;
    }
    if row["record"].is_object() {
        writeln!(text, "    {}", label(row)?)?;
    }
    if row["edge"].is_object() {
        let edge = &row["edge"];
        writeln!(
            text,
            "    {} {} {}",
            edge["from"]["id"].as_str().unwrap_or_default(),
            edge["kind"].as_str().unwrap_or_default(),
            edge["to"]["id"].as_str().unwrap_or_default()
        )?;
    }
    for entry in row["entries"].as_array().into_iter().flatten() {
        writeln!(text, "    stored {}", entry.as_str().unwrap_or_default())?;
    }
    for edge in row["cycle"].as_array().into_iter().flatten() {
        let kind = edge["kind"].as_str().context("relationship kind")?;
        let from = edge["from"]["id"].as_str().context("relationship source")?;
        let to = edge["to"]["id"].as_str().context("relationship target")?;
        writeln!(text, "    {from} {kind} {to}")?;
    }
    Ok(())
}

fn format_inspection(report: &Value) -> Result<String> {
    let result = &report["result"];
    let mut text = String::from("Plan depend · inspection\n");
    format_scope(&mut text, &report["scope"], false)?;
    let selection = &result["selection"];
    if result["record"].is_object() {
        writeln!(text, "Record {}", described(&result["record"])?)?;
    } else {
        let selector = &selection["selector"];
        writeln!(
            text,
            "Record {}:{} · {} · {}",
            selector["bundle"].as_str().unwrap_or_default(),
            selector["planning_id"]
                .as_str()
                .or_else(|| selector["id"].as_str())
                .unwrap_or_default(),
            selection["status"].as_str().unwrap_or_default(),
            selection["reason"].as_str().unwrap_or_default()
        )?;
        for record in selection["matches"].as_array().into_iter().flatten() {
            writeln!(
                text,
                "  Match {}:{}",
                record["bundle"].as_str().unwrap_or_default(),
                record["id"].as_str().unwrap_or_default()
            )?;
        }
    }
    for (heading, field) in [
        ("Prerequisites", "prerequisites"),
        ("Inherited prerequisites", "inherited"),
        ("Dependents", "dependents"),
    ] {
        let Some(rows) = result[field].as_array() else {
            continue;
        };
        writeln!(text, "{heading}")?;
        if rows.is_empty() {
            writeln!(text, "  none")?;
        }
        for row in rows {
            write!(text, "  {}", described(row)?)?;
            if row["inherited_from"].is_object() {
                write!(text, " · inherited from {}", label(&row["inherited_from"])?)?;
            }
            if row["through"].is_object() {
                write!(text, " · through {}", label(&row["through"])?)?;
            }
            text.push('\n');
        }
    }
    let findings = result["findings"].as_array().map_or(&[][..], Vec::as_slice);
    if !findings.is_empty() {
        writeln!(text, "Findings")?;
    }
    for row in findings {
        write_finding(&mut text, "", row)?;
    }
    Ok(text)
}

fn format_change(report: &Value) -> Result<String> {
    let result = &report["result"];
    let status = result["status"].as_str().context("depend status")?;
    let mut text = format!("Plan depend · {status}\n");
    format_scope(&mut text, &report["scope"], false)?;
    let paths = |value: &Value| -> String {
        let paths: Vec<_> = value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if paths.is_empty() {
            "none".to_owned()
        } else {
            paths.join(", ")
        }
    };
    for row in result["records"].as_array().context("depend records")? {
        writeln!(text, "  {}", described(row)?)?;
        writeln!(
            text,
            "    depends_on {} → {}",
            paths(&row["depends_on"]["before"]),
            paths(&row["depends_on"]["after"])
        )?;
    }
    for row in result["changes"].as_array().context("depend changes")? {
        writeln!(
            text,
            "  {} {} · {}",
            row["change"].as_str().context("change kind")?,
            label(row)?,
            row["outcome"].as_str().context("change outcome")?
        )?;
    }
    if let Some(rows) = result["effect"].as_array() {
        writeln!(text, "Effect")?;
        for row in rows {
            writeln!(
                text,
                "  {} · {} → {}",
                row["planning_id"].as_str().unwrap_or_default(),
                row["before"]["prerequisites"].as_str().unwrap_or_default(),
                row["after"]["prerequisites"].as_str().unwrap_or_default()
            )?;
            for side in ["before", "after"] {
                writeln!(
                    text,
                    "    {side} · {}",
                    row[side]["reason"].as_str().unwrap_or_default()
                )?;
            }
        }
    }
    for row in result["warnings"].as_array().into_iter().flatten() {
        write_finding(&mut text, "warning ", row)?;
    }
    for row in result["findings"].as_array().context("depend findings")? {
        write_finding(&mut text, "", row)?;
    }
    if let Some(base) = result["base"].as_str() {
        writeln!(text, "Base {base}")?;
    }
    Ok(text)
}

pub(crate) fn format_depend(report: &Value) -> Result<String> {
    if report["result"].get("status").is_some() {
        format_change(report)
    } else {
        format_inspection(report)
    }
}
