use crate::plan_exchange::{StartObservation, StartRequest};
use crate::plan_publish::{
    GuardedWrite, WriteLabels, WriteOutcome, WriteStatus, code_span, finding, format_scope,
    record_finding, same_bundle_record_link, separate_block, write,
};
use crate::plan_read::{ConceptIdentity, PlanningGraph, PreparationRead, RecordType, State};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

struct Observation<'a> {
    record: ConceptIdentity,
    details: &'a StartObservation,
}

impl Observation<'_> {
    fn append(&self, body: &mut String) -> Result<()> {
        writeln!(
            body,
            "## Observed start\n\nStarted by {}.\n",
            code_span(&self.details.started_by)
        )?;
        writeln!(body, "Evidence {}.\n", code_span(&self.details.evidence))?;
        body.push_str(&self.details.progress);
        if !body.ends_with('\n') {
            body.push('\n');
        }
        Ok(())
    }
}

#[derive(Default)]
struct Changes<'a> {
    observations: Vec<Observation<'a>>,
    affected: BTreeMap<ConceptIdentity, Vec<usize>>,
    findings: Vec<Value>,
}

impl<'a> Changes<'a> {
    fn calculate(graph: &PlanningGraph, starts: &'a [StartObservation]) -> Self {
        let mut changes = Self::default();
        let mut selected = BTreeSet::new();
        if !graph.population_complete || !graph.edges_complete {
            changes.findings.push(finding(
                "planning-incomplete",
                "Native OKF did not establish the current Planning identities and relationships.",
            ));
        }
        for start in starts {
            let selection = graph.resolve(
                &start.record,
                &[RecordType::WorkItem, RecordType::Increment],
            );
            let Some(record) = selection.record().cloned() else {
                changes.findings.push(json!({
                    "code": "unresolved-start", "reason": selection.reason(), "selection": selection
                }));
                continue;
            };
            let current = &graph.records[&record];
            if !selected.insert(record.clone()) {
                changes.findings.push(record_finding(
                    graph,
                    &record,
                    "duplicate-start",
                    "The submitted starts identify the same record.",
                ));
                continue;
            }
            if starts.len() > 1 && current.kind == RecordType::Increment {
                changes.findings.push(record_finding(
                    graph,
                    &record,
                    "increment-in-batch",
                    "Submit an Increment start individually.",
                ));
                continue;
            }
            if current.state != Some(State::Planned) {
                changes.findings.push(record_finding(
                    graph, &record, "inspect-existing-effect",
                    "The record is not Planned. Inspect its current evidence before reconciling the start.",
                ));
                continue;
            }
            let chain = match ownership(graph, &record) {
                Ok(chain) => chain,
                Err(issue) => {
                    changes.findings.push(issue);
                    continue;
                }
            };
            let index = changes.observations.len();
            for record in chain
                .into_iter()
                .filter(|id| graph.records[id].state == Some(State::Planned))
            {
                changes
                    .affected
                    .entry(record.clone())
                    .or_default()
                    .push(index);
            }
            changes.observations.push(Observation {
                record,
                details: start,
            });
        }
        changes
    }

    fn document(&self, read_body: impl Fn(&ConceptIdentity) -> Result<String>) -> Result<Value> {
        let mut operations = Vec::new();
        for (record, starts) in &self.affected {
            let mut body =
                read_body(record).with_context(|| format!("Read prior body for {}", record.id))?;
            separate_block(&mut body);
            let [first, ..] = starts.as_slice() else {
                unreachable!("affected record has a start")
            };
            let observation = &self.observations[*first];
            if &observation.record == record {
                observation.append(&mut body)?;
            } else {
                body.push_str("## Contributing starts\n\n");
                for &index in starts {
                    let start = &self.observations[index].record;
                    writeln!(body, "- {}", same_bundle_record_link(record, start))?;
                }
            }
            operations.push(json!({
                "op": "edit",
                "concept": record.id,
                "patch": [{"op": "replace", "path": "/state", "value": State::Active}],
                "body": body,
            }));
        }
        Ok(json!({"version": 1, "operations": operations}))
    }

    fn rows(&self, graph: &PlanningGraph, accepted: bool) -> Vec<Value> {
        self.affected
            .keys()
            .map(|record| {
                json!({
                    "record": record,
                    "planning_id": graph.records[record].planning_id,
                    "before": State::Planned,
                    "after": if accepted { State::Active } else { State::Planned },
                })
            })
            .collect()
    }
}

/// The record and each owning Increment the start affects, or the finding that prevents it.
fn ownership<'a>(
    graph: &'a PlanningGraph,
    record: &'a ConceptIdentity,
) -> std::result::Result<Vec<&'a ConceptIdentity>, Value> {
    let ancestry = graph.ancestry(record);
    for &owner in ancestry.owners() {
        match graph.records[owner].state {
            Some(State::Done | State::Cancelled) => {
                return Err(record_finding(
                    graph,
                    owner,
                    "terminal-owner",
                    "An owning Increment is in a terminal state.",
                ));
            }
            None => {
                return Err(record_finding(
                    graph,
                    owner,
                    "unresolved-owner-state",
                    "An owning Increment's recorded state is unavailable.",
                ));
            }
            Some(State::Planned | State::Active) => {}
        }
    }
    if ancestry.issue.is_some() {
        return Err(record_finding(
            graph,
            ancestry.last(),
            "unresolved-owner",
            "The current ownership chain is incomplete or cyclic.",
        ));
    }
    Ok(ancestry.chain)
}

struct Start<'a> {
    starts: &'a [StartObservation],
    changes: Changes<'a>,
}

impl GuardedWrite for Start<'_> {
    const LABELS: WriteLabels = WriteLabels {
        command: "plan start",
        invalid_base: "Invalid plan start base",
        changed_scope: "The required reference-validation scope changed since preparation.",
        changed_base: "The guarded baseline changed since preparation.",
    };

    fn selectors(&self) -> Vec<&Value> {
        self.starts.iter().map(|start| &start.record).collect()
    }

    fn assess_graph(&mut self, graph: &PlanningGraph) -> Result<()> {
        self.changes = Changes::calculate(graph, self.starts);
        Ok(())
    }

    fn findings(&mut self) -> &mut Vec<Value> {
        &mut self.changes.findings
    }

    fn document(&mut self, read: &PreparationRead<'_>) -> Result<Option<Value>> {
        self.changes.document(|record| read.body(record)).map(Some)
    }

    fn discard(&mut self) {
        self.changes = Changes::default();
    }

    fn report(
        self,
        scope: Value,
        graph: &PlanningGraph,
        status: WriteStatus,
        base: Option<String>,
    ) -> Value {
        let records = self.changes.rows(graph, status != WriteStatus::Rejected);
        let mut result = json!({
            "status": status.as_str(), "records": records, "findings": self.changes.findings,
        });
        if let Some(base) = base {
            result["base"] = json!(base);
        }
        json!({"operation": "start", "scope": scope, "result": result})
    }
}

pub(crate) fn assess(cwd: &Path, request: &StartRequest, dry_run: bool) -> Result<WriteOutcome> {
    let start = Start {
        starts: &request.starts,
        changes: Changes::default(),
    };
    write(
        cwd,
        &request.bundle,
        request.base.as_deref(),
        dry_run,
        start,
    )
}

pub(crate) fn format_start(report: &Value) -> Result<String> {
    let result = &report["result"];
    let mut text = format!(
        "Plan start · {}\n",
        result["status"].as_str().context("start status")?
    );
    format_scope(&mut text, &report["scope"], true)?;
    for row in result["records"]
        .as_array()
        .context("start report records")?
    {
        writeln!(
            text,
            "  {} · {}:{} · {} → {}",
            row["planning_id"].as_str().unwrap_or("unknown ID"),
            row["record"]["bundle"]
                .as_str()
                .context("start record bundle")?,
            row["record"]["id"].as_str().context("start record path")?,
            row["before"].as_str().context("start prior state")?,
            row["after"].as_str().context("start resulting state")?,
        )?;
    }
    for row in result["findings"]
        .as_array()
        .context("start report findings")?
    {
        writeln!(
            text,
            "  {} · {}",
            row["code"].as_str().context("start finding code")?,
            row["reason"].as_str().context("start finding reason")?,
        )?;
        if let Some(record) = row
            .get("record")
            .or_else(|| row["selection"].get("selector"))
        {
            let id = row["planning_id"]
                .as_str()
                .or_else(|| record["planning_id"].as_str());
            let path = record["id"].as_str();
            let bundle = record["bundle"].as_str().context("start finding bundle")?;
            write!(
                text,
                "    {bundle}:{}",
                path.or(id).context("start finding identity")?
            )?;
            if let Some(id) = id.filter(|_| path.is_some()) {
                write!(text, " · {id}")?;
            }
            if let Some(state) = row["state"].as_str() {
                write!(text, " · {state}")?;
            }
            text.push('\n');
        }
    }
    if let Some(base) = result["base"].as_str() {
        writeln!(text, "Base {base}")?;
    }
    Ok(text)
}
