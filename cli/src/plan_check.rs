use crate::plan_exchange::{ResourceClassification, ResourceKind};
use crate::plan_read::{
    ConceptIdentity, EdgeKind, PlanningEdge, PlanningGraph, RecordSelection, RecordType, State,
    qualified_locator, read_graph,
};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fmt::Write;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum OverlapStatus {
    PossibleOverlap,
    Unknown,
    NoDeclaredOverlap,
}

#[derive(Serialize)]
pub(crate) struct Overlap {
    pub status: OverlapStatus,
    pub matches: Vec<Value>,
    pub unknowns: Vec<Value>,
    pub exclusions: Vec<Value>,
}

pub(crate) struct WriteComparison<'a> {
    repository: Option<&'a Path>,
    kinds: BTreeMap<&'a str, Vec<&'a ResourceClassification>>,
}

impl<'a> WriteComparison<'a> {
    pub(crate) fn new(
        repository: Option<&'a Path>,
        observations: &'a [ResourceClassification],
    ) -> Self {
        let mut kinds: BTreeMap<&str, Vec<_>> = BTreeMap::new();
        for observation in observations {
            kinds
                .entry(&observation.resource)
                .or_default()
                .push(observation);
        }
        Self { repository, kinds }
    }

    pub(crate) fn compare(&self, left: Option<&[String]>, right: Option<&[String]>) -> Overlap {
        let mut result = Overlap {
            status: OverlapStatus::NoDeclaredOverlap,
            matches: Vec::new(),
            unknowns: Vec::new(),
            exclusions: Vec::new(),
        };
        if left == Some(&[]) || right == Some(&[]) {
            return result;
        }
        let (Some(left), Some(right)) = (left, right) else {
            for (side, resources) in [("left", left), ("right", right)] {
                if resources.is_none() {
                    result.unknowns.push(json!({
                        "side": side, "code": "unassessed-write-scope",
                        "reason": "The WorkItem has no usable declared write scope."
                    }));
                }
            }
            result.status = OverlapStatus::Unknown;
            return result;
        };
        let left: BTreeSet<_> = left.iter().collect();
        let right: BTreeSet<_> = right.iter().collect();
        for (side, resources) in [("left", &left), ("right", &right)] {
            for resource in resources {
                if let Some(evidence) = self.kinds.get(resource.as_str())
                    && evidence.iter().any(|row| row.kind != ResourceKind::Shared)
                    && relative_components(resource).is_none()
                {
                    result.unknowns.push(json!({
                        "code": "invalid-repository-path", "side": side,
                        "resource": resource, "evidence": evidence,
                        "reason": "The classified resource cannot be interpreted as a path within the repository namespace."
                    }));
                }
            }
        }
        for l in left {
            for r in &right {
                if l == *r {
                    result.matches.push(json!({
                        "left": l, "right": r, "kind": "equal-resource",
                        "reason": "Both scopes declare the same resource value."
                    }));
                } else {
                    self.compare_paths(l, r, &mut result);
                }
            }
        }
        if !result.matches.is_empty() {
            result.status = OverlapStatus::PossibleOverlap;
        } else if !result.unknowns.is_empty() {
            result.status = OverlapStatus::Unknown;
        }
        result
    }

    fn classification(&self, resource: &str) -> &[&ResourceClassification] {
        self.kinds.get(resource).map_or(&[], Vec::as_slice)
    }

    fn compare_paths(&self, left: &str, right: &str, result: &mut Overlap) {
        let (Some(left_components), Some(right_components)) =
            (relative_components(left), relative_components(right))
        else {
            return;
        };
        if left_components == right_components {
            self.compare_path_alias(left, right, result);
        } else if right_components.starts_with(&left_components) {
            self.containment(left, right, "left", result);
        } else if left_components.starts_with(&right_components) {
            self.containment(right, left, "right", result);
        }
    }

    fn compare_path_alias(&self, left: &str, right: &str, result: &mut Overlap) {
        let left_evidence = self.classification(left);
        let right_evidence = self.classification(right);
        let left_kind = agreed_kind(left_evidence);
        let right_kind = agreed_kind(right_evidence);
        let mut finding = json!({
            "left": left, "right": right,
            "left_evidence": left_evidence, "right_evidence": right_evidence,
        });
        if let Some(repository) = self.repository {
            finding["repository"] = json!(repository.display().to_string());
        }
        if [left_kind, right_kind].contains(&Some(ResourceKind::Shared)) {
            record_exclusion(
                finding,
                "shared-resource-exclusion",
                "Consistent shared-resource evidence rules out a path comparison for these distinct values.",
                result,
            );
            return;
        }
        if self.repository.is_some()
            && verified_path(left_evidence)
            && verified_path(right_evidence)
        {
            if left_kind != right_kind || left_kind.is_none() {
                record_kind_conflict(finding.clone(), result);
            }
            finding["kind"] = json!("same-repository-path");
            finding["reason"] = json!(
                "Both spellings identify the same path in the supplied repository namespace."
            );
            result.matches.push(finding);
            return;
        }
        let mut limits = Vec::new();
        if self.repository.is_none() {
            limits.push("Supply the shared repository-relative namespace.".to_owned());
        }
        for (side, evidence) in [("left", left_evidence), ("right", right_evidence)] {
            if evidence.is_empty() {
                limits.push(format!(
                    "The {side} resource has no supplied classification."
                ));
            } else if !verified_path(evidence) {
                limits.push(format!(
                    "The {side} resource has conflicting path and shared classifications."
                ));
            }
        }
        finding["code"] = json!("unresolved-path-alias");
        finding["reason"] = json!(limits.join(" "));
        result.unknowns.push(finding);
    }

    fn containment(&self, parent: &str, child: &str, parent_side: &str, result: &mut Overlap) {
        let parent_evidence = self.classification(parent);
        let child_evidence = self.classification(child);
        let parent_kind = agreed_kind(parent_evidence);
        let child_kind = agreed_kind(child_evidence);
        let mut evidence = json!({
            "directory": parent, "descendant": child, "directory_side": parent_side,
            "directory_evidence": parent_evidence, "descendant_evidence": child_evidence,
        });
        if let Some(repository) = self.repository {
            evidence["repository"] = json!(repository.display().to_string());
        }
        if [parent_kind, child_kind].contains(&Some(ResourceKind::Shared)) {
            record_exclusion(
                evidence,
                "shared-resource-exclusion",
                "Consistent shared-resource evidence rules out a path comparison for these distinct values.",
                result,
            );
            return;
        }
        if parent_kind == Some(ResourceKind::File) {
            record_exclusion(
                evidence,
                "file-ancestor-exclusion",
                "The potential ancestor is classified as a file. Directory containment requires a directory.",
                result,
            );
            return;
        }
        if self.repository.is_some()
            && parent_kind == Some(ResourceKind::Directory)
            && verified_path(child_evidence)
        {
            if child_kind.is_none() {
                record_kind_conflict(evidence.clone(), result);
            }
            evidence["kind"] = json!("directory-containment");
            evidence["reason"] =
                json!("The classified descendant is under the declared directory.");
            result.matches.push(evidence);
            return;
        }
        let mut limits = Vec::new();
        if self.repository.is_none() {
            limits.push("Supply the shared repository-relative namespace.");
        }
        if parent_kind.is_none() {
            limits.push(if parent_evidence.is_empty() {
                "The potential directory has no supplied classification."
            } else {
                "The potential directory has conflicting classifications."
            });
        }
        if !verified_path(child_evidence) {
            limits.push(if child_evidence.is_empty() {
                "The potential descendant has no supplied classification."
            } else {
                "The potential descendant has conflicting classifications."
            });
        }
        evidence["code"] = json!("unresolved-containment");
        evidence["reason"] = json!(limits.join(" "));
        result.unknowns.push(evidence);
    }
}

fn record_exclusion(mut finding: Value, kind: &str, reason: &str, result: &mut Overlap) {
    finding["kind"] = json!(kind);
    finding["reason"] = json!(reason);
    result.exclusions.push(finding);
}

fn record_kind_conflict(mut finding: Value, result: &mut Overlap) {
    finding["code"] = json!("conflicting-path-kinds");
    finding["reason"] =
        json!("The supplied classifications disagree on whether the path is a file or directory.");
    result.unknowns.push(finding);
}

fn verified_path(evidence: &[&ResourceClassification]) -> bool {
    !evidence.is_empty() && evidence.iter().all(|row| row.kind != ResourceKind::Shared)
}

fn agreed_kind(evidence: &[&ResourceClassification]) -> Option<ResourceKind> {
    let first = evidence.first()?.kind;
    evidence
        .iter()
        .all(|row| row.kind == first)
        .then_some(first)
}

fn relative_components(path: &str) -> Option<Vec<&OsStr>> {
    // Qualified concept locators participate in exact resource equality only.
    if qualified_locator(path).is_some() || path.contains(['\\', '\0']) {
        return None;
    }
    let mut components = Vec::new();
    for part in Path::new(path).components() {
        match part {
            Component::Normal(name) => components.push(name),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(components)
}

pub(crate) fn assess_request(cwd: &Path, request: &Value) -> Result<Value> {
    let requested = request["scope"]
        .as_array()
        .context("normalized plan check scope")?;
    let bundle = requested
        .iter()
        .find_map(|entry| entry["bundle"].as_str())
        .context("normalized Planning bundle")?;
    let repository = requested
        .iter()
        .find_map(|entry| entry["repository"].as_str());
    let namespace = repository.map(|path| cwd.join(path).components().collect::<PathBuf>());
    let input = &request["input"];
    let increment = input.get("increment");
    let pairs = input["pairs"].as_array().map_or(&[][..], Vec::as_slice);
    let selectors: Vec<_> = increment
        .into_iter()
        .chain(
            pairs
                .iter()
                .flat_map(|pair| [&pair["left"], &pair["right"]]),
        )
        .collect();
    let observations: Vec<ResourceClassification> = input
        .get("resource_kinds")
        .map(Vec::<ResourceClassification>::deserialize)
        .transpose()?
        .unwrap_or_default();
    let acquired = read_graph(cwd, bundle, &selectors)?;
    let graph = acquired.graph;
    let mut scope = acquired.scope;
    if let (Some(repository), Some(namespace)) = (repository, &namespace) {
        scope["requested"] = json!(requested);
        scope["examined"]
            .as_array_mut()
            .context("examined scope")?
            .push(json!({
                "repository": repository, "namespace": namespace.display().to_string(),
                "evidence": "Caller-supplied repository context for resource classifications."
            }));
    }
    let comparison = WriteComparison::new(namespace.as_deref(), &observations);
    let selection = increment.map(|selector| graph.resolve(selector, &[RecordType::Increment]));
    let root = selection
        .as_ref()
        .and_then(RecordSelection::record)
        .cloned();
    let mut result = json!({
        "basis": "Recorded structure and declared writes. Start and compatibility decisions require applicable outcomes and current execution evidence.",
        "comparison_repository": namespace.as_ref().map(|path| path.display().to_string()),
        "cycles": [], "collisions": [], "waves": [], "overlaps": [], "findings": graph.findings,
    });
    if let Some(selection) = selection {
        if selection.status() == "unresolved" {
            scope["complete"] = json!(false);
        }
        result["selection"] = json!(selection);
    }

    result["collisions"] =
        json!(graph.issued.iter().filter(|(_, records)| records.len() > 1)
        .map(|(id, records)| json!({
            "planning_id": id, "records": records,
            "reason": "Multiple current records share this Planning ID in the selected bundle."
        })).collect::<Vec<_>>());
    if increment.is_none() || root.is_some() {
        let (containment, execution) = structural_edges(&graph);
        let closure = match &root {
            Some(root) => affected_records(root, &containment, &execution),
            None => graph.records.keys().cloned().collect(),
        };
        let cycles = cycle_witnesses(&containment, &closure).into_iter()
            .map(|path| json!({
                "kind": "containment", "path": path, "records": cycle_records(&graph, &path),
                "reason": "Verified parent references form a containment cycle."
            }))
            .chain(cycle_witnesses(&execution, &closure).into_iter().map(|path| json!({
                "kind": "execution", "path": path, "records": cycle_records(&graph, &path),
                "assumptions": outcome_assumptions(&graph, &path),
                "reason": "Recorded prerequisites and required member outcomes form an execution cycle."
            }))).collect::<Vec<_>>();
        result["cycles"] = json!(cycles);
        result["waves"] = json!(wave_groups(&graph, &closure, &containment));
    }
    result["overlaps"] = json!(pairs.iter().map(|pair| {
        let left_selection = graph.resolve(&pair["left"], &[RecordType::WorkItem]);
        let right_selection = graph.resolve(&pair["right"], &[RecordType::WorkItem]);
        if left_selection.status() == "unresolved" || right_selection.status() == "unresolved" {
            scope["complete"] = json!(false);
        }
        let (mut left, mut right) = (json!(left_selection), json!(right_selection));
        let left_resources = left_selection
            .record()
            .map(|id| include_write_scope(&graph, id, &mut left));
        let right_resources = right_selection
            .record()
            .map(|id| include_write_scope(&graph, id, &mut right));
        let overlap = match (left_resources, right_resources) {
            (Some(l), Some(r)) => comparison.compare(l, r),
            _ => Overlap { status: OverlapStatus::Unknown, matches: Vec::new(), unknowns: vec![json!({
                "code": "unresolved-pair", "reason": "At least one selector lacks a verified WorkItem."
            })], exclusions: Vec::new() },
        };
        let mut row = json!({
            "left": left, "right": right, "status": overlap.status,
            "matches": overlap.matches, "unknowns": overlap.unknowns,
            "exclusions": overlap.exclusions,
        });
        if overlap.status == OverlapStatus::NoDeclaredOverlap {
            let explicit_empty = [left_resources, right_resources].contains(&Some(Some(&[])));
            row["reason"] = json!(if explicit_empty {
                "At least one WorkItem explicitly declares no writes."
            } else {
                "The compared declarations have no equal resource value or applicable path overlap."
            });
        }
        Ok(row)
    }).collect::<Result<Vec<_>>>()?);
    Ok(json!({"operation": "plan-structure", "scope": scope, "result": result}))
}

fn include_write_scope<'a>(
    graph: &'a PlanningGraph,
    identity: &ConceptIdentity,
    selection: &mut Value,
) -> Option<&'a [String]> {
    let resources = graph.records[identity].write_resources.as_deref();
    selection["write_scope"] = if let Some(resources) = resources {
        json!({"status": "declared", "resources": resources})
    } else if graph.field_invalid(identity, "write_resources") {
        json!({"status": "unavailable", "reason": "The recorded write_resources field is unusable."})
    } else {
        json!({"status": "omitted", "reason": "The WorkItem omits the write_resources field."})
    };
    resources
}

/// One traversal step: a single recorded relationship, or an inherited prerequisite written as
/// the `part-of` path from a member to the owning Increment that declares it followed by that
/// owner's `depends-on` edge.
pub(crate) type Step = Vec<PlanningEdge>;
pub(crate) type Adjacency = BTreeMap<ConceptIdentity, Vec<Step>>;

/// Containment and execution relationships keyed by the record each step leaves. Execution
/// follows recorded prerequisites, completion dependencies from an Increment to its members, and
/// the prerequisites every WorkItem and child Increment inherits from its owning Increments.
pub(crate) fn structural_edges(graph: &PlanningGraph) -> (Adjacency, Adjacency) {
    let mut containment = Adjacency::new();
    let mut execution = Adjacency::new();
    for (edge, gap) in &graph.edges {
        if gap.is_some() {
            continue;
        }
        match edge.kind {
            EdgeKind::PartOf => {
                containment
                    .entry(edge.from.clone())
                    .or_default()
                    .push(vec![edge.clone()]);
                execution
                    .entry(edge.to.clone())
                    .or_default()
                    .push(vec![PlanningEdge {
                        from: edge.to.clone(),
                        kind: EdgeKind::NeedsMemberOutcome,
                        to: edge.from.clone(),
                    }]);
            }
            EdgeKind::DependsOn => execution
                .entry(edge.from.clone())
                .or_default()
                .push(vec![edge.clone()]),
            EdgeKind::NeedsMemberOutcome => unreachable!("the reader supplies recorded edges"),
        }
    }
    for (record, current) in &graph.records {
        let parent = current
            .parent
            .as_ref()
            .filter(|parent| graph.is_verified(record, EdgeKind::PartOf, parent));
        let steps = inherited_steps(graph, record, parent);
        if !steps.is_empty() {
            execution.entry(record.clone()).or_default().extend(steps);
        }
    }
    (containment, execution)
}

/// The steps through which `record` inherits the established prerequisites of `parent` and of
/// each owner above it.
pub(crate) fn inherited_steps(
    graph: &PlanningGraph,
    record: &ConceptIdentity,
    parent: Option<&ConceptIdentity>,
) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut ownership = Vec::new();
    let mut seen = BTreeSet::from([record]);
    let mut member = record;
    let mut owner = parent;
    while let Some(current) = owner {
        if !seen.insert(current) {
            break;
        }
        ownership.push(PlanningEdge {
            from: member.clone(),
            kind: EdgeKind::PartOf,
            to: current.clone(),
        });
        let Some(declarer) = graph.records.get(current) else {
            break;
        };
        for target in &declarer.dependencies {
            let edge = PlanningEdge {
                from: current.clone(),
                kind: EdgeKind::DependsOn,
                to: target.clone(),
            };
            if graph.edge_verified(&edge) {
                let mut step = ownership.clone();
                step.push(edge);
                steps.push(step);
            }
        }
        member = current;
        owner = declarer
            .parent
            .as_ref()
            .filter(|next| graph.is_verified(current, EdgeKind::PartOf, next));
    }
    steps
}

fn step_target(step: &Step) -> &ConceptIdentity {
    &step.last().expect("a step has an edge").to
}

pub(crate) fn affected_records(
    root: &ConceptIdentity,
    containment: &Adjacency,
    execution: &Adjacency,
) -> BTreeSet<ConceptIdentity> {
    let mut members_and_prerequisites = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(record) = pending.pop() {
        if members_and_prerequisites.insert(record.clone()) {
            pending.extend(execution.get(record).into_iter().flatten().map(step_target));
        }
    }

    // Bring owners into the comparison without also bringing in every sibling of the scope.
    pending.extend(members_and_prerequisites.iter().flat_map(|record| {
        containment
            .get(record)
            .into_iter()
            .flatten()
            .map(step_target)
    }));
    while let Some(owner) = pending.pop() {
        if members_and_prerequisites.insert(owner.clone()) {
            pending.extend(
                containment
                    .get(owner)
                    .into_iter()
                    .flatten()
                    .map(step_target),
            );
        }
    }
    members_and_prerequisites
}

/// A step by the index of the record it leaves among the scoped records and its position in
/// that record's scoped steps.
type StepIndex = (usize, usize);

/// Closed paths through the steps in `edges` among the records in `scope`, covering every step
/// that lies on a cycle.
///
/// A step lies on a cycle when its source and target belong to one strongly connected component
/// of the scoped records, including a step from a record to itself. Cycle steps are taken by the
/// length of the shortest cycle through them, then in record order and recorded step order. Each
/// step that no earlier witness contains adds a witness: the step followed by the shortest return
/// path to its source within the component, the first that a breadth-first search in record step
/// order finds. A component that forms one simple cycle yields exactly that cycle. Each witness is
/// a simple cycle that starts at the step leaving the least record through a `depends-on` edge,
/// or at the least record when no step ends in one; witnesses are sorted.
pub(crate) fn cycle_witnesses(
    edges: &Adjacency,
    scope: &BTreeSet<ConceptIdentity>,
) -> Vec<Vec<PlanningEdge>> {
    let records: Vec<&ConceptIdentity> = scope.iter().collect();
    let index: BTreeMap<&ConceptIdentity, usize> = records
        .iter()
        .enumerate()
        .map(|(position, record)| (*record, position))
        .collect();
    let steps: Vec<Vec<(usize, &Step)>> = records
        .iter()
        .map(|record| {
            edges
                .get(*record)
                .into_iter()
                .flatten()
                .filter_map(|step| index.get(step_target(step)).map(|&to| (to, step)))
                .collect()
        })
        .collect();
    let component = strong_components(&steps);

    let mut entering: Vec<Vec<StepIndex>> = vec![Vec::new(); steps.len()];
    for (from, out) in steps.iter().enumerate() {
        for (position, &(to, _)) in out.iter().enumerate() {
            if component[from] == component[to] {
                entering[to].push((from, position));
            }
        }
    }
    let mut ordered = Vec::new();
    for (target, entering) in entering.iter().enumerate() {
        if entering.is_empty() {
            continue;
        }
        let reached = breadth_first(&steps, &component, target, None);
        ordered.extend(
            entering
                .iter()
                .map(|&(from, position)| (reached[&from].0 + 1, from, position)),
        );
    }
    ordered.sort_unstable();

    let mut covered: Vec<Vec<bool>> = steps.iter().map(|out| vec![false; out.len()]).collect();
    let mut witnesses = Vec::new();
    for (_, from, position) in ordered {
        if covered[from][position] {
            continue;
        }
        let to = steps[from][position].0;
        let reached = breadth_first(&steps, &component, to, Some(from));
        let mut chain = vec![(from, position)];
        let mut current = from;
        while let Some(&(_, Some(step))) = reached.get(&current) {
            chain.push(step);
            current = step.0;
        }
        chain[1..].reverse();
        let mut witness: Vec<&Step> = chain
            .into_iter()
            .map(|(source, step)| {
                covered[source][step] = true;
                steps[source][step].1
            })
            .collect();
        let first = witness
            .iter()
            .enumerate()
            .min_by_key(|(_, step)| {
                (
                    step.last()
                        .is_none_or(|edge| edge.kind != EdgeKind::DependsOn),
                    &step[0].from,
                )
            })
            .map_or(0, |(index, _)| index);
        witness.rotate_left(first);
        witnesses.push(witness.into_iter().flatten().cloned().collect::<Vec<_>>());
    }
    witnesses.sort();
    witnesses.dedup();
    witnesses
}

/// The strongly connected component of each record, by Tarjan's algorithm without recursion.
fn strong_components(steps: &[Vec<(usize, &Step)>]) -> Vec<usize> {
    const UNVISITED: usize = usize::MAX;
    let count = steps.len();
    let mut order = vec![UNVISITED; count];
    let mut low = vec![0; count];
    let mut component = vec![UNVISITED; count];
    let mut on_stack = vec![false; count];
    let mut stack = Vec::new();
    let mut visited = 0;
    let mut components = 0;
    for root in 0..count {
        if order[root] != UNVISITED {
            continue;
        }
        order[root] = visited;
        low[root] = visited;
        visited += 1;
        stack.push(root);
        on_stack[root] = true;
        let mut frames = vec![(root, 0)];
        while let Some((node, next)) = frames.last_mut() {
            let node = *node;
            if let Some(&(to, _)) = steps[node].get(*next) {
                *next += 1;
                if order[to] == UNVISITED {
                    order[to] = visited;
                    low[to] = visited;
                    visited += 1;
                    stack.push(to);
                    on_stack[to] = true;
                    frames.push((to, 0));
                } else if on_stack[to] {
                    low[node] = low[node].min(order[to]);
                }
                continue;
            }
            frames.pop();
            if let Some(&(parent, _)) = frames.last() {
                low[parent] = low[parent].min(low[node]);
            }
            if low[node] == order[node] {
                while let Some(member) = stack.pop() {
                    on_stack[member] = false;
                    component[member] = components;
                    if member == node {
                        break;
                    }
                }
                components += 1;
            }
        }
    }
    component
}

/// The records reached from `from` within its component, each with its distance and the step
/// through which a breadth-first search in record step order first reached it. The search stops
/// once it reaches `until`.
fn breadth_first(
    steps: &[Vec<(usize, &Step)>],
    component: &[usize],
    from: usize,
    until: Option<usize>,
) -> BTreeMap<usize, (usize, Option<StepIndex>)> {
    let mut reached = BTreeMap::from([(from, (0, None))]);
    let mut pending = std::collections::VecDeque::from([from]);
    while let Some(node) = pending.pop_front() {
        if Some(node) == until {
            break;
        }
        let distance = reached[&node].0 + 1;
        for (position, &(next, _)) in steps[node].iter().enumerate() {
            if component[next] == component[from] && !reached.contains_key(&next) {
                reached.insert(next, (distance, Some((node, position))));
                pending.push_back(next);
            }
        }
    }
    reached
}

fn outcome_assumptions(graph: &PlanningGraph, path: &[PlanningEdge]) -> Vec<Value> {
    path.iter().filter_map(|edge| {
        let state = graph.records[&edge.to].state;
        let mut assumption = match edge.kind {
            EdgeKind::NeedsMemberOutcome => json!({
                "edge": edge,
                "membership": {"from": edge.to, "kind": "part-of", "to": edge.from},
                "reason": "Check the member's required outcome and any authorized disposition against the owner's checkpoint."
            }),
            EdgeKind::DependsOn if state == Some(State::Cancelled) || state.is_none() => json!({
                "edge": edge,
                "reason": "Check the prerequisite outcome and any authorized disposition."
            }),
            _ => return None,
        };
        if let Some(state) = state {
            assumption["recorded_state"] = json!(state);
        }
        Some(assumption)
    }).collect()
}

fn cycle_records(graph: &PlanningGraph, path: &[PlanningEdge]) -> Vec<Value> {
    path.iter()
        .map(|edge| attributed_record(graph, &edge.from))
        .collect()
}

fn attributed_record(graph: &PlanningGraph, identity: &ConceptIdentity) -> Value {
    let mut record = json!({"record": identity});
    if let Some(id) = &graph.records[identity].planning_id {
        record["planning_id"] = json!(id);
    }
    record
}

fn wave_groups(
    graph: &PlanningGraph,
    closure: &BTreeSet<ConceptIdentity>,
    containment: &Adjacency,
) -> Vec<Value> {
    let mut waves: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for identity in closure {
        let item = &graph.records[identity];
        if let (RecordType::WorkItem, Some(wave), Some(steps)) =
            (item.kind, item.wave, containment.get(identity))
        {
            waves
                .entry((step_target(&steps[0]), wave))
                .or_default()
                .push(attributed_record(graph, identity));
        }
    }
    waves
        .into_iter()
        .map(|((owner, wave), work_items)| {
            let mut group = json!({
                "owner": owner, "wave": wave, "work_items": work_items
            });
            if let Some(id) = &graph.records[owner].planning_id {
                group["owner_planning_id"] = json!(id);
            }
            group
        })
        .collect()
}

pub(crate) fn format_structure(report: &Value) -> Result<String> {
    let scope = &report["scope"];
    let result = &report["result"];
    let mut output = String::from("Plan structure\n");
    writeln!(
        output,
        "Comparison repository: {}",
        result["comparison_repository"]
            .as_str()
            .unwrap_or("unknown")
    )?;
    writeln!(output, "{}", label(result, "basis"))?;
    writeln!(
        output,
        "Requested {} · scope {}",
        rows(&scope["requested"])
            .map(|source| source["bundle"]
                .as_str()
                .unwrap_or_else(|| label(source, "repository")))
            .collect::<Vec<_>>()
            .join(", "),
        if scope["complete"] == true {
            "complete"
        } else {
            "incomplete"
        }
    )?;
    for source in rows(&scope["examined"]) {
        if let Some(bundle) = source["bundle"].as_str() {
            let version = source["revision"].as_str().unwrap_or("working tree");
            writeln!(output, "  Examined {bundle} ({version})")?;
        } else {
            writeln!(
                output,
                "  Repository {} · {}",
                label(source, "namespace"),
                label(source, "evidence")
            )?;
        }
    }
    for source in rows(&scope["unavailable"]) {
        writeln!(
            output,
            "  Unavailable {} · {}",
            label(source, "bundle"),
            label(source, "reason")
        )?;
    }
    if let Some(selection) = result.get("selection") {
        write_selection(&mut output, "Increment", selection)?;
    }
    writeln!(
        output,
        "Cycles {} · ID collisions {} · waves {} · declared write pairs {}",
        rows(&result["cycles"]).count(),
        rows(&result["collisions"]).count(),
        rows(&result["waves"]).count(),
        rows(&result["overlaps"]).count(),
    )?;
    for cycle in rows(&result["cycles"]) {
        writeln!(
            output,
            "{} cycle · {}",
            label(cycle, "kind"),
            label(cycle, "reason")
        )?;
        for edge in rows(&cycle["path"]) {
            writeln!(output, "  {}", show_edge(edge))?;
        }
        for record in rows(&cycle["records"]).filter(|record| record.get("planning_id").is_some()) {
            writeln!(output, "  {}", selected_record(record))?;
        }
        for assumption in rows(&cycle["assumptions"]) {
            write!(
                output,
                "  Outcome check for {}",
                show_edge(&assumption["edge"])
            )?;
            if let Some(state) = assumption["recorded_state"].as_str() {
                write!(output, " (recorded {state})")?;
            }
            writeln!(output, " · {}", label(assumption, "reason"))?;
            if let Some(membership) = assumption.get("membership") {
                writeln!(output, "    From {}", show_edge(membership))?;
            }
        }
    }
    for collision in rows(&result["collisions"]) {
        writeln!(
            output,
            "Planning ID {} · {}",
            label(collision, "planning_id"),
            label(collision, "reason")
        )?;
        for record in rows(&collision["records"]) {
            writeln!(output, "  {}", qualified(record))?;
        }
    }
    for wave in rows(&result["waves"]) {
        write!(output, "Wave {} under ", wave["wave"])?;
        if let Some(id) = wave["owner_planning_id"].as_str() {
            write!(output, "{id} · ")?;
        }
        writeln!(output, "{}", qualified(&wave["owner"]))?;
        for item in rows(&wave["work_items"]) {
            writeln!(output, "  {}", selected_record(item))?;
        }
    }
    for overlap in rows(&result["overlaps"]) {
        writeln!(output, "Declared write pair · {}", label(overlap, "status"))?;
        if let Some(reason) = overlap["reason"].as_str() {
            writeln!(output, "  {reason}")?;
        }
        for (side, subject) in [("left", "  Left"), ("right", "  Right")] {
            let selection = &overlap[side];
            write_selection(&mut output, subject, selection)?;
            if let Some(write_scope) = selection.get("write_scope") {
                write_declared_scope(&mut output, write_scope)?;
            }
        }
        for finding in rows(&overlap["matches"])
            .chain(rows(&overlap["unknowns"]))
            .chain(rows(&overlap["exclusions"]))
        {
            write_overlap_finding(&mut output, finding)?;
        }
    }
    for finding in rows(&result["findings"]) {
        write!(output, "Finding {}", label(finding, "code"))?;
        if let Some(record) = finding.get("record") {
            write!(output, " for {}", qualified(record))?;
        }
        if let Some(field) = finding["field"].as_str() {
            write!(output, " ({field})")?;
        }
        if let Some(edge) = finding.get("edge") {
            write!(output, " for {}", show_edge(edge))?;
        }
        writeln!(output, " · {}", label(finding, "reason"))?;
    }
    Ok(output)
}

fn write_declared_scope(output: &mut String, scope: &Value) -> Result<()> {
    if let Some(resources) = scope.get("resources") {
        writeln!(output, "    Declared writes {resources}")?;
    } else {
        writeln!(
            output,
            "    Write scope {} · {}",
            label(scope, "status"),
            label(scope, "reason")
        )?;
    }
    Ok(())
}

fn rows(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn label<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field].as_str().unwrap_or_default()
}

fn qualified(record: &Value) -> String {
    format!("okf://{}{}", label(record, "bundle"), label(record, "id"))
}

fn selected_record(selection: &Value) -> String {
    let record = qualified(&selection["record"]);
    match selection["planning_id"].as_str() {
        Some(id) => format!("{id} · {record}"),
        None => record,
    }
}

fn show_edge(edge: &Value) -> String {
    format!(
        "{} {} {}",
        qualified(&edge["from"]),
        label(edge, "kind"),
        qualified(&edge["to"])
    )
}

fn write_selection(output: &mut String, subject: &str, selection: &Value) -> Result<()> {
    let selector = &selection["selector"];
    let submitted = match selector["planning_id"].as_str() {
        Some(id) => format!("{} / {id}", label(selector, "bundle")),
        None => qualified(selector),
    };
    if selection["status"] == "resolved" {
        writeln!(
            output,
            "{subject} {submitted} · resolved to {}",
            selected_record(selection)
        )?;
    } else {
        writeln!(
            output,
            "{subject} {submitted} · {} · {}",
            label(selection, "status"),
            label(selection, "reason")
        )?;
        for record in rows(&selection["matches"]) {
            writeln!(output, "    Match {}", qualified(record))?;
        }
    }
    Ok(())
}

fn write_overlap_finding(output: &mut String, finding: &Value) -> Result<()> {
    let disposition = finding["kind"]
        .as_str()
        .unwrap_or_else(|| label(finding, "code"));
    write!(output, "  {disposition}")?;
    if let (Some(left), Some(right)) = (finding["left"].as_str(), finding["right"].as_str()) {
        write!(output, " · {left} / {right}")?;
    }
    if let Some(directory) = finding["directory"].as_str() {
        write!(
            output,
            " · {} {directory} / {}",
            label(finding, "directory_side"),
            label(finding, "descendant")
        )?;
    }
    if let Some(side) = finding["side"].as_str() {
        write!(output, " · {side}")?;
    }
    if let Some(resource) = finding["resource"].as_str() {
        write!(output, " {resource}")?;
    }
    if let Some(namespace) = finding["repository"].as_str() {
        write!(output, " under {namespace}")?;
    }
    writeln!(output, " · {}", label(finding, "reason"))?;
    for field in [
        "directory_evidence",
        "descendant_evidence",
        "left_evidence",
        "right_evidence",
        "evidence",
    ] {
        for observed in rows(&finding[field]) {
            writeln!(
                output,
                "    {} as {} · {}",
                label(observed, "resource"),
                label(observed, "kind"),
                label(observed, "evidence")
            )?;
        }
    }
    Ok(())
}
