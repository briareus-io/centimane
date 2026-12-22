use crate::plan_read::{
    AncestryIssue, ConceptIdentity, EdgeKind, PlanningEdge, PlanningGraph, Prerequisite,
    RecordSelection, RecordType, State, read_graph,
};
use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
enum Disposition {
    Met,
    Unmet,
    Unknown,
}

#[derive(Serialize)]
struct PathFinding<'a> {
    disposition: Disposition,
    reason: String,
    chain: Vec<PlanningEdge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    read: Option<ConceptIdentity>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    observations: Vec<&'a Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recorded_state: Option<State>,
    /// What the findings below this one, which a reused expansion omits, contain.
    #[serde(skip)]
    below: Below,
    #[serde(skip)]
    closes_path: bool,
}

impl PathFinding<'_> {
    fn new(disposition: Disposition, reason: impl Into<String>, path: &FindingPath) -> Self {
        Self {
            disposition,
            reason: reason.into(),
            chain: if path.sources.is_none() {
                path.edges.clone()
            } else {
                Vec::new()
            },
            read: None,
            observations: Vec::new(),
            recorded_state: None,
            below: Below::default(),
            closes_path: path.closes_path(),
        }
    }

    /// Whether the chain returns to a record it has already passed.
    fn closed(&self) -> bool {
        self.closes_path
            || self
                .chain
                .last()
                .is_some_and(|last| self.chain.iter().any(|previous| previous.from == last.to))
    }
}

/// Keep only the current chain when the caller needs dispositions without path evidence.
/// Track its sources with counts because inherited ownership can repeat a source.
struct FindingPath {
    edges: Vec<PlanningEdge>,
    sources: Option<BTreeMap<ConceptIdentity, usize>>,
}

impl FindingPath {
    fn new(detailed: bool) -> Self {
        Self {
            edges: Vec::new(),
            sources: (!detailed).then(BTreeMap::new),
        }
    }

    fn push(&mut self, edge: PlanningEdge) {
        if let Some(sources) = &mut self.sources {
            *sources.entry(edge.from.clone()).or_default() += 1;
        }
        self.edges.push(edge);
    }

    fn pop(&mut self) {
        let edge = self.edges.pop().expect("pushed path edge");
        if let Some(sources) = &mut self.sources {
            let count = sources.get_mut(&edge.from).expect("pushed path source");
            *count -= 1;
            if *count == 0 {
                sources.remove(&edge.from);
            }
        }
    }

    fn truncate(&mut self, depth: usize) {
        while self.edges.len() > depth {
            self.pop();
        }
    }

    fn closes_path(&self) -> bool {
        self.sources.as_ref().is_some_and(|sources| {
            self.edges
                .last()
                .is_some_and(|edge| sources.contains_key(&edge.to))
        })
    }
}

/// Whether the findings below a pending record include a closed chain or an unmet finding.
#[derive(Clone, Copy, Default)]
struct Below {
    cycle: bool,
    unmet: bool,
}

type Observations<'a> = BTreeMap<PlanningEdge, Vec<&'a Value>>;

/// A pending record's expansion within one row: the record, whether it was reached through its
/// owner's `needs-member-outcome` edge, and the records on the current path in its cycle
/// component. Two arrivals with the same key produce the same findings below the record apart
/// from their chain prefixes, because nothing it reaches lies on the path outside that component.
type ExpansionKey = (ConceptIdentity, bool, Vec<ConceptIdentity>);

/// The disposition, reason and summary of findings below each pending record whose
/// prerequisites a row's walk has already followed.
type Expanded = BTreeMap<ExpansionKey, (Disposition, String, Below)>;

/// The strongly connected component of each record that lies on a cycle of the steps an
/// assessment can follow: effective prerequisites and Increment members. Records on no cycle
/// are absent. The steps include every one a walk can take, so a walk cycle stays within one
/// component.
fn cycle_components(graph: &PlanningGraph) -> BTreeMap<ConceptIdentity, usize> {
    let records: Vec<_> = graph.records.keys().collect();
    let index: BTreeMap<_, _> = records
        .iter()
        .enumerate()
        .map(|(position, record)| (*record, position))
        .collect();
    let successors: Vec<Vec<usize>> = records
        .iter()
        .map(|record| {
            let prerequisites = graph.effective_prerequisites(record);
            let members = graph.members.get(*record).into_iter().flatten();
            prerequisites
                .iter()
                .map(|prerequisite| prerequisite.target)
                .chain(members)
                .filter_map(|target| index.get(target).copied())
                .collect()
        })
        .collect();
    // Iterative Tarjan: `order` holds discovery numbers and `low` the lowest reachable one.
    let count = records.len();
    let (mut order, mut low) = (vec![usize::MAX; count], vec![0; count]);
    let (mut on_stack, mut stack, mut next) = (vec![false; count], Vec::new(), 0);
    let mut components = BTreeMap::new();
    for start in 0..count {
        if order[start] != usize::MAX {
            continue;
        }
        let mut frames = vec![(start, 0)];
        order[start] = next;
        low[start] = next;
        next += 1;
        stack.push(start);
        on_stack[start] = true;
        while let Some(&mut (node, ref mut edge)) = frames.last_mut() {
            if let Some(&target) = successors[node].get(*edge) {
                *edge += 1;
                if order[target] == usize::MAX {
                    order[target] = next;
                    low[target] = next;
                    next += 1;
                    stack.push(target);
                    on_stack[target] = true;
                    frames.push((target, 0));
                } else if on_stack[target] {
                    low[node] = low[node].min(order[target]);
                }
                continue;
            }
            frames.pop();
            if let Some(&(parent, _)) = frames.last() {
                low[parent] = low[parent].min(low[node]);
            }
            if low[node] == order[node] {
                let mut component = Vec::new();
                while let Some(member) = stack.pop() {
                    on_stack[member] = false;
                    component.push(member);
                    if member == node {
                        break;
                    }
                }
                if component.len() > 1 || successors[node].contains(&node) {
                    for member in component {
                        components.insert(records[member].clone(), node);
                    }
                }
            }
        }
    }
    components
}

/// The path findings a row reports. A finding for the WorkItem's own declared or inherited
/// prerequisite, or one with supplied observations, is always kept. A deeper finding is kept
/// only for the first path, in walk order, to its target with that disposition and reason.
fn reported(facts: Vec<PathFinding<'_>>) -> Vec<PathFinding<'_>> {
    fn own(fact: &PathFinding<'_>) -> bool {
        fact.chain
            .iter()
            .position(|edge| edge.kind != EdgeKind::PartOf)
            .is_none_or(|index| index + 1 == fact.chain.len())
    }
    fn key<'f>(fact: &'f PathFinding<'_>) -> (Option<&'f ConceptIdentity>, Disposition, &'f str) {
        (
            fact.chain.last().map(|edge| &edge.to),
            fact.disposition,
            fact.reason.as_str(),
        )
    }
    let mut seen: BTreeSet<_> = facts.iter().filter(|fact| own(fact)).map(key).collect();
    let keep: Vec<_> = facts
        .iter()
        .map(|fact| own(fact) || !fact.observations.is_empty() || seen.insert(key(fact)))
        .collect();
    facts
        .into_iter()
        .zip(keep)
        .filter_map(|(fact, keep)| keep.then_some(fact))
        .collect()
}

/// `unmet` when any path finding is unmet, otherwise `unknown` when any is unknown, else `met`.
fn overall(facts: &[PathFinding<'_>]) -> Disposition {
    if facts
        .iter()
        .any(|fact| fact.disposition == Disposition::Unmet)
    {
        Disposition::Unmet
    } else if facts
        .iter()
        .any(|fact| fact.disposition == Disposition::Unknown)
    {
        Disposition::Unknown
    } else {
        Disposition::Met
    }
}

pub(crate) fn assess_request(cwd: &Path, request: &Value) -> Result<Value> {
    let bundle = request["scope"][0]["bundle"]
        .as_str()
        .context("normalized Planning scope")?;
    let input = &request["input"];
    let increment = input.get("increment");
    let record = input.get("record");
    let dispositions = input["prerequisite_dispositions"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let selectors: Vec<_> = increment
        .into_iter()
        .chain(record)
        .chain(
            dispositions
                .iter()
                .flat_map(|row| [&row["dependent"], &row["prerequisite"]]),
        )
        .collect();
    let acquired = read_graph(cwd, bundle, &selectors)?;
    let view = match (record, input["compact"] == true) {
        (Some(record), _) => AvailabilityView::Record(record),
        (None, true) => AvailabilityView::Compact,
        (None, false) => AvailabilityView::Full,
    };
    compile_view(
        &acquired.graph,
        acquired.scope,
        increment,
        dispositions,
        view,
    )
}

pub(crate) fn compile_available(
    graph: &PlanningGraph,
    scope: Value,
    increment: Option<&Value>,
    dispositions: &[Value],
) -> Result<Value> {
    compile_availability(graph, scope, increment, dispositions, None)
}

#[derive(Clone, Copy)]
enum AvailabilityView<'a> {
    Full,
    Compact,
    Record(&'a Value),
    Dispatch(&'a BTreeSet<ConceptIdentity>),
}

pub(crate) fn compile_availability(
    graph: &PlanningGraph,
    scope: Value,
    increment: Option<&Value>,
    dispositions: &[Value],
    selected: Option<&BTreeSet<ConceptIdentity>>,
) -> Result<Value> {
    compile_view(
        graph,
        scope,
        increment,
        dispositions,
        selected.map_or(AvailabilityView::Full, AvailabilityView::Dispatch),
    )
}

fn compile_view(
    graph: &PlanningGraph,
    mut scope: Value,
    increment: Option<&Value>,
    dispositions: &[Value],
    view: AvailabilityView<'_>,
) -> Result<Value> {
    let (observations, observation_findings) = resolve_observations(graph, dispositions);
    let mut result = json!({"work_items": []});
    let selection = match view {
        AvailabilityView::Record(record) => {
            result["view"] = json!("record");
            Some(graph.resolve(record, &[RecordType::WorkItem]))
        }
        _ => increment.map(|value| graph.resolve(value, &[RecordType::Increment])),
    };
    let selected_record = selection.as_ref().and_then(RecordSelection::record);
    if selection
        .as_ref()
        .is_some_and(|selection| selection.status() == "unresolved")
    {
        scope["complete"] = json!(false);
    }
    if matches!(view, AvailabilityView::Compact) {
        result["view"] = json!("compact");
    }
    if selection.is_none() || selected_record.is_some() {
        let assessor = Assessor::new(graph, observations);
        let root = if matches!(view, AvailabilityView::Record(_)) {
            let state = selected_record.and_then(|record| graph.records[record].state);
            result["recorded_state"] = json!(state);
            None
        } else {
            selected_record
        };
        let mut population: Vec<_> = graph
            .records
            .iter()
            .filter(|(identity, record)| {
                record.kind == RecordType::WorkItem
                    && record.state == Some(State::Planned)
                    && record.planning_id.is_some()
                    && match view {
                        AvailabilityView::Record(_) => Some(*identity) == selected_record,
                        AvailabilityView::Dispatch(items) => items.contains(identity),
                        _ => true,
                    }
                    && root.is_none_or(|root| under_increment(graph, identity, root))
            })
            .collect();
        population.sort_by_key(|(identity, record)| (&record.planning_id, *identity));
        let work_items = population
            .into_iter()
            .map(|(identity, record)| {
                let planning_id = record.planning_id.as_deref().expect("filtered WorkItem ID");
                if matches!(view, AvailabilityView::Compact) {
                    json!({
                        "work_item": identity,
                        "planning_id": planning_id,
                        "prerequisites": assessor.disposition(identity),
                    })
                } else {
                    assessor.assess(identity, planning_id)
                }
            })
            .collect::<Vec<_>>();
        if matches!(view, AvailabilityView::Full | AvailabilityView::Compact) {
            let placeholders = placeholders(graph, root, &assessor, &work_items);
            if !placeholders.is_empty() {
                result["needs_planning"] = Value::Array(placeholders);
            }
        }
        result["work_items"] = Value::Array(work_items);
    }
    if let Some(selection) = selection {
        result["selection"] = json!(selection);
    }
    let findings: Vec<_> = graph
        .findings
        .iter()
        .chain(observation_findings.iter())
        .collect();
    if !findings.is_empty() {
        result["findings"] = json!(findings);
    }
    let mut report = json!({"operation": "available-work"});
    report["scope"] = scope;
    report["result"] = result;
    Ok(report)
}

/// Assess the recorded prerequisites of each selected `Planned` WorkItem with a Planning ID,
/// without supplied dispositions. Rows have the shape of `available-work` WorkItem rows.
pub(crate) fn assess_selected(
    graph: &PlanningGraph,
    selected: &BTreeSet<ConceptIdentity>,
) -> BTreeMap<ConceptIdentity, Value> {
    let assessor = Assessor::new(graph, Observations::new());
    selected
        .iter()
        .filter_map(|identity| {
            let record = graph.records.get(identity)?;
            let planning_id = record.planning_id.as_deref()?;
            (record.kind == RecordType::WorkItem && record.state == Some(State::Planned))
                .then(|| (identity.clone(), assessor.assess(identity, planning_id)))
        })
        .collect()
}

/// Reports placeholder Increments: `Planned` Increments whose only open members are other
/// placeholders. A placeholder holds the place of future work in the dependency graph until the
/// Planner details it. Its own effective prerequisites, which it declares or inherits from its
/// owners, inform an advisory estimate of planning timing. Actual need and readiness determine
/// when to detail it.
///
/// - While any of them has not started, the estimate is later.
/// - When all of them are `Done`, or there are none, the estimate is due when a dependent waits on
///   nothing else that is not `Done`, or when no `Planned` WorkItem elsewhere under its parent
///   has its prerequisites met.
/// - When the rest are `Done` and some are `Active`, only the second trigger applies, because a
///   dependent still waits on those prerequisites through the placeholder.
///
/// Dependents are `Planned` WorkItems whose own or inherited prerequisites include the
/// placeholder and `Planned` or `Active` Increments that declare it. A placeholder nested in
/// another placeholder is due when the outer one is, subject to its own gate. The assessment
/// ignores the requested scope, which only selects the reported placeholders.
fn placeholders(
    graph: &PlanningGraph,
    root: Option<&ConceptIdentity>,
    assessor: &Assessor<'_>,
    assessed: &[Value],
) -> Vec<Value> {
    let mut known = BTreeMap::new();
    let mut due = BTreeMap::new();
    let mut ready = None;
    let mut rows = Vec::new();
    for (identity, record) in &graph.records {
        let Some(planning_id) = record.planning_id.as_deref() else {
            continue;
        };
        if !is_placeholder(graph, identity, &mut known, &mut BTreeSet::new())
            || root.is_some_and(|root| root != identity && !under_increment(graph, identity, root))
        {
            continue;
        }
        let needed_by = dependents(assessor, identity);
        let due = placeholder_due(
            assessor,
            identity,
            &mut known,
            &mut due,
            &mut || ready_work_items(graph, assessor, assessed),
            &mut ready,
        );
        let reason = if due {
            "Placeholder Increment without Planned or Active WorkItems; advisory estimate suggests planning now if needed and ready."
        } else {
            "Placeholder Increment without Planned or Active WorkItems; advisory estimate suggests planning later unless needed and ready sooner."
        };
        rows.push(json!({
            "increment": identity, "planning_id": planning_id, "due": due,
            "reason": reason, "needed_by": needed_by,
        }));
    }
    rows.sort_by_key(|row| {
        (
            row["due"] != true,
            row["planning_id"].as_str().map(str::to_owned),
        )
    });
    rows
}

fn is_placeholder(
    graph: &PlanningGraph,
    identity: &ConceptIdentity,
    known: &mut BTreeMap<ConceptIdentity, bool>,
    visiting: &mut BTreeSet<ConceptIdentity>,
) -> bool {
    if let Some(&answer) = known.get(identity) {
        return answer;
    }
    let Some(record) = graph.records.get(identity) else {
        return false;
    };
    if record.kind != RecordType::Increment
        || record.state != Some(State::Planned)
        || !visiting.insert(identity.clone())
    {
        return false;
    }
    let answer = graph.members.get(identity).is_none_or(|members| {
        members.iter().all(
            |member| match graph.records.get(member).and_then(|child| child.state) {
                Some(State::Done | State::Cancelled) => true,
                Some(State::Planned) => is_placeholder(graph, member, known, visiting),
                Some(State::Active) | None => false,
            },
        )
    });
    visiting.remove(identity);
    known.insert(identity.clone(), answer);
    answer
}

/// How far an effective prerequisite has progressed, ordered from settled to not started.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum Stage {
    /// `Done`, or `Cancelled` with a supplied `met` disposition.
    Done,
    /// `Active` and in progress.
    Active,
    /// `Planned`, including a placeholder, `Cancelled` without a `met` disposition, or an
    /// unresolved prerequisite.
    NotStarted,
}

/// The work that waits on `placeholder`. A `Planned` WorkItem row names any owning Increments
/// it inherits the prerequisite from in `inherited_from`. A `Planned` or `Active` Increment that
/// declares the prerequisite has an `increment` row instead of a `work_item` row. A dependent
/// waits only on the placeholder when its other effective prerequisites and the placeholder's
/// own are all `Done`.
fn dependents(assessor: &Assessor<'_>, placeholder: &ConceptIdentity) -> Vec<Value> {
    let graph = assessor.graph;
    let settled = assessor.progress(placeholder) == Stage::Done;
    let mut rows = Vec::new();
    for (dependent, record) in &graph.records {
        let key = match (record.kind, record.state) {
            (RecordType::WorkItem, Some(State::Planned)) => "work_item",
            (RecordType::Increment, Some(State::Planned | State::Active))
                if record.dependencies.contains(placeholder) =>
            {
                "increment"
            }
            _ => continue,
        };
        let prerequisites = graph.effective_prerequisites(dependent);
        let declared: Vec<_> = prerequisites
            .iter()
            .filter(|prerequisite| prerequisite.target == placeholder)
            .collect();
        if declared.is_empty() {
            continue;
        }
        let waits_only = settled
            && assessor.prerequisite_declarations_known(dependent)
            && prerequisites.iter().all(|prerequisite| {
                if prerequisite.target == placeholder {
                    graph.is_verified(prerequisite.declared_by, EdgeKind::DependsOn, placeholder)
                } else {
                    assessor.stage(prerequisite) == Stage::Done
                }
            });
        let mut row = json!({
            key: dependent,
            "planning_id": record.planning_id,
            "waits_only_on_placeholder": waits_only,
        });
        let inherited: Vec<_> = declared
            .iter()
            .filter(|prerequisite| key == "work_item" && prerequisite.inherited())
            .map(|prerequisite| {
                json!({
                    "increment": prerequisite.declared_by,
                    "planning_id": graph.records[prerequisite.declared_by].planning_id,
                })
            })
            .collect();
        if !inherited.is_empty() {
            row["inherited_from"] = json!(inherited);
        }
        rows.push(row);
    }
    rows
}

fn placeholder_due(
    assessor: &Assessor<'_>,
    identity: &ConceptIdentity,
    known: &mut BTreeMap<ConceptIdentity, bool>,
    due: &mut BTreeMap<ConceptIdentity, bool>,
    compute_ready: &mut dyn FnMut() -> Vec<ConceptIdentity>,
    ready: &mut Option<Vec<ConceptIdentity>>,
) -> bool {
    if let Some(&answer) = due.get(identity) {
        return answer;
    }
    due.insert(identity.clone(), false);
    let graph = assessor.graph;
    let progress = assessor.progress(identity);
    let parent = graph
        .records
        .get(identity)
        .and_then(|record| record.parent.as_ref());
    let answer = progress != Stage::NotStarted
        && ((progress == Stage::Done
            && dependents(assessor, identity)
                .iter()
                .any(|row| row["waits_only_on_placeholder"] == true))
            || match parent {
                Some(parent) if is_placeholder(graph, parent, known, &mut BTreeSet::new()) => {
                    placeholder_due(assessor, parent, known, due, compute_ready, ready)
                }
                // A consistent placeholder owns no Planned WorkItems; excluding its subtree also
                // ignores stray work left under a terminal nested Increment.
                Some(parent) => !ready
                    .get_or_insert_with(compute_ready)
                    .iter()
                    .any(|candidate| {
                        under_increment(graph, candidate, parent)
                            && !under_increment(graph, candidate, identity)
                    }),
                None => false,
            });
    due.insert(identity.clone(), answer);
    answer
}

/// Lists every `Planned` WorkItem in the plan whose prerequisites are met, including those it
/// inherits from its owning Increments. Rows already
/// assessed for the report are reused; the rest are assessed once.
fn ready_work_items(
    graph: &PlanningGraph,
    assessor: &Assessor<'_>,
    assessed: &[Value],
) -> Vec<ConceptIdentity> {
    let known: BTreeMap<ConceptIdentity, bool> = assessed
        .iter()
        .filter_map(|row| {
            let identity = ConceptIdentity {
                bundle: row["work_item"]["bundle"].as_str()?.to_owned(),
                id: row["work_item"]["id"].as_str()?.to_owned(),
            };
            Some((identity, row["prerequisites"] == "met"))
        })
        .collect();
    graph
        .records
        .iter()
        .filter(|(identity, record)| {
            record.kind == RecordType::WorkItem
                && record.state == Some(State::Planned)
                && match known.get(*identity) {
                    Some(&met) => met,
                    None => {
                        record.planning_id.is_some()
                            && assessor.disposition(identity) == Disposition::Met
                    }
                }
        })
        .map(|(identity, _)| identity.clone())
        .collect()
}

fn under_increment(graph: &PlanningGraph, child: &ConceptIdentity, root: &ConceptIdentity) -> bool {
    let ancestry = graph.ancestry(child);
    ancestry.owners().contains(&root)
        || matches!(&ancestry.issue, Some(AncestryIssue::Cycle(edge)) if edge.to == *root)
}

fn resolve_observations<'a>(
    graph: &PlanningGraph,
    supplied: &'a [Value],
) -> (Observations<'a>, Vec<Value>) {
    let mut observations: Observations<'_> = BTreeMap::new();
    let mut findings = Vec::new();
    for observation in supplied {
        // The dependent is the record that declares the edge. An Increment's disposition applies
        // to every member that inherits the edge.
        let dependent = graph.resolve(
            &observation["dependent"],
            &[RecordType::WorkItem, RecordType::Increment],
        );
        let prerequisite = graph.resolve(
            &observation["prerequisite"],
            &[RecordType::WorkItem, RecordType::Increment],
        );
        let (Some(from), Some(to)) = (dependent.record(), prerequisite.record()) else {
            findings.push(json!({
                "code": "unresolved-disposition-selector", "observation": observation,
                "dependent": dependent, "prerequisite": prerequisite,
                "reason": "The supplied observation did not resolve both Planning selectors."
            }));
            continue;
        };
        let edge = PlanningEdge {
            from: from.clone(),
            kind: EdgeKind::DependsOn,
            to: to.clone(),
        };
        if !graph.edge_verified(&edge) {
            findings.push(json!({
                "code": "unverified-disposition-edge", "observation": observation, "edge": edge,
                "reason": "The supplied observation does not match an established prerequisite edge."
            }));
            continue;
        }
        observations.entry(edge).or_default().push(observation);
    }
    (observations, findings)
}

struct Assessor<'a> {
    graph: &'a PlanningGraph,
    observations: Observations<'a>,
    cycles: BTreeMap<ConceptIdentity, usize>,
}

impl<'a> Assessor<'a> {
    fn new(graph: &'a PlanningGraph, observations: Observations<'a>) -> Self {
        Self {
            graph,
            observations,
            cycles: cycle_components(graph),
        }
    }

    fn assess(&self, identity: &ConceptIdentity, planning_id: &str) -> Value {
        let facts = self.facts(identity, true);
        let disposition = overall(&facts);
        let mut reasons = Vec::new();
        let mut seen_reasons = BTreeSet::new();
        let mut unmet_reasons = BTreeSet::new();
        let mut read = BTreeSet::new();
        for fact in &facts {
            if fact.disposition != Disposition::Met && seen_reasons.insert(fact.reason.as_str()) {
                reasons.push(fact.reason.as_str());
            }
            if fact.disposition == Disposition::Unmet {
                unmet_reasons.insert(fact.reason.as_str());
            }
            read.extend(fact.read.iter());
        }
        reasons.sort_by_key(|reason| !unmet_reasons.contains(reason));
        let reason = if reasons.is_empty() {
            "All recorded prerequisites are met.".to_owned()
        } else {
            reasons.join(" ")
        };
        let mut row = json!({
            "work_item": identity, "planning_id": planning_id, "prerequisites": disposition,
            "reason": reason, "read": read,
        });
        let facts = reported(facts);
        // A row lists its path findings, or the chain of its only unmet or unknown path.
        if facts.len() > 1
            || facts
                .iter()
                .any(|fact| fact.disposition == Disposition::Met || !fact.observations.is_empty())
        {
            row["findings"] = json!(facts);
        } else {
            row["chains"] = json!(
                facts
                    .iter()
                    .filter(|fact| !fact.chain.is_empty())
                    .map(|fact| &fact.chain)
                    .collect::<Vec<_>>()
            );
        }
        row
    }

    /// The row disposition of a WorkItem, without retaining the chains that explain it.
    fn disposition(&self, identity: &ConceptIdentity) -> Disposition {
        overall(&self.facts(identity, false))
    }

    fn facts(&self, identity: &ConceptIdentity, detailed: bool) -> Vec<PathFinding<'a>> {
        let mut visited = BTreeSet::from([identity.clone()]);
        let mut chain = FindingPath::new(detailed);
        self.follow(identity, &mut chain, &mut visited, &mut Expanded::new())
    }

    fn follow(
        &self,
        source: &ConceptIdentity,
        chain: &mut FindingPath,
        visited: &mut BTreeSet<ConceptIdentity>,
        expanded: &mut Expanded,
    ) -> Vec<PathFinding<'a>> {
        let record = &self.graph.records[source];
        let mut facts = Vec::new();
        if record.invalid_dependency {
            let mut finding = PathFinding::new(
                Disposition::Unknown,
                "A prerequisite declaration cannot be resolved.",
                chain,
            );
            finding.read = Some(source.clone());
            facts.push(finding);
        }
        for target in &record.dependencies {
            let edge = PlanningEdge {
                from: source.clone(),
                kind: EdgeKind::DependsOn,
                to: target.clone(),
            };
            facts.extend(self.visit(edge, chain, visited, expanded));
        }
        // A member reached through its owner's outcome shares the owner's prerequisites, which
        // the owner's own assessment already follows.
        let reached_as_member = chain
            .edges
            .last()
            .is_some_and(|edge| edge.kind == EdgeKind::NeedsMemberOutcome && edge.to == *source);
        if !reached_as_member {
            facts.extend(self.inherited(source, chain, visited, expanded));
        }
        if record.kind == RecordType::Increment {
            if !self.graph.population_complete || !self.graph.edges_complete {
                let mut finding = PathFinding::new(
                    Disposition::Unknown,
                    "Member outcome coverage for the Increment is incomplete.",
                    chain,
                );
                finding.read = Some(source.clone());
                facts.push(finding);
            }
            if let Some(members) = self.graph.members.get(source) {
                for member in members {
                    let edge = PlanningEdge {
                        from: source.clone(),
                        kind: EdgeKind::NeedsMemberOutcome,
                        to: member.clone(),
                    };
                    facts.extend(self.visit(edge, chain, visited, expanded));
                }
            }
        }
        facts
    }

    /// Follows the prerequisites that each owning Increment of `source` declares. Each chain
    /// shows the `part-of` path from `source` to the declaring owner before its `depends-on`
    /// edge.
    fn inherited(
        &self,
        source: &ConceptIdentity,
        chain: &mut FindingPath,
        visited: &mut BTreeSet<ConceptIdentity>,
        expanded: &mut Expanded,
    ) -> Vec<PathFinding<'a>> {
        let graph = self.graph;
        let ancestry = graph.ancestry(source);
        let depth = chain.edges.len();
        let mut facts = Vec::new();
        for pair in ancestry.chain.windows(2) {
            let (member, owner) = (pair[0], pair[1]);
            chain.push(PlanningEdge {
                from: member.clone(),
                kind: EdgeKind::PartOf,
                to: owner.clone(),
            });
            let record = &graph.records[owner];
            let label = record.planning_id.as_deref().unwrap_or(&owner.id);
            if record.invalid_dependency {
                let mut finding = PathFinding::new(
                    Disposition::Unknown,
                    format!(
                        "A prerequisite declaration of owning Increment {label} cannot be resolved."
                    ),
                    chain,
                );
                finding.read = Some(owner.clone());
                facts.push(finding);
            }
            for target in &record.dependencies {
                let edge = PlanningEdge {
                    from: owner.clone(),
                    kind: EdgeKind::DependsOn,
                    to: target.clone(),
                };
                let mut found = self.visit(edge, chain, visited, expanded);
                // Name the declaring owner only on the assessed WorkItem's own inherited edge.
                // The first finding is the one for that edge; deeper findings explain why its
                // target is pending, and their chains show any inheritance further along.
                if depth == 0
                    && let Some(direct) = found.first_mut()
                {
                    direct.reason = format!("{} Inherited from {label}.", direct.reason);
                }
                facts.extend(found);
            }
        }
        let unestablished = match &ancestry.issue {
            Some(AncestryIssue::Unestablished(edge)) if self.may_declare(&edge.to) => {
                chain.push(edge.clone());
                Some(edge.to.clone())
            }
            Some(AncestryIssue::Undeclared) if self.unreadable_owner(ancestry.last()) => {
                Some(ancestry.last().clone())
            }
            _ => None,
        };
        if let Some(record) = unestablished {
            let mut finding = PathFinding::new(
                Disposition::Unknown,
                "Ownership is not established, so inherited prerequisites are unknown.",
                chain,
            );
            finding.read = Some(record);
            facts.push(finding);
        }
        chain.truncate(depth);
        facts
    }

    /// How far one effective prerequisite has progressed, using supplied dispositions for its
    /// declared edge.
    fn stage(&self, prerequisite: &Prerequisite<'_>) -> Stage {
        let edge = PlanningEdge {
            from: prerequisite.declared_by.clone(),
            kind: EdgeKind::DependsOn,
            to: prerequisite.target.clone(),
        };
        if !self.graph.edge_verified(&edge) {
            return Stage::NotStarted;
        }
        let supplied = self.observations.get(&edge).map_or(&[][..], Vec::as_slice);
        let has = |disposition: &str| {
            supplied
                .iter()
                .any(|observation| observation["disposition"] == disposition)
        };
        let state = self
            .graph
            .records
            .get(prerequisite.target)
            .and_then(|record| record.state);
        match state {
            Some(State::Done) if !has("unmet") => Stage::Done,
            Some(State::Cancelled) if has("met") && !has("unmet") => Stage::Done,
            Some(State::Active) => Stage::Active,
            _ => Stage::NotStarted,
        }
    }

    /// The least progressed of the record's effective prerequisites, or `Done` without any.
    fn progress(&self, record: &ConceptIdentity) -> Stage {
        if !self.prerequisite_declarations_known(record) {
            return Stage::NotStarted;
        }
        self.graph
            .effective_prerequisites(record)
            .iter()
            .map(|prerequisite| self.stage(prerequisite))
            .max()
            .unwrap_or(Stage::Done)
    }

    /// A missing prerequisite may still gate planning even when there are no usable edges.
    fn prerequisite_declarations_known(&self, record: &ConceptIdentity) -> bool {
        let ancestry = self.graph.ancestry(record);
        let owners_known = match &ancestry.issue {
            None => true,
            Some(AncestryIssue::Unestablished(edge)) => !self.may_declare(&edge.to),
            Some(AncestryIssue::Undeclared) => !self.unreadable_owner(ancestry.last()),
            Some(AncestryIssue::Cycle(_)) => false,
        };
        owners_known
            && ancestry
                .chain
                .iter()
                .all(|id| !self.graph.records[*id].invalid_dependency)
    }

    /// Whether a declared owner that was not established, or an owner it declares in turn, may
    /// supply prerequisites to its members. An owner absent from a completely delivered
    /// population supplies none.
    fn may_declare(&self, owner: &ConceptIdentity) -> bool {
        let mut seen = BTreeSet::new();
        let mut current = Some(owner);
        while let Some(identity) = current {
            if !seen.insert(identity) {
                return false;
            }
            let Some(record) = self.graph.records.get(identity) else {
                return !self.graph.records_complete;
            };
            if !record.dependencies.is_empty() || record.invalid_dependency {
                return true;
            }
            current = record.parent.as_ref();
        }
        false
    }

    /// Whether `record` stores an unusable owner that may supply prerequisites. A record without
    /// an owner declaration inherits nothing.
    fn unreadable_owner(&self, record: &ConceptIdentity) -> bool {
        let graph = self.graph;
        graph.records[record].declares_parent
            && (!graph.records_complete
                || graph.records.values().any(|record| {
                    record.kind == RecordType::Increment
                        && (!record.dependencies.is_empty() || record.invalid_dependency)
                }))
    }

    fn visit(
        &self,
        edge: PlanningEdge,
        chain: &mut FindingPath,
        visited: &mut BTreeSet<ConceptIdentity>,
        expanded: &mut Expanded,
    ) -> Vec<PathFinding<'a>> {
        chain.push(edge.clone());
        let result = if edge.kind == EdgeKind::DependsOn && !self.graph.edge_verified(&edge) {
            let mut fact = PathFinding::new(
                Disposition::Unknown,
                format!("Prerequisite {} could not be resolved.", edge.to.id),
                chain,
            );
            fact.read = Some(edge.to.clone());
            vec![fact]
        } else if !visited.insert(edge.to.clone()) {
            vec![PathFinding::new(
                Disposition::Unknown,
                "The prerequisite chain contains a cycle.",
                chain,
            )]
        } else {
            let result = self.read_outcome(&edge, chain, visited, expanded);
            visited.remove(&edge.to);
            result
        };
        chain.pop();
        result
    }

    fn read_outcome(
        &self,
        edge: &PlanningEdge,
        chain: &mut FindingPath,
        visited: &mut BTreeSet<ConceptIdentity>,
        expanded: &mut Expanded,
    ) -> Vec<PathFinding<'a>> {
        let target = &self.graph.records[&edge.to];
        let label = target.planning_id.as_deref().unwrap_or(&edge.to.id);
        let supplied = self.observations.get(edge).map_or(&[][..], Vec::as_slice);
        let has_met = supplied
            .iter()
            .any(|observation| observation["disposition"] == "met");
        let has_unmet = supplied
            .iter()
            .any(|observation| observation["disposition"] == "unmet");
        let mut read = false;
        let (disposition, reason) = match target.state {
            Some(State::Done) if !has_unmet => (Disposition::Met, format!("{label} is Done.")),
            Some(state @ (State::Planned | State::Active)) if !has_met => (
                Disposition::Unmet,
                format!("{label} is {state} and its outcome is pending."),
            ),
            Some(State::Cancelled) if has_met != has_unmet => {
                let disposition = if has_met {
                    Disposition::Met
                } else {
                    Disposition::Unmet
                };
                (
                    disposition,
                    format!(
                        "{label} is Cancelled and the supplied disposition is {}.",
                        if has_met { "met" } else { "unmet" }
                    ),
                )
            }
            Some(State::Cancelled) if supplied.is_empty() => {
                read = true;
                (
                    Disposition::Unknown,
                    format!("{label} is Cancelled and has no confirmed prerequisite disposition."),
                )
            }
            Some(state) => {
                read = true;
                (
                    Disposition::Unknown,
                    format!("{label} is {state} and the supplied prerequisite evidence conflicts."),
                )
            }
            None => {
                read = true;
                (
                    Disposition::Unknown,
                    format!("{label} has an unavailable recorded state."),
                )
            }
        };
        let mut fact = PathFinding::new(disposition, reason, chain);
        fact.observations = supplied.to_vec();
        fact.recorded_state = target.state;
        if read {
            fact.read = Some(edge.to.clone());
        }
        if disposition != Disposition::Unmet || target.state == Some(State::Cancelled) {
            return vec![fact];
        }
        if target.kind == RecordType::Increment {
            fact.read = Some(edge.to.clone());
        }
        // The row already explains this expansion through an earlier path. Reuse its outcome
        // and summary instead of repeating the findings below it.
        let key = self.expansion_key(edge, visited);
        if let Some((disposition, reason, below)) = expanded.get(&key) {
            fact.disposition = *disposition;
            fact.reason.clone_from(reason);
            fact.below = *below;
            return vec![fact];
        }
        let mut next = self.follow(&edge.to, chain, visited, expanded);
        let below = Below {
            cycle: next
                .iter()
                .any(|finding| finding.closed() || finding.below.cycle),
            unmet: next
                .iter()
                .any(|finding| finding.disposition == Disposition::Unmet || finding.below.unmet),
        };
        if below.cycle && !below.unmet {
            fact.disposition = Disposition::Unknown;
            fact.reason = format!("{label} has a pending outcome in a cyclic prerequisite chain.");
        }
        expanded.insert(key, (fact.disposition, fact.reason.clone(), below));
        fact.below = below;
        next.insert(0, fact);
        next
    }

    fn expansion_key(
        &self,
        edge: &PlanningEdge,
        visited: &BTreeSet<ConceptIdentity>,
    ) -> ExpansionKey {
        let on_path = self
            .cycles
            .get(&edge.to)
            .map_or_else(Vec::new, |component| {
                visited
                    .iter()
                    .filter(|record| self.cycles.get(*record) == Some(component))
                    .cloned()
                    .collect()
            });
        (
            edge.to.clone(),
            edge.kind == EdgeKind::NeedsMemberOutcome,
            on_path,
        )
    }
}

pub(crate) fn format_available(report: &Value) -> Result<String> {
    let result = &report["result"];
    let scope = &report["scope"];
    let compact = result["view"] == "compact";
    let selected = result["view"] == "record";
    let mut output = if compact {
        String::from("Available work (recorded prerequisite dispositions)\n")
    } else {
        String::from("Available work (recorded prerequisites)\n")
    };
    writeln!(
        output,
        "Planning scope {} for {}",
        if scope["complete"] == true {
            "complete"
        } else {
            "incomplete"
        },
        scope["requested"][0]["bundle"]
            .as_str()
            .context("missing report bundle")?
    )?;
    for source in scope["examined"].as_array().into_iter().flatten() {
        if let Some(revision) = source["revision"].as_str() {
            writeln!(
                output,
                "  Examined {} at {revision}",
                source["bundle"].as_str().unwrap_or_default()
            )?;
        } else {
            writeln!(
                output,
                "  Examined {} (working tree)",
                source["bundle"].as_str().unwrap_or_default()
            )?;
        }
    }
    for source in scope["unavailable"].as_array().into_iter().flatten() {
        writeln!(
            output,
            "  Unavailable {}: {}",
            source["bundle"].as_str().unwrap_or_default(),
            source["reason"].as_str().unwrap_or_default()
        )?;
    }
    if let Some(selection) = result.get("selection") {
        let kind = if selected { "WorkItem" } else { "Increment" };
        if selection["status"] == "resolved" {
            writeln!(
                output,
                "{kind} {}  {}",
                selection["planning_id"].as_str().unwrap_or_default(),
                display_record(&selection["record"])
            )?;
        } else {
            writeln!(
                output,
                "{kind} {}  {}  {}",
                selection["selector"]["planning_id"]
                    .as_str()
                    .or_else(|| selection["selector"]["id"].as_str())
                    .unwrap_or_default(),
                selection["status"].as_str().unwrap_or_default(),
                selection["reason"].as_str().unwrap_or_default()
            )?;
            for record in selection["matches"].as_array().into_iter().flatten() {
                writeln!(output, "  Match {}", display_record(record))?;
            }
        }
    }
    let rows = result["work_items"]
        .as_array()
        .context("missing assessed WorkItems")?;
    if rows.is_empty() {
        if selected && result["selection"]["status"] == "resolved" {
            let state = result["recorded_state"].as_str().unwrap_or("unavailable");
            writeln!(
                output,
                "Recorded state {state}. Only Planned WorkItems are assessed."
            )?;
        } else {
            writeln!(output, "No Planned WorkItems were assessed.")?;
        }
    }
    for row in rows {
        if compact {
            writeln!(
                output,
                "{}  {}  {}",
                row["planning_id"].as_str().unwrap_or_default(),
                row["prerequisites"].as_str().unwrap_or_default(),
                display_record(&row["work_item"])
            )?;
            continue;
        }
        writeln!(
            output,
            "{}  {}  {}",
            row["planning_id"].as_str().unwrap_or_default(),
            row["prerequisites"].as_str().unwrap_or_default(),
            row["reason"].as_str().unwrap_or_default()
        )?;
        let row_identity = display_record(&row["work_item"]);
        writeln!(output, "  {row_identity}")?;
        if let Some(findings) = row["findings"].as_array() {
            for finding in findings {
                write!(
                    output,
                    "  {}",
                    finding["disposition"].as_str().unwrap_or_default()
                )?;
                if let Some(state) = finding["recorded_state"].as_str() {
                    write!(output, " (recorded {state})")?;
                }
                writeln!(
                    output,
                    " · {}",
                    finding["reason"].as_str().unwrap_or_default()
                )?;
                write_chain(&mut output, &finding["chain"], "    ")?;
                for observation in finding["observations"].as_array().into_iter().flatten() {
                    writeln!(
                        output,
                        "    Supplied {} from {}",
                        observation["disposition"].as_str().unwrap_or_default(),
                        observation["evidence"].as_str().unwrap_or_default()
                    )?;
                }
            }
        } else {
            for chain in row["chains"].as_array().into_iter().flatten() {
                write_chain(&mut output, chain, "  ")?;
            }
        }
        for record in row["read"].as_array().into_iter().flatten() {
            writeln!(output, "  Read {}", display_record(record))?;
        }
    }
    for row in result["needs_planning"].as_array().into_iter().flatten() {
        writeln!(
            output,
            "Needs planning {}  {}  {}",
            row["planning_id"].as_str().unwrap_or_default(),
            if row["due"] == true { "due" } else { "later" },
            row["reason"].as_str().unwrap_or_default()
        )?;
        writeln!(output, "  {}", display_record(&row["increment"]))?;
        for dependent in row["needed_by"].as_array().into_iter().flatten() {
            write!(
                output,
                "  Needed by {}{}",
                if dependent.get("increment").is_some() {
                    "Increment "
                } else {
                    ""
                },
                dependent["planning_id"].as_str().unwrap_or_default(),
            )?;
            let owners: Vec<_> = dependent["inherited_from"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|owner| owner["planning_id"].as_str())
                .collect();
            if !owners.is_empty() {
                write!(output, " through {}", owners.join(", "))?;
            }
            writeln!(
                output,
                "{}",
                if dependent["waits_only_on_placeholder"] == true {
                    " (waits only on this placeholder)"
                } else {
                    ""
                }
            )?;
        }
    }
    for finding in result["findings"].as_array().into_iter().flatten() {
        write!(
            output,
            "Finding {}",
            finding["code"].as_str().unwrap_or_default()
        )?;
        if finding["record"].is_object() {
            write!(output, " for {}", display_record(&finding["record"]))?;
        }
        if finding["edge"].is_object() {
            write!(
                output,
                " for {} {} {}",
                display_record(&finding["edge"]["from"]),
                finding["edge"]["kind"].as_str().unwrap_or_default(),
                display_record(&finding["edge"]["to"])
            )?;
        }
        if let Some(observation) = finding.get("observation") {
            write!(
                output,
                " for {} depends-on {}",
                display_selector(&observation["dependent"]),
                display_selector(&observation["prerequisite"])
            )?;
            if let (Some(disposition), Some(evidence)) = (
                observation["disposition"].as_str(),
                observation["evidence"].as_str(),
            ) {
                write!(output, " (supplied {disposition} from {evidence})")?;
            }
        }
        writeln!(
            output,
            " · {}",
            finding["reason"].as_str().unwrap_or_default()
        )?;
        for side in ["dependent", "prerequisite"] {
            if let Some(selection) = finding.get(side) {
                write!(
                    output,
                    "  {side} {} · {}",
                    display_selector(&selection["selector"]),
                    selection["status"].as_str().unwrap_or_default()
                )?;
                if let Some(reason) = selection["reason"].as_str() {
                    write!(output, " · {reason}")?;
                }
                if selection["record"].is_object() {
                    write!(output, " ({})", display_record(&selection["record"]))?;
                }
                writeln!(output)?;
                for record in selection["matches"].as_array().into_iter().flatten() {
                    writeln!(output, "    Match {}", display_record(record))?;
                }
            }
        }
    }
    Ok(output)
}

fn write_chain(output: &mut String, chain: &Value, indent: &str) -> Result<()> {
    for edge in chain.as_array().into_iter().flatten() {
        writeln!(
            output,
            "{indent}{} {} {}",
            display_record(&edge["from"]),
            edge["kind"].as_str().unwrap_or_default(),
            display_record(&edge["to"])
        )?;
    }
    Ok(())
}

fn display_selector(selector: &Value) -> String {
    format!(
        "{}:{}",
        selector["bundle"].as_str().unwrap_or_default(),
        selector["planning_id"]
            .as_str()
            .or_else(|| selector["id"].as_str())
            .unwrap_or_default()
    )
}

fn display_record(record: &Value) -> String {
    format!(
        "{}:{}",
        record["bundle"].as_str().unwrap_or_default(),
        record["id"].as_str().unwrap_or_default()
    )
}
