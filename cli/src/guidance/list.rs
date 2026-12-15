//! Keyless discovery: `centimane guidance list`.
//!
//! The listing reuses the checker's catalog parsing, effective root checks, scoped native census,
//! strict header checks and decision vocabulary. Unlike `check`, it keeps validated rows from
//! readable bundles when another bundle is unavailable, incompletely examined or invalid, and
//! reports coverage for each enrolled bundle.

use super::*;
use rules::{Consultation, SHARED_RESOURCE};
use std::path::Component;

pub(super) const HELP: &str = "Usage: centimane guidance list --target <absolute-root> [--consumer <skill>]... [--decision <key>]...
                          [--omit-shared] [--expect-root <id=absolute-directory>...] [--json]

Browse the consultations and enrolled guidance rules of a target repository without a decision
key. Shared consultations come from the decision table in this Centimane installation's
project-guidance procedure (resources/procedures/project-guidance.md). Project consultations
come from SkillConsultations concepts in the target's guidance.* bundles. Rules are validated as
by the authoring check, and each enrolled bundle reports its coverage: complete, unavailable,
incomplete or invalid. No rule bodies are emitted.

Repeat --consumer or --decision to select any of their values. Give both flags to select rows
that satisfy both. A requested key or skill that no declaration defines is an invalid invocation
when every enrolled bundle was examined, and a finding otherwise.

--omit-shared leaves out only the shared consultation rows. They remain known from the shared
procedure, and project consultations, candidates, bundles and findings are unaffected. The text
form ends the consultation section with the line \"Shared consultations omitted\". --consumer and
--decision still select rows and are validated against the full vocabulary before the shared rows
are dropped.

Exit 0 is unenrolled or ready. Exit 1 is partial: validated rows from readable bundles stay
listed and the findings name each gap. Exit 2 is an invalid invocation.

Read a listed rule by passing its bundle and ID unchanged to native OKF:
  okf --catalog <absolute-root>/okf-catalog.yaml --bundle-id <bundle> show <id>

A listing is a navigation and authoring aid. Before relying on guidance for a workflow decision,
run centimane guidance check with the consulting skill and imminent decision keys.

  centimane guidance list --target /path/to/project --decision acceptance-check --json
  centimane guidance list --target /path/to/project --consumer build --consumer verify
  centimane guidance list --target /path/to/project --omit-shared
";

struct ListRequest {
    target: PathBuf,
    consumers: BTreeSet<String>,
    decisions: BTreeSet<String>,
    expected: BTreeMap<String, PathBuf>,
    json: bool,
    omit_shared: bool,
}

impl ListRequest {
    fn parse(args: &[OsString]) -> Result<Self> {
        let mut consumers = BTreeSet::new();
        let shared = SharedOptions::parse("list", args, |value| {
            ensure!(!value.trim().is_empty(), "--consumer must not be blank");
            ensure!(
                consumers.insert(value.to_owned()),
                "duplicate --consumer {value:?}"
            );
            Ok(())
        })?;
        Ok(Self {
            target: shared.target,
            consumers,
            decisions: shared.decisions,
            expected: shared.expected,
            json: shared.json,
            omit_shared: shared.omit_shared,
        })
    }
}

/// How completely an enrolled bundle was examined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Coverage {
    Complete,
    Invalid,
    Incomplete,
    Unavailable,
}

impl Coverage {
    fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Invalid => "invalid",
            Self::Incomplete => "incomplete",
            Self::Unavailable => "unavailable",
        }
    }

    /// Downgrade precedence. A complete bundle takes any gap, an invalid one only a gap that
    /// prevents examination, and the first such gap stays: an invalid concept never hides an
    /// unavailable or incompletely examined bundle, and neither of those replaces the other.
    fn severity(self) -> u8 {
        match self {
            Self::Complete => 0,
            Self::Invalid => 1,
            Self::Incomplete | Self::Unavailable => 2,
        }
    }

    /// Rows from bundles in these states are validated and stay listed.
    fn listable(self) -> bool {
        matches!(self, Self::Complete | Self::Invalid)
    }
}

/// Whether a listing found no enrolled bundles, examined all of them, or only some.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum ListStatus {
    Unenrolled,
    Ready,
    Partial,
}

impl ListStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Unenrolled => "unenrolled",
            Self::Ready => "ready",
            Self::Partial => "partial",
        }
    }
}

/// Concept IDs per bundle, probed without building an owned pair.
#[derive(Default)]
struct ConceptSet(BTreeMap<String, BTreeSet<String>>);

impl ConceptSet {
    fn insert(&mut self, bundle: &str, concept: &str) {
        self.0
            .entry(bundle.to_owned())
            .or_default()
            .insert(concept.to_owned());
    }

    fn contains(&self, bundle: &str, concept: &str) -> bool {
        self.0.get(bundle).is_some_and(|ids| ids.contains(concept))
    }
}

#[derive(Serialize)]
struct ListedBundle {
    id: String,
    root: PathBuf,
    version: Option<String>,
    coverage: Coverage,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Source {
    Shared {
        resource: &'static str,
        version: &'static str,
    },
    Project {
        bundle: String,
        id: String,
    },
}

#[derive(Serialize)]
struct ListedConsultation {
    decision: String,
    skills: Vec<String>,
    when: Option<String>,
    source: Source,
    candidates: usize,
}

#[derive(Serialize)]
struct ListedCandidate {
    bundle: String,
    id: String,
    decisions: Vec<String>,
    applies_when: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    paths: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    skills: Option<Value>,
    effect: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    rule_refs: Option<Value>,
}

#[derive(Serialize)]
struct Listing {
    status: ListStatus,
    target: PathBuf,
    #[serde(skip)]
    omit_shared: bool,
    bundles: Vec<ListedBundle>,
    consultations: Vec<ListedConsultation>,
    candidates: Vec<ListedCandidate>,
    instructions: Vec<Instruction>,
    findings: Vec<Finding>,
}

pub(super) fn run(args: &[OsString], output: &mut dyn Write) -> Result<u8> {
    let request = match ListRequest::parse(args) {
        Ok(request) => request,
        Err(error) => {
            eprintln!("centimane: {error:#}");
            return Ok(2);
        }
    };
    let listing = match list(&request) {
        Ok(listing) => listing,
        Err(error) if error.is::<InvalidInvocation>() => {
            eprintln!("centimane: {error:#}");
            return Ok(2);
        }
        Err(error) => return Err(error),
    };
    if request.json {
        serde_json::to_writer(&mut *output, &listing)?;
        writeln!(output)?;
    } else {
        listing.write_human(output)?;
    }
    Ok(if listing.status == ListStatus::Partial {
        1
    } else {
        0
    })
}

/// Coverage state while examining enrolled bundles. The first gap that prevents examination
/// wins; an invalid concept never hides an unavailable or incompletely examined bundle.
struct Scan {
    target: PathBuf,
    enrolled: Option<bool>,
    bundles: BTreeMap<String, ListedBundle>,
    findings: Vec<Finding>,
    instructions: Vec<Instruction>,
}

impl Scan {
    fn gap(
        &mut self,
        bundle: &str,
        coverage: Coverage,
        code: &'static str,
        id: Option<&str>,
        message: String,
    ) {
        let row = self
            .bundles
            .get_mut(bundle)
            .expect("gap for an enrolled bundle");
        if coverage.severity() > row.coverage.severity() {
            row.coverage = coverage;
            if coverage == Coverage::Unavailable {
                row.version = None;
            }
        }
        self.findings.push(Finding {
            code,
            message,
            bundle: Some(bundle.to_owned()),
            id: id.map(str::to_owned),
        });
    }

    fn healthy(&self, id: &str) -> bool {
        self.bundles[id].coverage == Coverage::Complete
    }

    /// Rows from these bundles are validated and stay listed.
    fn listable(&self, id: &str) -> bool {
        self.bundles[id].coverage.listable()
    }

    fn complete(&self) -> bool {
        self.enrolled.is_some()
            && self
                .bundles
                .values()
                .all(|row| row.coverage == Coverage::Complete)
    }

    fn unknown(&mut self, code: &'static str, message: String) {
        self.findings.push(Finding {
            code,
            message,
            bundle: None,
            id: None,
        });
    }
}

fn list(request: &ListRequest) -> Result<Listing> {
    let mut vocab = Vocabulary::shared()?;
    let mut scan = Scan {
        target: request.target.clone(),
        enrolled: None,
        bundles: BTreeMap::new(),
        findings: Vec::new(),
        instructions: Vec::new(),
    };
    let found = examine(request, &mut scan, &mut vocab)?;

    // A requested key or skill that no examined declaration defines.
    for key in &request.decisions {
        if !vocab.knows(key) {
            let message = format!("no examined declaration defines guidance decision {key:?}");
            if scan.complete() {
                return Err(InvalidInvocation(message).into());
            }
            scan.unknown(
                "unknown-decision",
                format!("{message}; an unexamined or invalid source could declare it"),
            );
        }
    }
    for skill in &request.consumers {
        if !vocab.knows_skill(skill) {
            let message = format!("no examined declaration defines consulting skill {skill:?}");
            if scan.complete() {
                return Err(InvalidInvocation(message).into());
            }
            scan.unknown(
                "unknown-skill",
                format!("{message}; an unexamined or invalid source could declare it"),
            );
        }
    }

    let decision_ok = |key: &str| request.decisions.is_empty() || request.decisions.contains(key);
    let mut candidates: Vec<ListedCandidate> = found
        .into_iter()
        .filter(|doc| scan.listable(&doc.bundle))
        .filter_map(|doc| {
            let keys: Vec<String> = doc.fields["decisions"]
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            let selected: Vec<_> = keys.iter().filter(|key| decision_ok(key)).collect();
            if selected.is_empty() {
                return None;
            }
            let restriction = rules::skill_restriction(&doc.fields).map(|(_, value)| value);
            let admits = |consumer: &str| {
                restriction
                    .and_then(Value::as_array)
                    .is_none_or(|skills| skills.iter().any(|skill| skill == consumer))
            };
            if !request.consumers.is_empty()
                && !request.consumers.iter().any(|consumer| {
                    admits(consumer) && selected.iter().any(|key| vocab.supports(consumer, key))
                })
            {
                return None;
            }
            Some(ListedCandidate {
                bundle: doc.bundle,
                id: doc.id,
                decisions: keys,
                applies_when: doc.fields["applies_when"].as_str()?.to_owned(),
                paths: doc.fields.get("paths").cloned(),
                skills: restriction.cloned(),
                effect: doc.fields["effect"].as_str()?.to_owned(),
                rule_refs: doc.fields.get("rule_refs").cloned(),
            })
        })
        .collect();
    candidates.sort_by(|a, b| (&a.bundle, &a.id).cmp(&(&b.bundle, &b.id)));
    let count = |key: &str| {
        candidates
            .iter()
            .filter(|candidate| candidate.decisions.iter().any(|decision| decision == key))
            .count()
    };
    let consumer_ok = |skills: &[String]| {
        request.consumers.is_empty() || skills.iter().any(|skill| request.consumers.contains(skill))
    };

    let mut consultations: Vec<ListedConsultation> = vocab
        .table()
        .iter()
        .filter(|row: &&Consultation| {
            !request.omit_shared && decision_ok(&row.decision) && consumer_ok(&row.skills)
        })
        .map(|row| ListedConsultation {
            decision: row.decision.clone(),
            skills: row.skills.clone(),
            when: Some(row.when.clone()),
            source: Source::Shared {
                resource: SHARED_RESOURCE,
                version: env!("CARGO_PKG_VERSION"),
            },
            candidates: count(&row.decision),
        })
        .collect();
    let mut project: Vec<_> = vocab
        .project
        .iter()
        .filter(|(_, declaration)| scan.listable(&declaration.bundle))
        .flat_map(|(skill, declaration)| {
            declaration
                .keys
                .iter()
                .map(move |key| (skill, declaration, key))
        })
        .filter(|(skill, _, key)| decision_ok(key) && consumer_ok(std::slice::from_ref(skill)))
        .map(|(skill, declaration, key)| ListedConsultation {
            decision: key.clone(),
            skills: vec![skill.clone()],
            when: None,
            source: Source::Project {
                bundle: declaration.bundle.clone(),
                id: declaration.id.clone(),
            },
            candidates: count(key),
        })
        .collect();
    fn sort_key(row: &ListedConsultation) -> (&str, &str, &str) {
        match &row.source {
            Source::Project { bundle, id } => (bundle, id, &row.decision),
            Source::Shared { .. } => ("", "", ""),
        }
    }
    project.sort_by(|a, b| sort_key(a).cmp(&sort_key(b)));
    consultations.extend(project);

    let status = match scan.enrolled {
        Some(false) => ListStatus::Unenrolled,
        _ if scan.complete() => ListStatus::Ready,
        _ => ListStatus::Partial,
    };
    Ok(Listing {
        status,
        target: scan.target,
        omit_shared: request.omit_shared,
        bundles: scan.bundles.into_values().collect(),
        consultations,
        candidates,
        instructions: scan.instructions,
        findings: scan.findings,
    })
}

/// Lexically normalize a configured root so an unexamined bundle reports a readable path.
fn configured_root(target: &Path, location: &Location) -> PathBuf {
    let Some(path) = &location.path else {
        return PathBuf::new();
    };
    if location.kind != "directory" {
        return path.clone();
    }
    let mut root = PathBuf::new();
    for component in target.join(path).components() {
        match component {
            Component::ParentDir => {
                root.pop();
            }
            Component::CurDir => {}
            other => root.push(other),
        }
    }
    root
}

/// Accept a context stream whose only gap is bundles native OKF reports as unavailable.
fn context_scope(stream: &Stream, ids: &[&str]) -> Result<(BTreeMap<String, Bundle>, Vec<String>)> {
    stream.require_no_pending_recovery()?;
    let scope = stream.one("context-scope")?;
    let requested: Option<BTreeSet<_>> = scope["requested"]
        .as_array()
        .context("missing native requested scope")?
        .iter()
        .map(Value::as_str)
        .collect();
    let expected: BTreeSet<_> = ids.iter().copied().collect();
    ensure!(
        requested.as_ref() == Some(&expected),
        "native context scope differs from the enrolled bundles: {scope}"
    );
    let unavailable: Vec<String> = scope["unavailable"]
        .as_array()
        .context("missing native unavailable scope")?
        .iter()
        .map(|id| nonblank(id, "unavailable bundle").map(str::to_owned))
        .collect::<Result<_>>()?;
    let mut reported = BTreeSet::new();
    for id in &unavailable {
        ensure!(
            expected.contains(id.as_str()) && reported.insert(id.as_str()),
            "native context reported an unexpected unavailable bundle {id:?}"
        );
    }
    if unavailable.is_empty() {
        stream.require_complete()?;
        ensure!(
            scope["complete"] == true,
            "native context scope is incomplete"
        );
    } else {
        ensure!(
            stream.end["exit_code"] == 1
                && stream.end["reasons"] == serde_json::json!(["context-scope-unavailable"])
                && stream.complete("delivery"),
            "native context did not complete for the available bundles: {}",
            stream.diagnostic
        );
    }
    let mut bundles = BTreeMap::new();
    for row in scope["examined"]
        .as_array()
        .context("missing native examined scope")?
    {
        let id = nonblank(&row["bundle"], "bundle")?;
        let root = PathBuf::from(nonblank(&row["root"], "root")?);
        let version = nonblank(&row["version"], "version")?.to_owned();
        ensure!(
            root.is_absolute() && expected.contains(id) && !unavailable.iter().any(|u| u == id),
            "unexpected effective bundle {id:?}"
        );
        let bundle = Bundle {
            id: id.to_owned(),
            root,
            version,
        };
        ensure!(
            bundles.insert(id.to_owned(), bundle).is_none(),
            "native scope repeated bundle {id:?}"
        );
    }
    ensure!(
        bundles.len() + unavailable.len() == ids.len(),
        "native scope omitted an enrolled bundle"
    );
    Ok((bundles, unavailable))
}

/// Relevant lint rows and projected concepts for a set of bundles.
type Examination = (Vec<Value>, Vec<Censused>);

/// Run the native lint and census for a set of healthy bundles and return the relevant lint
/// rows and the projected concepts. An error carries the phase code.
fn lint_and_census(
    native: &Native<'_>,
    ids: &[&str],
    bundles: &BTreeMap<String, Bundle>,
    contexts: &BTreeMap<String, &Value>,
) -> std::result::Result<Examination, (&'static str, anyhow::Error)> {
    let lint = native
        .run(ids, "lint", &["lint", "--fail-on", "never"])
        .and_then(|lint| compare_scope(&lint, ids, bundles, contexts).map(|()| lint))
        .map_err(|error| ("native-lint", error))?;
    let rows = lint
        .records("finding")
        .filter(|row| relevant_lint(row))
        .cloned()
        .collect();
    let documents = census(native, ids, bundles, contexts).map_err(|error| ("metadata", error))?;
    Ok((rows, documents))
}

fn subset<T: Clone>(map: &BTreeMap<String, T>, ids: &[&str]) -> BTreeMap<String, T> {
    ids.iter()
        .filter_map(|id| map.get(*id).map(|value| ((*id).to_owned(), value.clone())))
        .collect()
}

/// Examine the target's enrolled bundles, recording coverage and findings in `scan`, declaring
/// project consultations in `vocab`, and returning the validated rules.
fn examine(
    request: &ListRequest,
    scan: &mut Scan,
    vocab: &mut Vocabulary,
) -> Result<Vec<Document>> {
    let target = match request.target.canonicalize() {
        Ok(target) if target.is_dir() => target,
        Ok(_) => {
            scan.unknown("target", "guidance target must be a directory".into());
            return Ok(Vec::new());
        }
        Err(error) => {
            scan.unknown("target", format!("resolve guidance target: {error}"));
            return Ok(Vec::new());
        }
    };
    scan.target = target.clone();
    let catalog_path = target.join("okf-catalog.yaml");
    let bytes = match read_catalog(&catalog_path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => {
            scan.enrolled = Some(false);
            return Ok(Vec::new());
        }
        Err(error) => {
            scan.unknown("catalog", format!("read target okf-catalog.yaml: {error}"));
            return Ok(Vec::new());
        }
    };
    let catalog = match Catalog::parse(&bytes) {
        Ok(catalog) => catalog,
        Err(error) => {
            scan.unknown("catalog", format!("{error:#}"));
            return Ok(Vec::new());
        }
    };
    check_expected_roots(&request.expected, &catalog)?;
    let ids = guidance_ids(&catalog);
    scan.enrolled = Some(!ids.is_empty());
    for id in &ids {
        scan.bundles.insert(
            (*id).to_owned(),
            ListedBundle {
                id: (*id).to_owned(),
                root: configured_root(&target, &catalog.bundles[*id].location),
                version: None,
                coverage: Coverage::Complete,
            },
        );
    }
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let native = Native {
        target: &target,
        path: &catalog_path,
    };

    // Context: one batched call, then one call per bundle if the batch cannot be attributed.
    let mut streams: Vec<(Stream, BTreeMap<String, Bundle>)> = Vec::new();
    let batch = native
        .context(&ids)
        .and_then(|stream| context_scope(&stream, &ids).map(|scope| (stream, scope)));
    match batch {
        Ok((stream, (examined, unavailable))) => {
            for id in &unavailable {
                let message = unavailable_message(id, "bundle context", &stream.diagnostic);
                scan.gap(id, Coverage::Unavailable, "unavailable", None, message);
            }
            streams.push((stream, examined));
        }
        Err(_) => {
            for id in &ids {
                let one = [*id];
                let single = native
                    .context(&one)
                    .and_then(|stream| context_scope(&stream, &one).map(|scope| (stream, scope)));
                match single {
                    Ok((stream, (examined, unavailable))) => {
                        if unavailable.is_empty() {
                            streams.push((stream, examined));
                        } else {
                            let message =
                                unavailable_message(id, "bundle context", &stream.diagnostic);
                            scan.gap(id, Coverage::Unavailable, "unavailable", None, message);
                        }
                    }
                    Err(error) => scan.gap(
                        id,
                        Coverage::Unavailable,
                        "unavailable",
                        None,
                        format!("enrolled guidance bundle {id} could not be examined: {error:#}"),
                    ),
                }
            }
        }
    }

    let mut bundles: BTreeMap<String, Bundle> = BTreeMap::new();
    let mut contexts: BTreeMap<String, Value> = BTreeMap::new();
    let mut types: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (stream, examined) in &streams {
        let mut delivered = BTreeMap::new();
        for (id, bundle) in examined {
            let rows: Vec<_> = stream
                .records("bundle-context")
                .filter(|row| row["bundle"] == id.as_str())
                .collect();
            let [row] = rows.as_slice() else {
                scan.gap(
                    id,
                    Coverage::Incomplete,
                    "native-context",
                    None,
                    format!("native context did not deliver exactly one row for {id}"),
                );
                continue;
            };
            if let Err(error) = confirm_root(&request.expected, &catalog, &target, bundle, row) {
                scan.gap(
                    id,
                    Coverage::Unavailable,
                    "root",
                    None,
                    format!("{error:#}"),
                );
                continue;
            }
            let listed = scan
                .bundles
                .get_mut(id)
                .expect("examined bundle is enrolled");
            listed.root = bundle.root.clone();
            listed.version = Some(bundle.version.clone());
            match declared_types(row) {
                Ok(declared) => {
                    types.insert(id.clone(), declared);
                }
                Err(error) => {
                    scan.gap(
                        id,
                        Coverage::Invalid,
                        "metadata",
                        None,
                        format!("{error:#}"),
                    );
                    continue;
                }
            }
            delivered.insert(id.clone(), bundle.clone());
            bundles.insert(id.clone(), bundle.clone());
            contexts.insert(id.clone(), (*row).clone());
        }
        // Validate instructions against every bundle the stream examined, and keep those of
        // the bundles whose roots and types were accepted.
        match instruction_rows(stream, examined) {
            Ok(rows) => scan.instructions.extend(
                rows.into_iter()
                    .filter(|row| delivered.contains_key(&row.bundle)),
            ),
            Err(error) => {
                for id in delivered.keys() {
                    scan.gap(
                        id,
                        Coverage::Incomplete,
                        "native-context",
                        None,
                        format!("{error:#}"),
                    );
                }
            }
        }
    }
    scan.instructions
        .sort_by(|a, b| (&a.bundle, &a.id).cmp(&(&b.bundle, &b.id)));

    let mut inputs = BTreeMap::new();
    for (id, bundle) in &bundles {
        if !scan.healthy(id) {
            continue;
        }
        let context = BTreeMap::from([(id.clone(), &contexts[id])]);
        match WorkingInputs::capture(std::slice::from_ref(bundle))
            .and_then(|stamp| check_context_files(&context).map(|()| stamp))
        {
            Ok(stamp) => {
                inputs.insert(id.clone(), stamp);
            }
            Err(error) => scan.gap(
                id,
                Coverage::Incomplete,
                "input-changed",
                None,
                format!("{error:#}"),
            ),
        }
    }

    // Lint and census: batched over the healthy bundles, then per bundle to attribute a failure.
    let healthy: Vec<&str> = bundles
        .keys()
        .map(String::as_str)
        .filter(|id| scan.healthy(id))
        .collect();
    let mut lint_rows = Vec::new();
    let mut documents = Vec::new();
    let context_refs = |ids: &[&str]| -> BTreeMap<String, &Value> {
        ids.iter()
            .map(|id| ((*id).to_owned(), &contexts[*id]))
            .collect()
    };
    let record_failure =
        |scan: &mut Scan, ids: &[&str], code: &'static str, error: anyhow::Error| {
            if let Some(unavailable) = error.downcast_ref::<UnavailableBundles>() {
                for (id, message) in &unavailable.bundles {
                    if scan.bundles.contains_key(id) {
                        scan.gap(
                            id,
                            Coverage::Unavailable,
                            "unavailable",
                            None,
                            message.clone(),
                        );
                    }
                }
            } else {
                for id in ids {
                    scan.gap(
                        id,
                        Coverage::Incomplete,
                        code,
                        None,
                        format!("{id} was not completely examined: {error:#}"),
                    );
                }
            }
        };
    if !healthy.is_empty() {
        match lint_and_census(
            &native,
            &healthy,
            &subset(&bundles, &healthy),
            &context_refs(&healthy),
        ) {
            Ok((rows, docs)) => {
                lint_rows = rows;
                documents = docs;
            }
            Err((code, error)) if healthy.len() == 1 => record_failure(scan, &healthy, code, error),
            Err(_) => {
                for id in &healthy {
                    let one = [*id];
                    match lint_and_census(
                        &native,
                        &one,
                        &subset(&bundles, &one),
                        &context_refs(&one),
                    ) {
                        Ok((rows, docs)) => {
                            lint_rows.extend(rows);
                            documents.extend(docs);
                        }
                        Err((code, error)) => record_failure(scan, &one, code, error),
                    }
                }
            }
        }
    }

    // Lint findings: a concept finding omits that concept; a bundle finding omits the bundle.
    let mut omitted = ConceptSet::default();
    let mut excluded: BTreeSet<String> = BTreeSet::new();
    for row in &lint_rows {
        let Some(bundle) = row["bundle"]
            .as_str()
            .filter(|id| scan.bundles.contains_key(*id))
        else {
            continue;
        };
        let message = row["message"]
            .as_str()
            .unwrap_or("native lint finding")
            .to_owned();
        match row["concept"].as_str() {
            Some(concept) => {
                omitted.insert(bundle, concept);
                scan.gap(
                    bundle,
                    Coverage::Invalid,
                    "native-lint",
                    Some(concept),
                    message,
                );
            }
            None => {
                excluded.insert(bundle.to_owned());
                scan.gap(bundle, Coverage::Invalid, "native-lint", None, message);
            }
        }
    }

    // Strict headers and declared types.
    let mut valid = Vec::new();
    for doc in documents {
        if excluded.contains(&doc.bundle)
            || omitted.contains(&doc.bundle, &doc.id)
            || !scan.listable(&doc.bundle)
        {
            continue;
        }
        let fields = match doc.fields {
            Ok(fields) => fields,
            Err(error) => {
                scan.gap(
                    &doc.bundle,
                    Coverage::Invalid,
                    "metadata",
                    Some(&doc.id),
                    format!("{error:#}"),
                );
                continue;
            }
        };
        let kind = match nonblank(&fields["type"], "type") {
            Ok(kind) if types[&doc.bundle].contains(kind) => kind.to_owned(),
            Ok(kind) => {
                let message = format!("undeclared guidance concept type {kind:?}");
                scan.gap(
                    &doc.bundle,
                    Coverage::Invalid,
                    "metadata",
                    Some(&doc.id),
                    message,
                );
                continue;
            }
            Err(error) => {
                scan.gap(
                    &doc.bundle,
                    Coverage::Invalid,
                    "metadata",
                    Some(&doc.id),
                    format!("{error:#}"),
                );
                continue;
            }
        };
        valid.push((
            kind,
            Document {
                bundle: doc.bundle,
                id: doc.id,
                fields,
            },
        ));
    }

    // Project consultations, then rules against the resulting vocabulary.
    let mut rule_docs = Vec::new();
    for (kind, doc) in valid {
        match kind.as_str() {
            SKILL_CONSULTATIONS | LEGACY_SKILL_CONSULTATIONS => {
                if let Err(error) = vocab.declare(&doc.fields, &doc.bundle, &doc.id) {
                    scan.gap(
                        &doc.bundle,
                        Coverage::Invalid,
                        "metadata",
                        Some(&doc.id),
                        format!("{error:#}"),
                    );
                }
            }
            "GuidanceRule" => rule_docs.push(doc),
            _ => {
                if doc.fields.get("decisions").is_some() {
                    let message = format!("{kind} cannot declare reserved decisions");
                    scan.gap(
                        &doc.bundle,
                        Coverage::Invalid,
                        "metadata",
                        Some(&doc.id),
                        message,
                    );
                }
            }
        }
    }
    let registered: BTreeSet<&str> = catalog.bundles.keys().map(String::as_str).collect();
    let partial_scope = !scan.complete();
    let mut checked = Vec::new();
    for doc in rule_docs {
        if let Err(error) = rules::rule(&doc.fields, vocab, &registered) {
            let unknown = doc.fields["decisions"].as_array().is_some_and(|keys| {
                keys.iter()
                    .filter_map(Value::as_str)
                    .any(|key| !vocab.knows(key))
            });
            let mut message = format!("{error:#}");
            if partial_scope && unknown {
                message.push_str("; an unexamined or invalid source could declare it");
            }
            scan.gap(
                &doc.bundle,
                Coverage::Invalid,
                "metadata",
                Some(&doc.id),
                message,
            );
            continue;
        }
        checked.push(doc);
    }

    // Governing references, as in the authoring check.
    let mut owner_scopes: BTreeMap<String, Bundle> = bundles
        .iter()
        .filter(|(id, _)| scan.listable(id))
        .map(|(id, bundle)| (id.clone(), bundle.clone()))
        .collect();
    let enrolled_scopes = owner_scopes.clone();
    let mut referenced = BTreeSet::new();
    let mut governed = Vec::new();
    let owners = owner::OwnerReads::new(
        &request.expected,
        &catalog,
        &native,
        checked
            .iter()
            .filter(|doc| scan.listable(&doc.bundle))
            .map(|doc| &doc.fields),
    );
    for doc in checked {
        if !scan.listable(&doc.bundle) {
            continue;
        }
        match verify_owner_refs(
            &request.expected,
            &catalog,
            &native,
            &mut owner_scopes,
            &owners,
            &doc.fields,
        ) {
            Ok(()) => {
                if doc.fields.get("rule_refs").is_some()
                    || doc.fields["alternative_for"]["kind"] == "concept"
                {
                    referenced.insert(doc.bundle.clone());
                }
                governed.push(doc);
            }
            Err(error) => {
                scan.gap(
                    &doc.bundle,
                    Coverage::Invalid,
                    "governing-reference",
                    Some(&doc.id),
                    format!("{error:#}"),
                );
            }
        }
    }
    let mut governing_omitted = ConceptSet::default();
    if owner_scopes.len() > enrolled_scopes.len() {
        let scope: Vec<_> = owner_scopes.keys().map(String::as_str).collect();
        let lint = native
            .run(&scope, "lint", &["lint", "--fail-on", "never"])
            .and_then(|lint| {
                ensure!(
                    read_scope(&lint, &scope, false)? == owner_scopes,
                    "governing source scope changed during validation"
                );
                Ok(lint)
            });
        match lint {
            Ok(lint) => {
                for row in lint.records("finding").filter(|row| relevant_lint(row)) {
                    let Some(bundle) = row["bundle"]
                        .as_str()
                        .filter(|id| enrolled_scopes.contains_key(*id))
                    else {
                        continue;
                    };
                    let message = row["message"]
                        .as_str()
                        .unwrap_or("native lint finding")
                        .to_owned();
                    match row["concept"].as_str() {
                        Some(concept) => {
                            governing_omitted.insert(bundle, concept);
                            scan.gap(
                                bundle,
                                Coverage::Invalid,
                                "governing-reference",
                                Some(concept),
                                message,
                            );
                        }
                        None => {
                            excluded.insert(bundle.to_owned());
                            scan.gap(
                                bundle,
                                Coverage::Invalid,
                                "governing-reference",
                                None,
                                message,
                            );
                        }
                    }
                }
            }
            Err(error) => {
                for id in &referenced {
                    scan.gap(
                        id,
                        Coverage::Incomplete,
                        "governing-reference",
                        None,
                        format!(
                            "governing references of {id} were not completely examined: {error:#}"
                        ),
                    );
                }
            }
        }
    }

    // Inputs must not change across the native sequence.
    let catalog_changed = fs::read(&catalog_path).map_or(true, |current| current != bytes);
    for (id, stamp) in &inputs {
        if !scan.listable(id) {
            continue;
        }
        let context = BTreeMap::from([(id.clone(), &contexts[id])]);
        let unchanged = !catalog_changed
            && WorkingInputs::capture(std::slice::from_ref(&bundles[id]))
                .is_ok_and(|current| current == *stamp)
            && check_context_files(&context).is_ok();
        if !unchanged {
            scan.gap(
                id,
                Coverage::Incomplete,
                "input-changed",
                None,
                format!("target catalog or enrolled source {id} changed during guidance listing"),
            );
        }
    }

    Ok(governed
        .into_iter()
        .filter(|doc| {
            !excluded.contains(&doc.bundle) && !governing_omitted.contains(&doc.bundle, &doc.id)
        })
        .collect())
}

impl Listing {
    fn write_human(&self, output: &mut dyn Write) -> Result<()> {
        writeln!(
            output,
            "Project guidance listing {} for {}",
            self.status.as_str(),
            self.target.display()
        )?;
        for bundle in &self.bundles {
            writeln!(
                output,
                "Bundle {} · {} · {} · {}",
                bundle.id,
                bundle.coverage.as_str(),
                bundle.root.display(),
                bundle.version.as_deref().unwrap_or("version unknown")
            )?;
        }
        if !self.consultations.is_empty() || self.omit_shared {
            writeln!(output, "\nConsultations")?;
        }
        let mut decisions: Vec<&str> = Vec::new();
        for row in &self.consultations {
            if !decisions.contains(&row.decision.as_str()) {
                decisions.push(&row.decision);
            }
        }
        for decision in decisions {
            writeln!(output, "{decision}")?;
            for row in self
                .consultations
                .iter()
                .filter(|row| row.decision == decision)
            {
                let source = match &row.source {
                    Source::Shared { resource, version } => {
                        format!("shared {resource} (Centimane {version})")
                    }
                    Source::Project { bundle, id } => format!("project {bundle} · {id}"),
                };
                let plural = if row.candidates == 1 { "" } else { "s" };
                writeln!(
                    output,
                    "  {} · {} · {} candidate{plural}",
                    row.skills.join(", "),
                    source,
                    row.candidates
                )?;
                if let Some(when) = &row.when {
                    writeln!(output, "    {when}")?;
                }
            }
        }
        if self.omit_shared {
            writeln!(output, "Shared consultations omitted")?;
        }
        if !self.candidates.is_empty() {
            writeln!(output, "\nCandidates")?;
        }
        for candidate in &self.candidates {
            let skills = candidate
                .skills
                .as_ref()
                .and_then(Value::as_array)
                .map_or_else(
                    || "any consulting skill".to_owned(),
                    |skills| {
                        skills
                            .iter()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join(", ")
                    },
                );
            writeln!(
                output,
                "{} · {} · {} · {} · {}",
                candidate.bundle,
                candidate.id,
                candidate.decisions.join(", "),
                skills,
                candidate.effect
            )?;
            writeln!(output, "  {}", candidate.applies_when)?;
            if let Some(paths) = &candidate.paths {
                writeln!(output, "  Paths {paths}")?;
            }
            if let Some(references) = &candidate.rule_refs {
                writeln!(output, "  References {references}")?;
            }
        }
        for instruction in &self.instructions {
            writeln!(
                output,
                "\n{} {}\n{}",
                instruction.bundle, instruction.id, instruction.text
            )?;
        }
        if !self.findings.is_empty() {
            writeln!(output, "\nFindings")?;
        }
        for finding in &self.findings {
            let scope: Vec<_> = [&finding.bundle, &finding.id]
                .into_iter()
                .flatten()
                .map(String::as_str)
                .collect();
            let mut line = finding.code.to_owned();
            for part in scope.iter().chain([&finding.message.as_str()]) {
                line.push_str(" · ");
                line.push_str(part);
            }
            writeln!(output, "{line}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coverage_downgrades_follow_the_established_precedence() {
        use Coverage::*;
        let downgrade = |from: Coverage, to: Coverage| {
            if to.severity() > from.severity() {
                to
            } else {
                from
            }
        };
        assert_eq!(downgrade(Complete, Invalid), Invalid);
        assert_eq!(downgrade(Complete, Unavailable), Unavailable);
        assert_eq!(downgrade(Invalid, Incomplete), Incomplete);
        assert_eq!(downgrade(Invalid, Invalid), Invalid);
        // The first gap that prevents examination stays.
        assert_eq!(downgrade(Incomplete, Unavailable), Incomplete);
        assert_eq!(downgrade(Unavailable, Incomplete), Unavailable);
        assert_eq!(downgrade(Incomplete, Invalid), Incomplete);
    }

    #[test]
    fn coverage_and_status_keep_their_wire_spelling() {
        assert_eq!(
            serde_json::to_string(&[Coverage::Complete, Coverage::Unavailable]).unwrap(),
            r#"["complete","unavailable"]"#
        );
        assert_eq!(
            serde_json::to_string(&ListStatus::Unenrolled).unwrap(),
            r#""unenrolled""#
        );
    }
}
