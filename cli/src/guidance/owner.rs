//! Batched resolution of governing rule references.
//!
//! Resolving each reference alone costs native OKF calls for every reference. This module
//! resolves the references of an owning bundle together: one `bundle context` that opens the
//! bundle, one `okf read` request carrying every section and existence read, and one closing
//! `bundle context` that must still describe the same root and version afterward.
//!
//! The batch only proves references. A reference the batch did not prove, whether the document
//! or heading is missing, the heading is ambiguous, the result was truncated or the read could
//! not run, is resolved by the exact per-reference `show` lookup, so a failure keeps its native
//! diagnostic and message. References are still examined in document order by the caller.

use super::*;
use serde_json::json;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The references of a rule, governing `rule_refs` first and then a concept alternative.
pub(super) fn references(fields: &Value) -> impl Iterator<Item = &Value> {
    fields["rule_refs"].as_array().into_iter().flatten().chain(
        fields
            .get("alternative_for")
            .filter(|value| value["kind"] == "concept"),
    )
}

/// Open an owning bundle: its native scope, effective root and version.
pub(super) fn open(
    expected_roots: &BTreeMap<String, PathBuf>,
    catalog: &Catalog,
    native: &Native<'_>,
    id: &str,
) -> Result<Bundle> {
    let scope = native.context(&[id])?;
    let selected = read_scope(&scope, &[id], true)?;
    context_rows(expected_roots, catalog, native.target, &scope, &selected)?;
    Ok(selected[id].clone())
}

#[derive(Clone)]
pub(super) enum Opening {
    Ready(Bundle),
    Unavailable(UnavailableBundles),
}

enum Closing {
    Same,
    Changed,
    Failed(String),
}

struct Lookup {
    opening: Opening,
    closing: Closing,
    proven: Reads,
}

/// What one reference asks of its concept: that it exists, or that a heading path resolves.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Read {
    Exists,
    Section(Vec<String>),
}

impl Read {
    /// The read for a reference, or `None` when its heading is not a nonempty list of titles
    /// and so stays with the exact lookup.
    pub(super) fn of(reference: &Value) -> Option<Self> {
        match reference.get("heading") {
            None => Some(Self::Exists),
            Some(Value::Array(titles))
                if !titles.is_empty() && titles.iter().all(Value::is_string) =>
            {
                Some(Self::Section(
                    titles
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect(),
                ))
            }
            Some(_) => None,
        }
    }
}

/// Reads grouped by concept ID, so a membership probe borrows its concept.
#[derive(Default)]
struct Reads(BTreeMap<String, BTreeSet<Read>>);

impl Reads {
    fn insert(&mut self, concept: &str, read: Read) {
        self.0.entry(concept.to_owned()).or_default().insert(read);
    }

    fn contains(&self, concept: &str, read: &Read) -> bool {
        self.0
            .get(concept)
            .is_some_and(|reads| reads.contains(read))
    }

    fn extend(&mut self, other: Self) {
        for (concept, reads) in other.0 {
            self.0.entry(concept).or_default().extend(reads);
        }
    }

    fn iter(&self) -> impl Iterator<Item = (&str, &Read)> {
        self.0
            .iter()
            .flat_map(|(concept, reads)| reads.iter().map(move |read| (concept.as_str(), read)))
    }
}

/// The references of the rules being checked, grouped by owning bundle. A bundle is opened and
/// read only when the sequential lookup first reaches a reference in it, so a failure before
/// that point costs it no native call.
pub(super) struct OwnerReads<'a, 'n> {
    expected_roots: &'a BTreeMap<String, PathBuf>,
    catalog: &'a Catalog,
    native: &'a Native<'n>,
    wanted: BTreeMap<String, (usize, Reads)>,
    bundles: RefCell<BTreeMap<String, Option<Rc<Lookup>>>>,
}

/// A reference with a well-formed qualified locator, as the exact lookup would read it.
fn parse(reference: &Value) -> Option<(&str, &str)> {
    let locator = reference["locator"]
        .as_str()
        .filter(|v| !v.trim().is_empty())?;
    locator.strip_prefix("okf://")?.split_once('/')
}

impl<'a, 'n> OwnerReads<'a, 'n> {
    /// Group every well-formed reference of `documents` by owning bundle without any native
    /// call. Malformed references are left for the caller's exact lookup to report in document
    /// order.
    pub(super) fn new<'d>(
        expected_roots: &'a BTreeMap<String, PathBuf>,
        catalog: &'a Catalog,
        native: &'a Native<'n>,
        documents: impl IntoIterator<Item = &'d Value>,
    ) -> Self {
        let mut wanted: BTreeMap<String, (usize, Reads)> = BTreeMap::new();
        for fields in documents {
            for reference in references(fields) {
                if let Some((id, concept)) = parse(reference) {
                    let (count, reads) = wanted.entry(id.to_owned()).or_default();
                    *count += 1;
                    if let Some(read) = Read::of(reference) {
                        reads.insert(concept, read);
                    }
                }
            }
        }
        Self {
            expected_roots,
            catalog,
            native,
            wanted,
            bundles: RefCell::default(),
        }
    }

    /// Open, read and close one owning bundle, once.
    fn lookup(&self, id: &str) -> Option<Rc<Lookup>> {
        if let Some(found) = self.bundles.borrow().get(id) {
            return found.clone();
        }
        let found = self.resolve(id).map(Rc::new);
        self.bundles
            .borrow_mut()
            .insert(id.to_owned(), found.clone());
        found
    }

    fn resolve(&self, id: &str) -> Option<Lookup> {
        let (count, reads) = self.wanted.get(id)?;
        // A lone reference costs two native calls on its own and three batched.
        if *count < 2 {
            return None;
        }
        let opening = match open(self.expected_roots, self.catalog, self.native, id) {
            Ok(selected) => Opening::Ready(selected),
            Err(error) => {
                // Any other failure is reproduced by the caller's own lookup.
                let unavailable = error.downcast_ref::<UnavailableBundles>()?;
                return Some(Lookup {
                    opening: Opening::Unavailable(unavailable.clone()),
                    closing: Closing::Same,
                    proven: Reads::default(),
                });
            }
        };
        let Opening::Ready(selected) = &opening else {
            unreachable!("opened above")
        };
        let proven = read_all(self.native, id, reads);
        let closing = match open(self.expected_roots, self.catalog, self.native, id) {
            Ok(current) if &current == selected => Closing::Same,
            Ok(_) => Closing::Changed,
            Err(error) => Closing::Failed(format!("{error:#}")),
        };
        Some(Lookup {
            opening,
            closing,
            proven,
        })
    }

    pub(super) fn opening(&self, id: &str) -> Option<Opening> {
        self.lookup(id).map(|lookup| lookup.opening.clone())
    }

    /// Fail when the bundle no longer matched the identity it opened with after the reads.
    pub(super) fn require_unchanged(&self, id: &str) -> Result<()> {
        match self.lookup(id).as_deref().map(|lookup| &lookup.closing) {
            Some(Closing::Changed) => bail!("governing source changed during lookup for {id}"),
            Some(Closing::Failed(message)) => bail!("{message}"),
            _ => Ok(()),
        }
    }

    pub(super) fn proven(&self, id: &str, concept: &str, read: &Read) -> bool {
        self.lookup(id)
            .is_some_and(|lookup| lookup.proven.contains(concept, read))
    }
}

/// Whether native OKF can accept this concept ID in a read. It rejects a whole request for an
/// invalid ID, such as the reserved `index` and `log`, so such references are never batched.
fn readable(concept: &str) -> bool {
    !concept.is_empty()
        && !concept.ends_with(".md")
        && concept.split('/').all(|segment| {
            !segment.is_empty()
                && segment != ".."
                && segment != "."
                && !segment.eq_ignore_ascii_case("index")
                && !segment.eq_ignore_ascii_case("log")
                && !segment.contains(['#', '\\', '?'])
                && !segment.chars().any(char::is_control)
        })
}

/// Native OKF refuses a read of more than 1000 distinct documents, so a bundle's reads go in
/// requests of at most this many.
const READS_PER_REQUEST: usize = 500;

/// Extra requests a bundle may spend isolating requests native OKF rejects outright.
const REJECTION_BUDGET: usize = 16;

/// Read every section and existence request of one owning bundle, in as few requests as native
/// OKF accepts, and return those the results prove.
fn read_all(native: &Native<'_>, id: &str, reads: &Reads) -> Reads {
    let ordered: Vec<_> = reads
        .iter()
        .filter(|(concept, _)| readable(concept))
        .collect();
    let mut budget = REJECTION_BUDGET;
    let mut proven = Reads::default();
    for chunk in ordered.chunks(READS_PER_REQUEST) {
        read_isolating(native, id, chunk, &mut budget, &mut proven);
    }
    proven
}

/// Read a request. When native OKF rejects it as a whole, split it and read each half, within
/// the bundle's budget; what the budget does not cover stays with the exact lookup.
fn read_isolating(
    native: &Native<'_>,
    id: &str,
    chunk: &[(&str, &Read)],
    budget: &mut usize,
    proven: &mut Reads,
) {
    if chunk.is_empty() {
        return;
    }
    match read_chunk(native, id, chunk) {
        Some(found) => proven.extend(found),
        None if chunk.len() > 1 && *budget >= 2 => {
            *budget -= 2;
            let (left, right) = chunk.split_at(chunk.len() / 2);
            read_isolating(native, id, left, budget, proven);
            read_isolating(native, id, right, budget, proven);
        }
        None => {}
    }
}

/// Read one request and return the reads it proves: the exact concept, and for a section the
/// exact requested heading path, acquired with complete examination and delivery.
///
/// `None` means native OKF rejected the request as a whole, so no read in it was examined.
fn read_chunk(native: &Native<'_>, id: &str, ordered: &[(&str, &Read)]) -> Option<Reads> {
    let mut requests = Vec::with_capacity(ordered.len());
    for (index, (concept, read)) in ordered.iter().enumerate() {
        let mut request = json!({
            "key": format!("r{index}"),
            "id": format!("/{concept}"),
            "bundle": id,
        });
        match read {
            // Projecting one field proves the concept exists without transferring its body.
            Read::Exists => request["project"] = json!(["type"]),
            Read::Section(titles) => request["section"] = json!(titles),
        }
        requests.push(request);
    }
    if requests.is_empty() {
        return Some(Reads::default());
    }
    let body = json!({"request_version": 1, "reads": requests});
    let body = serde_json::to_vec(&body).ok()?;
    let stream = native
        .run_with_input(&[id], "read", &["read", "--from", "-"], Some(&body))
        .ok()?;
    let result = stream.one("query-result").ok()?;
    // Only a read that examined and delivered completely can prove a reference. A truncated or
    // partial acquisition proves nothing.
    if !stream.complete("examination") || !stream.complete("delivery") {
        return Some(Reads::default());
    }
    let result = &result["result"];
    let (Some(outcomes), Some(passages), Some(projections)) = (
        result["request_outcomes"].as_array(),
        result["passages"].as_array(),
        result["projections"].as_array(),
    ) else {
        return Some(Reads::default());
    };
    // Index each result array once instead of scanning it for every read.
    let mut outcomes_by_key: HashMap<&str, Vec<&Value>> = HashMap::new();
    for outcome in outcomes {
        if let Some(key) = outcome["key"].as_str() {
            outcomes_by_key.entry(key).or_default().push(outcome);
        }
    }
    let passages_by_id = index_by_id(passages);
    let projections_by_id = index_by_id(projections);
    let mut proven = Reads::default();
    for (index, (concept, read)) in ordered.iter().enumerate() {
        let key = format!("r{index}");
        let Some([outcome]) = outcomes_by_key.get(key.as_str()).map(Vec::as_slice) else {
            continue;
        };
        let concept_id = format!("/{concept}");
        let named = |source_of: &Value| {
            source_of["source"]["bundle"] == id && source_of["source"]["id"] == concept_id
        };
        let found = outcome["status"] == "acquired"
            && outcome["bundle"] == id
            && outcome["id"] == concept_id
            && outcome["diagnostic_ids"] == json!([])
            && match read {
                Read::Section(titles) => {
                    let titles = json!(titles);
                    outcome["section"] == titles
                        && passages_by_id
                            .get(&outcome["passage_id"].to_string())
                            .is_some_and(|candidates| {
                                candidates.iter().any(|passage| {
                                    named(passage)
                                        && passage["selector"]["kind"] == "section"
                                        && passage["selector"]["titles"] == titles
                                })
                            })
                }
                Read::Exists => {
                    outcome["section"].is_null()
                        && projections_by_id
                            .get(&outcome["projection_id"].to_string())
                            .is_some_and(|candidates| {
                                candidates.iter().any(|projection| named(projection))
                            })
                }
            };
        if found {
            proven.insert(concept, (*read).clone());
        }
    }
    Some(proven)
}

/// Group result items by their `id` value; a missing `id` groups under `null`, as it compares.
fn index_by_id(items: &[Value]) -> HashMap<String, Vec<&Value>> {
    let mut index: HashMap<String, Vec<&Value>> = HashMap::new();
    for item in items {
        index.entry(item["id"].to_string()).or_default().push(item);
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_follow_the_reference_heading() {
        let read = |reference: Value| Read::of(&reference);
        assert!(read(json!({"locator": "okf://b/c"})) == Some(Read::Exists));
        assert!(
            read(json!({"heading": ["A", "B"]}))
                == Some(Read::Section(vec!["A".to_owned(), "B".to_owned()]))
        );
        assert!(read(json!({"heading": []})).is_none());
        assert!(read(json!({"heading": ["A", 1]})).is_none());
        assert!(read(json!({"heading": "A"})).is_none());
    }
}
