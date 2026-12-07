use super::{
    Acquisition, Baseline, ConceptIdentity, Projection, Reader, SelectionError, SelectionStatus,
    Stream, qualified_locator, read_planning_ontology, record_graph_gap, required_array,
    required_string, search_planning, select_work_item, selection_finding,
};
use crate::plan_exchange::valid_concept_id;
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

const PLANNING_FIELDS: &[&str] = &["type", "planning_id", "specifications"];
const PRODUCT_KINDS: &[&str] = &["changes", "affects", "addresses"];

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct Edge {
    from: ConceptIdentity,
    kind: String,
    to: ConceptIdentity,
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct EdgeOccurrence {
    edge: Edge,
    rule: String,
    reference: String,
}

#[derive(Eq, PartialEq)]
enum EdgeStatus {
    Observed,
    UnavailableBundle(String),
    Unverified(String),
}

#[derive(Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct ScopePath {
    specification: ConceptIdentity,
    edges: [Edge; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    planning_record_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    planning_id: Option<String>,
}

struct PlanningSource {
    record_type: String,
    planning_id: Option<String>,
    target_types: Vec<String>,
}

struct Trace<'a> {
    reader: Reader<'a>,
    scope: Acquisition,
    product: BTreeMap<String, Baseline>,
    ontologies: BTreeMap<String, Stream>,
    types: BTreeMap<ConceptIdentity, Option<String>>,
    findings: Vec<Value>,
}

pub(crate) fn assess_request(cwd: &Path, request: &Value) -> Result<Value> {
    let bundle = required_string(&request["scope"][0], "bundle")?;
    let input = &request["input"];
    let root = &input["root"];
    let forward = input["direction"] == "work-item-to-product";
    let mut trace = Trace {
        reader: Reader { cwd },
        scope: Acquisition::new(bundle),
        product: BTreeMap::new(),
        ontologies: BTreeMap::new(),
        types: BTreeMap::new(),
        findings: Vec::new(),
    };
    let mut result = json!({
        "direction": input["direction"], "root": root, "paths": [], "findings": []
    });
    let report = |trace: Trace<'_>, result: Value| json!({"operation":"attributed-scope", "scope":trace.scope.scope(), "result":result});
    let unavailable = |mut trace: Trace<'_>, mut result: Value, error: anyhow::Error| {
        let reason = format!("{error:#}");
        trace.scope = Acquisition::new(bundle);
        trace.scope.unavailable(bundle, &reason);
        if forward {
            result["selection"] =
                selection_finding(root, SelectionStatus::Unresolved, &reason, &[]);
        }
        report(trace, result)
    };
    let selected = match trace.reader.select(bundle) {
        Ok(selection) => selection,
        Err(SelectionError::Unavailable(error)) => return Ok(unavailable(trace, result, error)),
        Err(SelectionError::Execution(error)) => return Err(error),
    };
    let baseline = match selected.open(&trace.reader) {
        Ok(baseline) => baseline,
        Err(error) => return Ok(unavailable(trace, result, error)),
    };
    let planning_ontology = match read_planning_ontology(&trace.reader, &baseline) {
        Ok(ontology) => ontology,
        Err(error) => return Ok(unavailable(trace, result, error)),
    };
    let design = if forward {
        None
    } else {
        Some(serde_json::from_value::<ConceptIdentity>(root.clone())?)
    };
    let (records, plan_root) = if forward {
        match select_work_item(&trace.reader, &baseline, root, PLANNING_FIELDS) {
            Ok((selection, record, complete)) => {
                trace.scope.complete &= complete;
                result["selection"] = selection;
                let id = record.as_ref().map(|record| record.id.clone());
                (record.into_iter().collect(), id)
            }
            Err(error) => {
                trace.scope.complete = false;
                result["selection"] = selection_finding(
                    root,
                    SelectionStatus::Unresolved,
                    &format!("{error:#}"),
                    &[],
                );
                (Vec::new(), None)
            }
        }
    } else {
        let records = match search_planning(&trace.reader, &baseline, PLANNING_FIELDS, None) {
            Ok((records, complete)) => {
                if !complete {
                    record_graph_gap(
                        &mut trace.findings,
                        "incomplete-population",
                        "The Planning search did not establish complete matching and delivery.",
                    );
                }
                records
            }
            Err(error) => {
                record_graph_gap(
                    &mut trace.findings,
                    "population-unavailable",
                    &format!("{error:#}"),
                );
                Vec::new()
            }
        };
        (records, None)
    };
    let contributions =
        trace.read_contributions(&baseline, &planning_ontology, records, plan_root.as_deref());
    let mut paths = trace.read_paths(contributions, design.as_ref());
    trace.verify_product(&mut paths);
    if let Err(error) = baseline.verify(&trace.reader) {
        return Ok(unavailable(trace, result, error));
    }
    trace.scope.examined(&baseline);
    trace.scope.complete &= trace.findings.is_empty();
    result["paths"] = json!(paths);
    result["findings"] = json!(trace.findings);
    Ok(report(trace, result))
}

impl Trace<'_> {
    fn read_contributions(
        &mut self,
        baseline: &Baseline,
        ontology: &Stream,
        records: Vec<Projection>,
        root: Option<&str>,
    ) -> BTreeMap<ConceptIdentity, Vec<(Edge, PlanningSource)>> {
        let bundle = &baseline.selection.bundle;
        let mut declarations = BTreeMap::new();
        for record in records {
            let Some(values) = super::list_field(
                &record,
                "specifications",
                &super::identity(bundle, &record.id),
                &mut self.findings,
            ) else {
                continue;
            };
            let record_type = record
                .string("type")
                .expect("Planning selection verified type");
            let kind = match record_type {
                "WorkItem" => "contributes-to",
                "Increment" => "selects",
                _ => unreachable!("Planning selection verified type"),
            };
            let from = ConceptIdentity::new(bundle, &record.id);
            let id = record.string("planning_id");
            if id.is_none() {
                self.findings
                    .push(json!({"code":"invalid-planning-field", "record":from,
                    "field":"planning_id",
                    "reason":"The contributing record has no usable Planning ID."}));
            }
            for value in values {
                match value.as_str().and_then(qualified_locator) {
                    Some((target, path)) if target != bundle => {
                        let to = ConceptIdentity::new(target, path);
                        declarations.insert(
                            Edge { from: from.clone(), kind: kind.into(), to },
                            (record_type.to_owned(), id.map(str::to_owned)),
                        );
                    }
                    _ => self.findings.push(json!({"code":"invalid-specification-reference", "record":from,
                        "reference":value, "reason":"Expected an exact qualified reference to a Product Specification."})),
                }
            }
        }
        let mut contributions = BTreeMap::<_, Vec<_>>::new();
        if declarations.is_empty() {
            return contributions;
        }
        let (operation, args, kinds) = if let Some(root) = root {
            (
                "links",
                vec![
                    "links",
                    root,
                    "--full-scan",
                    "--details",
                    "--kind",
                    "contributes-to",
                ],
                &["contributes-to"][..],
            )
        } else {
            (
                "graph",
                vec!["graph", "--kind", "selects", "--kind", "contributes-to"],
                &["selects", "contributes-to"][..],
            )
        };
        let native = match read_edges(&self.reader, baseline, operation, &args, kinds) {
            Ok((edges, complete)) => {
                if !complete {
                    self.relationship_gap("The native Planning relationship read did not establish complete coverage.");
                }
                edges
            }
            Err(error) => {
                self.relationship_gap(&format!("{error:#}"));
                BTreeMap::new()
            }
        };
        let mut matched = BTreeSet::new();
        for (occurrence, status) in native {
            let edge = &occurrence.edge;
            if occurrence.reference != "specifications" {
                continue;
            }
            let Some((record_type, id)) = declarations.get(edge) else {
                continue;
            };
            matched.insert(edge.clone());
            let target_types = match permitted_target_types(ontology, record_type, &occurrence) {
                Ok(types) => types,
                Err(error) => {
                    self.edge_gap(edge, &format!("{error:#}"));
                    continue;
                }
            };
            if self.check_edge(edge, &status) {
                contributions.entry(edge.to.clone()).or_default().push((
                    edge.clone(),
                    PlanningSource {
                        record_type: record_type.clone(),
                        planning_id: id.clone(),
                        target_types,
                    },
                ));
            }
        }
        for edge in declarations.keys().filter(|edge| !matched.contains(*edge)) {
            self.edge_gap(
                edge,
                "The declaration has no matching native typed relationship.",
            );
        }
        contributions
    }

    fn read_paths(
        &mut self,
        contributions: BTreeMap<ConceptIdentity, Vec<(Edge, PlanningSource)>>,
        design: Option<&ConceptIdentity>,
    ) -> BTreeSet<ScopePath> {
        let mut paths = BTreeSet::new();
        let kinds = if design.is_some() {
            &["changes"][..]
        } else {
            PRODUCT_KINDS
        };
        for (specification, mut records) in contributions {
            let Some(specification_type) = self.product_type(&specification) else {
                continue;
            };
            records.retain(|(edge, source)| {
                self.check_type(edge, &specification_type, &source.target_types)
            });
            if records.is_empty() {
                continue;
            }
            let baseline = &self.product[&specification.bundle];
            let mut args = vec!["links", &specification.id, "--full-scan", "--details"];
            for kind in kinds {
                args.extend(["--kind", kind]);
            }
            let edges = match read_edges(&self.reader, baseline, "links", &args, kinds) {
                Ok((edges, complete)) => {
                    if !complete {
                        self.record_gap(&specification, "The native Specification relationship read did not establish complete coverage.");
                    }
                    edges
                }
                Err(error) => {
                    self.record_gap(&specification, &format!("{error:#}"));
                    continue;
                }
            };
            for (occurrence, status) in edges {
                let edge = &occurrence.edge;
                if edge.from != specification || design.is_some_and(|design| *design != edge.to) {
                    continue;
                }
                let target_types =
                    match self
                        .product_ontology(&specification.bundle)
                        .and_then(|ontology| {
                            permitted_target_types(ontology, &specification_type, &occurrence)
                        }) {
                        Ok(types) => types,
                        Err(error) => {
                            self.edge_gap(edge, &format!("{error:#}"));
                            continue;
                        }
                    };
                if !self.check_edge(edge, &status) {
                    continue;
                }
                let Some(observed_type) = self.product_type(&edge.to) else {
                    self.edge_gap(edge, "The declared Product endpoint could not be verified.");
                    continue;
                };
                if !self.check_type(edge, &observed_type, &target_types) {
                    continue;
                }
                for (contribution, record) in &records {
                    let reverse = design.is_some();
                    paths.insert(ScopePath {
                        specification: specification.clone(),
                        edges: if reverse {
                            [edge.clone(), contribution.clone()]
                        } else {
                            [contribution.clone(), edge.clone()]
                        },
                        planning_record_type: reverse.then(|| record.record_type.clone()),
                        planning_id: if reverse {
                            record.planning_id.clone()
                        } else {
                            None
                        },
                    });
                }
            }
        }
        paths
    }

    fn product_ontology(&mut self, bundle: &str) -> Result<&Stream> {
        if !self.ontologies.contains_key(bundle) {
            let baseline = &self.product[bundle];
            let ontology = baseline.run(&self.reader, "ontology list", &["ontology", "list"])?;
            ontology.require_complete()?;
            self.ontologies.insert(bundle.to_owned(), ontology);
        }
        Ok(&self.ontologies[bundle])
    }

    /// The verified type of a Product endpoint. The first lookup of each endpoint records any
    /// gap; later lookups reuse its outcome.
    fn product_type(&mut self, identity: &ConceptIdentity) -> Option<String> {
        if let Some(observed) = self.types.get(identity) {
            return observed.clone();
        }
        let observed = self.observe_product_type(identity);
        self.types.insert(identity.clone(), observed.clone());
        observed
    }

    fn observe_product_type(&mut self, identity: &ConceptIdentity) -> Option<String> {
        let bundle = &identity.bundle;
        if !self.product.contains_key(bundle) && !self.scope.unavailable.contains_key(bundle) {
            if self.scope.requested.first() == Some(bundle) {
                self.record_gap(
                    identity,
                    "A Product endpoint refers back to the selected Planning bundle.",
                );
                return None;
            }
            self.scope.request(bundle);
            let baseline = self
                .reader
                .select(bundle)
                .map_err(|error| match error {
                    SelectionError::Unavailable(error) | SelectionError::Execution(error) => error,
                })
                .and_then(|selection| selection.open(&self.reader));
            match baseline {
                Ok(baseline) => {
                    self.product.insert(bundle.clone(), baseline);
                }
                Err(error) => self.scope.unavailable(bundle, &format!("{error:#}")),
            }
        }
        let Some(baseline) = self.product.get(bundle) else {
            self.record_gap(
                identity,
                "The derived Product bundle could not be examined.",
            );
            return None;
        };
        let observed = match baseline.project(&self.reader, &identity.id, &["type"]) {
            Ok(Some(record)) => record.string("type").map(str::to_owned),
            Ok(None) => None,
            Err(error) => {
                self.record_gap(identity, &format!("{error:#}"));
                None
            }
        };
        if observed.is_none() {
            self.record_gap(
                identity,
                "The declared Product endpoint has no verified type.",
            );
        }
        observed
    }

    fn check_type(&mut self, edge: &Edge, observed: &str, expected: &[String]) -> bool {
        let accepted = expected.iter().any(|kind| kind == observed);
        if !accepted {
            self.edge_gap(
                edge,
                &format!("Expected {}, found {observed}.", expected.join(" or ")),
            );
        }
        accepted
    }

    fn verify_product(&mut self, paths: &mut BTreeSet<ScopePath>) {
        let product = std::mem::take(&mut self.product);
        for (bundle, baseline) in product {
            match baseline.verify(&self.reader) {
                Ok(()) if !self.scope.unavailable.contains_key(&bundle) => {
                    self.scope.examined(&baseline);
                }
                Ok(()) => {}
                Err(error) => self.scope.unavailable(&bundle, &format!("{error:#}")),
            }
        }
        paths.retain(|path| {
            path.edges.iter().all(|edge| {
                [&edge.from, &edge.to]
                    .iter()
                    .all(|id| !self.scope.unavailable.contains_key(&id.bundle))
            })
        });
    }

    fn relationship_gap(&mut self, reason: &str) {
        record_graph_gap(&mut self.findings, "incomplete-relationships", reason);
    }

    fn record_gap(&mut self, record: &ConceptIdentity, reason: &str) {
        self.findings
            .push(json!({"code":"unverified-record", "record":record, "reason":reason}));
    }

    fn edge_gap(&mut self, edge: &Edge, reason: &str) {
        self.findings
            .push(json!({"code":"unverified-relationship", "edge":edge, "reason":reason}));
    }

    fn check_edge(&mut self, edge: &Edge, status: &EdgeStatus) -> bool {
        match status {
            EdgeStatus::Observed => true,
            EdgeStatus::UnavailableBundle(reason) => {
                self.scope.request(&edge.to.bundle);
                self.scope.unavailable(&edge.to.bundle, reason);
                self.edge_gap(edge, reason);
                false
            }
            EdgeStatus::Unverified(reason) => {
                self.edge_gap(edge, reason);
                false
            }
        }
    }
}

fn permitted_target_types(
    ontology: &Stream,
    source_type: &str,
    occurrence: &EdgeOccurrence,
) -> Result<Vec<String>> {
    let EdgeOccurrence {
        edge,
        rule,
        reference,
    } = occurrence;
    let definition = ontology
        .records("ontology_type")
        .find(|record| record["name"] == source_type)
        .with_context(|| format!("The native ontology does not declare {source_type}."))?;
    let relationship = &definition["relationships"][rule];
    ensure!(
        relationship["reference"] == *reference && relationship["kind"] == edge.kind,
        "The relation {rule} does not establish the reported {} edge from {source_type}.{reference}.",
        edge.kind
    );
    let declaration = required_array(definition, "references")?
        .iter()
        .find(|entry| entry["key"] == *reference)
        .with_context(|| {
            format!("The native ontology does not declare {source_type}.{reference}.")
        })?;
    ensure!(
        declaration["selector"].is_null(),
        "The target selector for {source_type}.{reference} cannot be verified by this assessment."
    );
    let targets = required_array(declaration, "target")?
        .iter()
        .filter_map(Value::as_str)
        .map(|target| {
            target
                .split_once(':')
                .unwrap_or((&edge.from.bundle, target))
        })
        .filter(|(bundle, kind)| {
            *bundle == edge.to.bundle
                && !kind.is_empty()
                && !matches!(*kind, "WorkItem" | "Increment" | "Defect" | "Lesson")
        })
        .map(|(_, kind)| kind.to_owned())
        .collect::<Vec<_>>();
    ensure!(
        !targets.is_empty(),
        "The ontology target rule {source_type}.{reference} does not qualify Product bundle {}.",
        edge.to.bundle
    );
    Ok(targets)
}

fn read_edges(
    reader: &Reader<'_>,
    baseline: &Baseline,
    operation: &str,
    args: &[&str],
    kinds: &[&str],
) -> Result<(BTreeMap<EdgeOccurrence, EdgeStatus>, bool)> {
    let stream = baseline.run(reader, operation, args)?;
    stream.require_success()?;
    let tested_scope = baseline.examined_scope(&stream)?;
    let source_bundle = &baseline.selection.bundle;
    let mut edges = BTreeMap::new();
    let mut delivered = 0;
    for row in stream.records("bundle-edge") {
        delivered += 1;
        let relationship = &row["relationship"];
        let kind = required_string(relationship, "authored_kind")?;
        let from: ConceptIdentity = serde_json::from_value(row["source"].clone())?;
        let to: ConceptIdentity = serde_json::from_value(row["target"].clone())?;
        ensure!(
            from.bundle == *source_bundle
                && row["source"]["version"] == baseline.version_label()
                && valid_concept_id(&from.id)
                && valid_concept_id(&to.id)
                && kinds.contains(&kind),
            "OKF returned an unexpected relationship source, target or kind"
        );
        let resource = required_string(row, "resource")?;
        let target_matches = if let Some((bundle, id)) = qualified_locator(resource) {
            to.bundle == bundle && to.id == id
        } else {
            to.bundle == from.bundle && to.id == resource
        };
        let gap = if relationship["source"] != from.id
            || relationship["target"] != to.id
            || relationship["status"] != row["status"]
            || relationship["raw_reference"] != resource
            || relationship["field_path"] != row["location"]
            || !target_matches
        {
            EdgeStatus::Unverified(
                "Native relationship evidence disagrees on its endpoints or status.".to_owned(),
            )
        } else {
            match row["status"].as_str() {
                Some("resolved")
                    if to.bundle == from.bundle
                        && row["target"]["version"] == baseline.version_label() =>
                {
                    EdgeStatus::Observed
                }
                // This is a verified declaration only. The consumer reads the target under its own baseline.
                Some("out-of-scope") if to.bundle != from.bundle => EdgeStatus::Observed,
                Some("unavailable-root" | "unknown-bundle") if to.bundle != from.bundle => {
                    EdgeStatus::UnavailableBundle(format!(
                        "Native OKF could not examine the declared target bundle ({}).",
                        row["status"].as_str().unwrap_or_default()
                    ))
                }
                status => EdgeStatus::Unverified(format!(
                    "The native relationship is unresolved ({}).",
                    status.unwrap_or("missing status")
                )),
            }
        };
        edges
            .entry(EdgeOccurrence {
                edge: Edge {
                    from,
                    kind: kind.into(),
                    to,
                },
                rule: required_string(relationship, "rule")?.to_owned(),
                reference: required_string(row, "reference_rule")?.to_owned(),
            })
            .and_modify(|previous| {
                if *previous != gap {
                    *previous = EdgeStatus::Unverified(
                        "Native relationship evidence conflicts for this edge.".to_owned(),
                    );
                }
            })
            .or_insert(gap);
    }
    let summary = stream.one("relationship-query-summary")?;
    let complete = tested_scope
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

pub(crate) fn format_scope(report: &Value) -> Result<String> {
    let mut out = String::from("Attributed Product scope\n");
    let result = &report["result"];
    let root = &result["root"];
    writeln!(
        out,
        "{} from {}:{}",
        required_string(result, "direction")?,
        required_string(root, "bundle")?,
        root["planning_id"]
            .as_str()
            .or(root["id"].as_str())
            .context("missing scope root")?
    )?;
    let scope = &report["scope"];
    writeln!(
        out,
        "Examination: {}",
        if scope["complete"] == true {
            "complete"
        } else {
            "incomplete"
        }
    )?;
    for source in super::required_array(scope, "requested")? {
        writeln!(out, "  Requested {}", required_string(source, "bundle")?)?;
    }
    for source in super::required_array(scope, "examined")? {
        writeln!(
            out,
            "  Examined {} ({})",
            required_string(source, "bundle")?,
            source["revision"].as_str().unwrap_or("working tree")
        )?;
    }
    for source in super::required_array(scope, "unavailable")? {
        writeln!(
            out,
            "  Unavailable {}: {}",
            required_string(source, "bundle")?,
            required_string(source, "reason")?
        )?;
    }
    if let Some(status) = result["selection"]["status"].as_str() {
        let selection = &result["selection"];
        if status == "resolved" {
            writeln!(
                out,
                "Selected {}  {}",
                required_string(selection, "planning_id")?,
                display_id(&selection["record"])?
            )?;
        } else {
            writeln!(
                out,
                "Selection {}: {}",
                status,
                required_string(selection, "reason")?
            )?;
            for record in super::required_array(selection, "matches")? {
                writeln!(out, "  {}", display_id(record)?)?;
            }
        }
    }
    let paths = super::required_array(result, "paths")?;
    if paths.is_empty() {
        writeln!(out, "No established paths.")?;
    }
    for path in paths {
        write!(out, "Via {}", display_id(&path["specification"])?)?;
        if let Some(kind) = path["planning_record_type"].as_str() {
            match path["planning_id"].as_str() {
                Some(id) => write!(out, " to {kind} {id}")?,
                None => write!(out, " to {kind} {}", display_id(&path["edges"][1]["from"])?)?,
            }
        }
        writeln!(out)?;
        for edge in super::required_array(path, "edges")? {
            render_edge(&mut out, edge)?;
        }
    }
    for finding in super::required_array(result, "findings")? {
        let subject = finding
            .get("record")
            .map(display_id)
            .transpose()?
            .unwrap_or_default();
        writeln!(
            out,
            "  {} {}: {}",
            required_string(finding, "code")?,
            subject,
            required_string(finding, "reason")?
        )?;
        if let Some(edge) = finding.get("edge") {
            render_edge(&mut out, edge)?;
        }
        if let Some(reference) = finding.get("reference") {
            writeln!(out, "    Declaration {reference}")?;
        }
    }
    Ok(out)
}

fn display_id(value: &Value) -> Result<String> {
    Ok(format!(
        "{}:{}",
        required_string(value, "bundle")?,
        required_string(value, "id")?
    ))
}

fn render_edge(out: &mut String, edge: &Value) -> Result<()> {
    writeln!(
        out,
        "    {} {} {}",
        display_id(&edge["from"])?,
        required_string(edge, "kind")?,
        display_id(&edge["to"])?
    )?;
    Ok(())
}
