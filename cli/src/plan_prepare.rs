use crate::UsageError;
use crate::plan_available::compile_availability;
use crate::plan_check::{OverlapStatus, WriteComparison};
use crate::plan_context::{TextPresentation, compile_context, format_context};
use crate::plan_exchange::{ExecutionInput, ResourceClassification};
use crate::plan_parallel::{
    ExecutionEvidence, Finding, InconsistentPrerequisites, Status, assess_indexed_candidate,
    comparison_namespace, observation_selectors,
};
use crate::plan_publish::Base;
use crate::plan_read::{
    AncestryIssue, ConceptIdentity, GraphAcquisition, PlanningGraph, PreparationRead,
    RecordSelection, RecordType, State,
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

const DUPLICATE_SELECTION: UsageError =
    UsageError("prepare-dispatch selectors resolve to the same WorkItem more than once");

struct Item {
    selection: Value,
    identity: Option<ConceptIdentity>,
    status: Status,
    findings: Vec<Value>,
    context: Option<Value>,
}

impl Item {
    fn record(&self) -> &Value {
        self.selection
            .get("record")
            .unwrap_or(&self.selection["selector"])
    }

    fn finding(&mut self, code: &str, status: Status, reason: &str, detail: Value) {
        self.status = self.status.max(status);
        self.findings
            .push(json!({"code": code, "status": status, "reason": reason, "detail": detail}));
    }

    fn into_report(mut self) -> Value {
        let mut report = json!({"record": self.record(), "status": self.status});
        report["findings"] = Value::Array(self.findings);
        if let Some(id) = self.selection.get("planning_id") {
            report["planning_id"] = id.clone();
        }
        if let Some(context) = &mut self.context {
            report["scope"] = context["scope"].take();
            if let Some(compiled) = context["result"].get_mut("context") {
                report["context"] = compiled.take();
            }
        }
        report
    }
}

pub(crate) fn assess_request(cwd: &Path, request: &Value) -> Result<Value> {
    let requested = request["scope"]
        .as_array()
        .context("normalized preparation scope")?;
    let bundle = requested
        .iter()
        .find_map(|entry| entry["bundle"].as_str())
        .context("normalized Planning bundle")?;
    let input = &request["input"];
    let selected = input["records"]
        .as_array()
        .context("normalized selected records")?;
    let execution = input
        .get("execution")
        .map(ExecutionInput::deserialize)
        .transpose()?;
    let kinds = input
        .get("resource_kinds")
        .map(Vec::<ResourceClassification>::deserialize)
        .transpose()?
        .unwrap_or_default();
    let dispositions = input["prerequisite_dispositions"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let execution_selectors = observation_selectors(execution.as_ref())?;
    let selectors: Vec<_> = selected
        .iter()
        .chain(
            dispositions
                .iter()
                .flat_map(|row| [&row["dependent"], &row["prerequisite"]]),
        )
        .chain(execution_selectors.iter())
        .collect();

    let reader = match PreparationRead::open(cwd, bundle)? {
        Ok(reader) => reader,
        Err(error) => {
            return unavailable(bundle, selected, execution.as_ref(), &format!("{error:#}"));
        }
    };
    // Discover the native validation scope before the authoritative readiness and brief reads.
    // Keep the native error itself so its kind remains available to the caller.
    let (bundles, opened) = match reader.validation_bundles() {
        Ok(bundles) => {
            let digest = reader.open_guard(&bundles);
            (bundles, digest)
        }
        Err(error) => (Vec::new(), Err(error)),
    };
    let GraphAcquisition {
        mut scope,
        graph,
        bundle_root,
    } = reader.graph(&selectors);
    let namespace = comparison_namespace(cwd, requested, bundle_root.as_deref(), &mut scope)?;
    let comparison = WriteComparison::new(namespace.as_deref(), &kinds);
    let (execution_evidence, mut findings) =
        ExecutionEvidence::resolve(&graph, execution.as_ref())?;

    let selections: Vec<_> = selected
        .iter()
        .map(|selector| graph.resolve(selector, &[RecordType::WorkItem]))
        .collect();
    let mut identities = BTreeSet::new();
    for selection in &selections {
        if let Some(identity) = selection.record()
            && !identities.insert(identity.clone())
        {
            if let Err(error) = reader.verify() {
                return unavailable(bundle, selected, execution.as_ref(), &format!("{error:#}"));
            }
            return Err(DUPLICATE_SELECTION.into());
        }
    }
    let mut available = compile_availability(&graph, scope, None, dispositions, Some(&identities))?;
    scope = available["scope"].take();
    if let Value::Array(observed) = available["result"]["findings"].take() {
        findings.extend(observed);
    }
    let prerequisite_rows = rows(&available["result"]["work_items"])
        .map(|row| Ok((ConceptIdentity::deserialize(&row["work_item"])?, row)))
        .collect::<Result<BTreeMap<ConceptIdentity, _>>>()?;

    let candidates = Candidates {
        graph: &graph,
        prerequisites: &prerequisite_rows,
        inconsistent: &InconsistentPrerequisites::index(&graph),
        execution: &execution_evidence,
        comparison: &comparison,
        namespace_known: namespace.is_some(),
    };
    let mut items = selections
        .into_iter()
        .map(|selection| candidates.assess(selection))
        .collect::<Result<Vec<_>>>()?;
    // Only a WorkItem with a readiness row can be Ready.
    let contexts = reader.contexts(
        &graph,
        items.iter().filter_map(|item| {
            let identity = item.identity.as_ref()?;
            let row = prerequisite_rows.get(identity)?;
            (item.status == Status::Ready).then_some((&item.selection, identity, *row))
        }),
    );
    let mut contexts = match contexts {
        Ok(contexts) => contexts,
        Err(error) => {
            return unavailable(bundle, selected, execution.as_ref(), &format!("{error:#}"));
        }
    };
    let base = opened.and_then(|digest| {
        let sources = reader.validation_sources(&bundles)?;
        ensure!(
            sources.unavailable.is_empty(),
            "Cannot establish the native reference-validation sources: {}",
            json!(sources.unavailable)
        );
        reader.verify_guard(&bundles, &digest)?;
        Ok((digest, sources.examined))
    });
    // A failed scoped guard alone cannot distinguish a Planning change from Product scope drift.
    if let Err(error) = reader.verify() {
        return unavailable(bundle, selected, execution.as_ref(), &format!("{error:#}"));
    }

    for item in &mut items {
        if let Some(context) = item.identity.as_ref().and_then(|id| contexts.remove(id)) {
            let compiled = compile_context(context)?;
            merge_scope(&mut scope, &compiled["scope"]);
            if compiled["scope"]["complete"] != true {
                let detail = json!({
                    "selection": compiled["result"]["selection"],
                    "readings": rows(&compiled["result"]["context"]["reading"])
                        .filter(|reading| reading["status"] == "unavailable").collect::<Vec<_>>(),
                });
                item.finding(
                    "context-incomplete",
                    Status::Unknown,
                    "The selected WorkItem context is incomplete.",
                    detail,
                );
            }
            item.context = Some(compiled);
        }
    }
    let any_ready = items.iter().any(|item| item.status == Status::Ready);
    let base = match base {
        Ok((digest, examined)) => {
            for target in &bundles {
                insert_unique(&mut scope["requested"], json!({"bundle": target}));
            }
            for source in examined {
                insert_unique(&mut scope["examined"], source);
            }
            if any_ready {
                Some(Base::new(bundle, bundles.clone(), digest).encode()?)
            } else {
                None
            }
        }
        Err(error) => {
            let reason = format!("{error:#}");
            findings.push(baseline_finding(&reason));
            scope["complete"] = json!(false);
            for target in bundles
                .iter()
                .map(String::as_str)
                .chain(bundles.is_empty().then_some(bundle))
            {
                insert_unique(&mut scope["requested"], json!({"bundle": target}));
                insert_unique(
                    &mut scope["unavailable"],
                    json!({
                        "bundle": target, "reason": reason, "evidence": "Reference-validation baseline.",
                    }),
                );
            }
            None
        }
    };
    Ok(report(scope, items, findings, base, |left, right| {
        let resources = |identity: &ConceptIdentity| {
            graph
                .records
                .get(identity)
                .and_then(|record| record.write_resources.as_deref())
        };
        let overlap = comparison.compare(resources(left), resources(right));
        let (code, status, reason) = match overlap.status {
            OverlapStatus::PossibleOverlap => (
                "write-overlap",
                Status::Blocked,
                "The selected WorkItems have overlapping declared writes.",
            ),
            OverlapStatus::Unknown => (
                "write-compatibility-unknown",
                Status::Unknown,
                "The selected WorkItems' write compatibility is unresolved.",
            ),
            OverlapStatus::NoDeclaredOverlap => return None,
        };
        Some((
            status,
            json!({"code": code, "status": status, "reason": reason,
            "left": left, "right": right, "overlap": overlap}),
        ))
    }))
}

/// The shared evidence for assessing each selected WorkItem.
struct Candidates<'a> {
    graph: &'a PlanningGraph,
    prerequisites: &'a BTreeMap<ConceptIdentity, &'a Value>,
    inconsistent: &'a InconsistentPrerequisites<'a>,
    execution: &'a ExecutionEvidence<'a>,
    comparison: &'a WriteComparison<'a>,
    namespace_known: bool,
}

impl Candidates<'_> {
    fn assess(&self, selection: RecordSelection) -> Result<Item> {
        let mut item = Item {
            identity: selection.record().cloned(),
            selection: json!(selection),
            status: Status::Ready,
            findings: Vec::new(),
            context: None,
        };
        let Some(identity) = item.identity.clone() else {
            item.finding(
                "unresolved-work-item",
                Status::Unknown,
                selection
                    .reason()
                    .unwrap_or("The requested WorkItem could not be resolved."),
                item.selection.clone(),
            );
            for fact in self
                .execution
                .assess_unresolved_selector(selection.selector())?
            {
                item.status = item.status.max(fact.status);
                item.findings.push(json!(fact));
            }
            return Ok(item);
        };
        let graph = self.graph;
        let record = graph
            .records
            .get(&identity)
            .context("The resolved WorkItem is missing from the Planning graph")?;
        if let Some(row) = self.prerequisites.get(&identity) {
            // Context preparation reads the same row later, so the report keeps a copy.
            let candidate = assess_indexed_candidate(
                graph,
                self.inconsistent,
                (*row).clone(),
                self.execution,
                self.comparison,
                self.namespace_known,
            )?;
            item.status = candidate.status;
            item.findings
                .extend(candidate.findings.into_iter().map(Finding::into_value));
        } else {
            let (status, reason) = if record.state.is_some() {
                (
                    Status::Blocked,
                    "The selected WorkItem is no longer Planned.",
                )
            } else {
                (
                    Status::Unknown,
                    "The selected WorkItem's recorded state is unavailable.",
                )
            };
            item.finding(
                "recorded-state",
                status,
                reason,
                json!({"recorded_state": record.state}),
            );
            for fact in self.execution.assess_candidate(
                &identity,
                record.write_resources.as_deref(),
                self.comparison,
                self.namespace_known,
            ) {
                item.status = item.status.max(fact.status);
                item.findings.push(json!(fact));
            }
        }
        assess_ancestry(&mut item, graph, &identity)?;
        Ok(item)
    }
}

fn assess_ancestry(
    item: &mut Item,
    graph: &PlanningGraph,
    identity: &ConceptIdentity,
) -> Result<()> {
    let ancestry = graph.ancestry(identity);
    for &owner in ancestry.owners() {
        let state = graph
            .records
            .get(owner)
            .context("An established owner is missing from the Planning graph")?
            .state;
        match state {
            Some(state @ (State::Done | State::Cancelled)) => item.finding(
                "terminal-owner",
                Status::Blocked,
                "An owning Increment is in a terminal state.",
                json!({"record": owner, "state": state}),
            ),
            None => item.finding(
                "unresolved-owner-state",
                Status::Unknown,
                "An owning Increment's recorded state is unavailable.",
                json!(owner),
            ),
            Some(State::Planned | State::Active) => {}
        }
    }
    match ancestry.issue {
        None => {}
        Some(AncestryIssue::Undeclared) => item.finding(
            "unresolved-owner",
            Status::Unknown,
            "The owning Increment could not be established.",
            json!(ancestry.last()),
        ),
        Some(AncestryIssue::Unestablished(edge) | AncestryIssue::Cycle(edge)) => item.finding(
            "unresolved-owner",
            Status::Unknown,
            "The current ownership chain is incomplete or cyclic.",
            json!(edge),
        ),
    }
    Ok(())
}

fn unavailable(
    bundle: &str,
    selected: &[Value],
    execution: Option<&ExecutionInput>,
    reason: &str,
) -> Result<Value> {
    let GraphAcquisition { scope, graph, .. } = GraphAcquisition::unavailable(bundle, reason);
    let (evidence, _) = ExecutionEvidence::resolve(&graph, execution)?;
    let candidates = Candidates {
        graph: &graph,
        prerequisites: &BTreeMap::new(),
        inconsistent: &InconsistentPrerequisites::index(&graph),
        execution: &evidence,
        comparison: &WriteComparison::new(None, &[]),
        namespace_known: false,
    };
    let items = selected
        .iter()
        .map(|selector| candidates.assess(graph.resolve(selector, &[RecordType::WorkItem])))
        .collect::<Result<_>>()?;
    Ok(report(
        scope,
        items,
        vec![baseline_finding(reason)],
        None,
        |_, _| None,
    ))
}

fn baseline_finding(reason: &str) -> Value {
    json!({"code": "baseline-unavailable", "status": "unknown",
        "reason": format!("No verified preparation base is available. {reason}")})
}

fn report(
    scope: Value,
    items: Vec<Item>,
    findings: Vec<Value>,
    base: Option<String>,
    mut pair: impl FnMut(&ConceptIdentity, &ConceptIdentity) -> Option<(Status, Value)>,
) -> Value {
    let mut status = Status::Ready;
    let mut batch_findings = Vec::new();
    for (index, item) in items.iter().enumerate() {
        status = status.max(item.status);
        if item.status != Status::Ready {
            batch_findings.push(json!({
                "code": "individual-status", "status": item.status, "record": item.record(),
                "reason": "A selected WorkItem has unresolved or blocked individual readiness.",
            }));
        }
        for other in &items[index + 1..] {
            if let (Some(left), Some(right)) = (&item.identity, &other.identity)
                && let Some((pair_status, finding)) = pair(left, right)
            {
                status = status.max(pair_status);
                batch_findings.push(finding);
            }
        }
    }
    let mut result = json!({
        "batch": {
            "records": items.iter().map(Item::record).collect::<Vec<_>>(),
            "status": status,
        },
    });
    result["batch"]["findings"] = Value::Array(batch_findings);
    result["items"] = items.into_iter().map(Item::into_report).collect();
    if !findings.is_empty() {
        result["findings"] = Value::Array(findings);
    }
    if let Some(base) = base {
        result["base"] = json!(base);
    }
    let mut report = json!({"operation": "prepare-dispatch"});
    report["scope"] = scope;
    report["result"] = result;
    report
}

fn rows(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn insert_unique(array: &mut Value, value: Value) {
    let array = array.as_array_mut().expect("report scope array");
    if !array.contains(&value) {
        array.push(value);
    }
}

fn merge_scope(scope: &mut Value, observed: &Value) {
    if observed["complete"] != true {
        scope["complete"] = json!(false);
    }
    for key in ["requested", "examined", "unavailable"] {
        for row in rows(&observed[key]) {
            insert_unique(&mut scope[key], row.clone());
        }
    }
}

pub(crate) fn format_prepare(report: &Value, presentation: TextPresentation) -> Result<String> {
    let scope = &report["scope"];
    let result = &report["result"];
    let mut out = String::from("Prepare dispatch\n");
    writeln!(
        out,
        "Scope {}",
        if scope["complete"] == true {
            "complete"
        } else {
            "incomplete"
        }
    )?;
    for name in ["requested", "examined", "unavailable"] {
        for row in rows(&scope[name]) {
            writeln!(out, "  {name} {row}")?;
        }
    }
    writeln!(out, "Batch {}", label(&result["batch"]["status"]))?;
    for finding in rows(&result["batch"]["findings"]).chain(rows(&result["findings"])) {
        write_finding(&mut out, finding)?;
    }
    for item in rows(&result["items"]) {
        writeln!(
            out,
            "\n{} · {} · {}",
            label(&item["planning_id"]),
            label(&item["status"]),
            item["record"]
        )?;
        for finding in rows(&item["findings"]) {
            write_finding(&mut out, finding)?;
        }
        if let Some(context) = item.get("context") {
            out.push_str(&format_context(&json!({"scope": item["scope"], "result": {
                "selection": { "selector": {"bundle": item["record"]["bundle"], "id": item["record"]["id"]},
                    "status": "resolved", "record": item["record"], "planning_id": item["planning_id"] },
                "context": context,
            }}), presentation)?);
        }
    }
    if let Some(base) = result["base"].as_str() {
        writeln!(out, "\nPreparation base {base}")?;
    }
    let items = rows(&result["items"]).count();
    writeln!(
        out,
        "\nEnd of dispatch preparation · {items} {}",
        if items == 1 { "item" } else { "items" }
    )?;
    Ok(out)
}

fn write_finding(out: &mut String, finding: &Value) -> Result<()> {
    writeln!(
        out,
        "  {} · {}",
        label(&finding["code"]),
        label(&finding["reason"])
    )?;
    for key in ["evidence", "detail", "record", "left", "right", "overlap"] {
        if let Some(value) = finding.get(key) {
            writeln!(out, "    {key} {value}")?;
        }
    }
    Ok(())
}

fn label(value: &Value) -> &str {
    value.as_str().unwrap_or("")
}
