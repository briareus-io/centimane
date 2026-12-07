use anyhow::{Context, Result, bail, ensure};
use serde::de::{Error as _, MapAccess, Visitor, value::MapAccessDeserializer};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{Read, Write};
use std::marker::PhantomData;
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::Path;

const CONTEXT: &str = "context";
const AVAILABLE: &str = "available-work";
const STRUCTURE: &str = "plan-structure";
const PARALLEL: &str = "parallel-work";
const PREPARE: &str = "prepare-dispatch";
const START: &str = "start";
const COMPLETE: &str = "complete";
const ADD: &str = "add";
const DEPEND: &str = "depend";
const SCOPE: &str = "attributed-scope";
const RETIREMENT: &str = "retirement-preflight";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Request<Input, Scope = [Object<BundleScope>; 1]> {
    operation: String,
    scope: Scope,
    input: Object<Input>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct BundleScope {
    bundle: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ContextInput {
    record: Object<RecordSelector>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
enum ScopeDirection {
    WorkItemToProduct,
    DesignToPlanning,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ScopeInput {
    direction: ScopeDirection,
    root: Object<RecordSelector>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RetirementInput {
    record: Object<RecordSelector>,
    final_file: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_object"
    )]
    baseline: Option<Object<RetirementBaseline>>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RetirementBaseline {
    pub revision: String,
    pub path: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct AvailableInput {
    #[serde(
        default,
        deserialize_with = "present_object",
        skip_serializing_if = "Option::is_none"
    )]
    increment: Option<Object<RecordSelector>>,
    #[serde(
        default,
        deserialize_with = "present_object",
        skip_serializing_if = "Option::is_none"
    )]
    record: Option<Object<RecordSelector>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    compact: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    prerequisite_dispositions: Vec<Object<PrerequisiteDisposition>>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct StructureInput {
    #[serde(
        default,
        deserialize_with = "present_object",
        skip_serializing_if = "Option::is_none"
    )]
    increment: Option<Object<RecordSelector>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pairs: Vec<Object<WritePair>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    resource_kinds: Vec<Object<ResourceClassification>>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ParallelInput {
    #[serde(deserialize_with = "positive_builders")]
    builders: NonZeroUsize,
    #[serde(default = "default_alternatives")]
    alternatives: usize,
    #[serde(
        default,
        deserialize_with = "present_object",
        skip_serializing_if = "Option::is_none"
    )]
    increment: Option<Object<RecordSelector>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    prerequisite_dispositions: Vec<Object<PrerequisiteDisposition>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    resource_kinds: Vec<Object<ResourceClassification>>,
    #[serde(
        default,
        deserialize_with = "present_object",
        skip_serializing_if = "Option::is_none"
    )]
    execution: Option<Object<ExecutionInput>>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PrepareInput {
    records: Vec<Object<RecordSelector>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    prerequisite_dispositions: Vec<Object<PrerequisiteDisposition>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    resource_kinds: Vec<Object<ResourceClassification>>,
    #[serde(
        default,
        deserialize_with = "present_object",
        skip_serializing_if = "Option::is_none"
    )]
    execution: Option<Object<ExecutionInput>>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct StartInput {
    starts: Vec<Object<StartEntry>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    base: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct StartEntry {
    record: Object<RecordSelector>,
    started_by: String,
    evidence: String,
    progress: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct CompleteInput {
    record: Object<RecordSelector>,
    outcome: String,
    evidence: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    member_dispositions: Vec<Object<MemberDisposition>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    base: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct MemberDisposition {
    record: Object<RecordSelector>,
    evidence: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct AddInput {
    kind: AddKind,
    title: String,
    slug: String,
    body: String,
    #[serde(
        default,
        deserialize_with = "present_object",
        skip_serializing_if = "Option::is_none"
    )]
    parent: Option<Object<RecordSelector>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    planning_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    specifications: Vec<Object<QualifiedConcept>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    depends_on: Option<Vec<Object<RecordSelector>>>,
    #[serde(
        default,
        deserialize_with = "present_wave",
        skip_serializing_if = "Option::is_none"
    )]
    wave: Option<NonZeroU64>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    complexity: Option<Complexity>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    write_resources: Option<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    reading: Option<Vec<Object<AddReading>>>,
    #[serde(
        default,
        deserialize_with = "present_object",
        skip_serializing_if = "Option::is_none"
    )]
    checkpoint: Option<Object<AddCheckpoint>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    base: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct DependInput {
    record: Object<RecordSelector>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    add: Vec<Object<RecordSelector>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    remove: Vec<Object<RecordSelector>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    base: Option<String>,
}

#[derive(Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum AddKind {
    WorkItem,
    Increment,
}

#[derive(Deserialize, Serialize)]
enum Complexity {
    Low,
    Medium,
    High,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QualifiedConcept {
    pub bundle: String,
    pub id: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct AddReading {
    concept: String,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    heading: Option<Vec<String>>,
    purpose: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct AddCheckpoint {
    outcome: String,
    integration_check: String,
}

fn default_alternatives() -> usize {
    1
}

const BUILDERS_POSITIVE: &str = "plan parallel builders must be positive";
const WAVE_POSITIVE: &str = "plan add requires a positive wave";

fn positive_builders<'de, D: Deserializer<'de>>(deserializer: D) -> Result<NonZeroUsize, D::Error> {
    NonZeroUsize::new(usize::deserialize(deserializer)?)
        .ok_or_else(|| D::Error::custom(BUILDERS_POSITIVE))
}

fn positive_wave(wave: i64) -> Option<NonZeroU64> {
    u64::try_from(wave).ok().and_then(NonZeroU64::new)
}

fn present_wave<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<NonZeroU64>, D::Error> {
    positive_wave(i64::deserialize(deserializer)?)
        .map(Some)
        .ok_or_else(|| D::Error::custom(WAVE_POSITIVE))
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExecutionInput {
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub evidence: Option<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub active_writers_complete: Option<bool>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    active_writers: Option<Vec<Object<WriterObservation>>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    candidates: Vec<Object<CandidateObservation>>,
}

impl ExecutionInput {
    pub(crate) fn active_writers(&self) -> Option<impl Iterator<Item = &WriterObservation>> {
        self.active_writers
            .as_ref()
            .map(|rows| rows.iter().map(|row| &row.0))
    }

    pub(crate) fn candidates(&self) -> impl Iterator<Item = &CandidateObservation> {
        self.candidates.iter().map(|row| &row.0)
    }
}

impl CandidateObservation {
    pub(crate) fn selector(&self) -> Result<Value> {
        serde_json::to_value(&self.work_item).context("cannot encode execution candidate selector")
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WriterObservation {
    pub identity: String,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub evidence: Option<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub write_resources: Option<Vec<String>>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CandidateObservation {
    work_item: Object<RecordSelector>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub evidence: Option<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub assignment: Option<Assignment>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub hold: Option<Hold>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub scope: Option<ScopeSettlement>,
}

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Assignment {
    Unassigned,
    Assigned,
}

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Hold {
    Clear,
    Held,
}

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ScopeSettlement {
    Settled,
    Unsettled,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct WritePair {
    left: Object<RecordSelector>,
    right: Object<RecordSelector>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum ComparisonScope {
    Bundle(Object<BundleScope>),
    Repository(Object<RepositoryScope>),
}

const SCOPE_ENTRY: &str = r#"scope entry must be {"bundle": ...} or {"repository": ...}"#;

impl<'de> Deserialize<'de> for ComparisonScope {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ScopeVisitor;

        impl<'de> Visitor<'de> for ScopeVisitor {
            type Value = ComparisonScope;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(SCOPE_ENTRY)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let key = map
                    .next_key::<String>()?
                    .ok_or_else(|| A::Error::custom(SCOPE_ENTRY))?;
                let scope = match key.as_str() {
                    "bundle" => ComparisonScope::Bundle(Object(BundleScope {
                        bundle: map.next_value()?,
                    })),
                    "repository" => ComparisonScope::Repository(Object(RepositoryScope {
                        repository: map.next_value()?,
                    })),
                    _ => return Err(A::Error::custom(SCOPE_ENTRY)),
                };
                if let Some(extra) = map.next_key::<String>()? {
                    return Err(A::Error::custom(if extra == key {
                        format!("duplicate field `{key}` in scope entry")
                    } else {
                        format!("unknown field `{extra}` in scope entry; {SCOPE_ENTRY}")
                    }));
                }
                Ok(scope)
            }
        }

        // Serde structs ordinarily accept positional arrays as well as objects.
        deserializer.deserialize_map(ScopeVisitor)
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RepositoryScope {
    repository: String,
}

#[derive(Clone, Copy, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ResourceKind {
    File,
    Directory,
    Shared,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ResourceClassification {
    pub resource: String,
    pub kind: ResourceKind,
    pub evidence: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PrerequisiteDisposition {
    dependent: Object<RecordSelector>,
    prerequisite: Object<RecordSelector>,
    disposition: SuppliedDisposition,
    evidence: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum SuppliedDisposition {
    Met,
    Unmet,
}

fn present_object<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<Object<T>>, D::Error> {
    Object::deserialize(deserializer).map(Some)
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordSelector {
    bundle: String,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    planning_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    id: Option<String>,
}

fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    // An omitted optional member is allowed. A supplied member must have the declared type.
    T::deserialize(deserializer).map(Some)
}

#[derive(Serialize)]
#[serde(transparent)]
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = Object<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }

        // Serde structs ordinarily accept positional arrays as well as objects.
        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}

/// One command-line option: a switch, or a flag that takes a value (`--name value` or
/// `--name=value`). Repeating a flag is an error unless it is declared repeatable.
#[derive(Clone, Copy)]
struct Flag {
    name: &'static str,
    takes_value: bool,
    repeatable: bool,
}

impl Flag {
    const fn switch(name: &'static str) -> Self {
        Self {
            name,
            takes_value: false,
            repeatable: false,
        }
    }

    const fn value(name: &'static str) -> Self {
        Self {
            name,
            takes_value: true,
            repeatable: false,
        }
    }

    const fn repeatable(self) -> Self {
        Self {
            repeatable: true,
            ..self
        }
    }
}

const JSON: Flag = Flag::switch("--json");
const DRY_RUN: Flag = Flag::switch("--dry-run");
const READ_ONLY: Flag = Flag::switch("--read-only");
const BUNDLE_ID: Flag = Flag::value("--bundle-id");
const REQUEST: Flag = Flag::value("--request");
const EXPECT: Flag = Flag::value("--expect");
const REPOSITORY: Flag = Flag::value("--repository");
const EXECUTION_FILE: Flag = Flag::value("--execution-file");

/// The options of one invocation, validated against its flag table.
struct ParsedOptions {
    command: &'static str,
    switches: BTreeSet<&'static str>,
    values: BTreeMap<&'static str, Vec<OsString>>,
}

impl ParsedOptions {
    fn flag(&self, name: &str) -> bool {
        self.switches.contains(name)
    }

    fn contains(&self, name: &str) -> bool {
        self.values.contains_key(name)
    }

    /// Whether no value flag remains, so `--request` is not combined with input flags.
    fn inputs_empty(&self) -> bool {
        self.values.is_empty()
    }

    fn take(&mut self, name: &str) -> Option<OsString> {
        self.values
            .remove(name)
            .and_then(|values| values.into_iter().next())
    }

    fn take_all(&mut self, name: &str) -> Vec<OsString> {
        self.values.remove(name).unwrap_or_default()
    }

    fn required(&mut self, name: &str) -> Result<OsString> {
        let command = self.command;
        self.take(name)
            .with_context(|| format!("{command} requires {name}"))
    }

    fn utf8(&self, name: &str, value: OsString) -> Result<String> {
        let command = self.command;
        value
            .into_string()
            .map_err(|_| anyhow::anyhow!("{command} {name} requires a UTF-8 value"))
    }

    fn text(&mut self, name: &str) -> Result<Option<String>> {
        self.take(name)
            .map(|value| self.utf8(name, value))
            .transpose()
    }

    fn text_all(&mut self, name: &str) -> Result<Vec<String>> {
        self.take_all(name)
            .into_iter()
            .map(|value| self.utf8(name, value))
            .collect()
    }

    fn required_text(&mut self, name: &str) -> Result<String> {
        let command = self.command;
        self.text(name)?
            .with_context(|| format!("{command} requires {name}"))
    }

    fn count(&mut self, name: &str) -> Result<Option<usize>> {
        let command = self.command;
        self.text(name)?
            .map(|value| {
                ensure!(
                    value.bytes().all(|byte| byte.is_ascii_digit()),
                    "{command} {name} requires a nonnegative integer"
                );
                value.parse().with_context(|| {
                    format!("{command} {name} requires a nonnegative integer within range")
                })
            })
            .transpose()
    }
}

/// Parse `args` against `flags`. Every value flag accepts `--name value` and `--name=value`;
/// an attached value keeps leading hyphens, and either form must be nonempty.
/// `invalid_option` replaces the unknown-option message for an argument that is not UTF-8.
fn parse_options(
    args: &[OsString],
    command: &'static str,
    invalid_option: Option<&str>,
    flags: &[Flag],
) -> Result<ParsedOptions> {
    let mut parsed = ParsedOptions {
        command,
        switches: BTreeSet::new(),
        values: BTreeMap::new(),
    };
    let mut args = args.iter();
    while let Some(option) = args.next() {
        let unknown =
            || anyhow::anyhow!("unknown {command} option or unexpected argument {option:?}");
        let Some(text) = option.to_str() else {
            return Err(invalid_option
                .map_or_else(unknown, |message| anyhow::Error::msg(message.to_owned())));
        };
        let (name, attached) = text
            .split_once('=')
            .map_or((text, None), |(name, value)| (name, Some(value)));
        let Some(flag) = flags.iter().find(|flag| flag.name == name) else {
            return Err(unknown());
        };
        if !flag.takes_value {
            if attached.is_some() {
                return Err(unknown());
            }
            ensure!(
                parsed.switches.insert(flag.name),
                "{command} repeats {name}"
            );
            continue;
        }
        let value = match attached {
            Some(value) => {
                ensure!(!value.is_empty(), "{command} {name} requires a value");
                OsString::from(value)
            }
            None => read_option_value(&mut args, command, name)?.clone(),
        };
        let seen = parsed.values.entry(flag.name).or_default();
        ensure!(
            flag.repeatable || seen.is_empty(),
            "{command} repeats {name}"
        );
        seen.push(value);
    }
    Ok(parsed)
}

/// How a read-only Planning report is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputMode {
    /// One JSON object, the complete machine form.
    Json,
    /// The readable report, with bounded passage text where the operation bounds it.
    Text,
    /// The readable report with every resolved passage inline (`--full`).
    FullText,
}

impl OutputMode {
    pub fn json(self) -> bool {
        self == Self::Json
    }
}

pub fn parse_context(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
) -> Result<(Value, OutputMode)> {
    parse_flags(args, stdin, cwd, Assessment::Context)
}

pub fn parse_available(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
) -> Result<(Value, bool)> {
    parse_flags(args, stdin, cwd, Assessment::Available)
        .map(|(request, mode)| (request, mode.json()))
}

pub fn parse_prepare(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
) -> Result<(Value, OutputMode)> {
    parse_flags(args, stdin, cwd, Assessment::Prepare)
}

pub fn parse_start(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
) -> Result<(Value, bool, bool)> {
    const COMMAND: &str = "plan start";
    const FLAGS: &[Flag] = &[
        JSON,
        DRY_RUN,
        BUNDLE_ID,
        Flag::value("--record"),
        Flag::value("--started-by"),
        Flag::value("--evidence"),
        Flag::value("--progress-file"),
        Flag::value("--starts-file"),
        EXPECT,
        REQUEST,
    ];
    let mut options = parse_options(args, COMMAND, Some("invalid plan start option"), FLAGS)?;
    let json = options.flag("--json");
    let dry_run = options.flag("--dry-run");
    let request = if let Some(request) = options.take("--request") {
        ensure!(
            options.inputs_empty(),
            "{COMMAND} --request cannot be combined with input flags"
        );
        parse_start_request(&read_request_bytes(cwd, stdin, &request)?)?
    } else {
        let bundle = options.required_text("--bundle-id")?;
        let base = options.text("--expect")?;
        let starts = if let Some(file) = options.take("--starts-file") {
            ensure!(
                options.inputs_empty(),
                "{COMMAND} --starts-file cannot be combined with single-record flags"
            );
            let path = cwd.join(file);
            let bytes = fs::read(&path)
                .with_context(|| format!("cannot read --starts-file {}", path.display()))?;
            serde_json::from_slice(&bytes).context("invalid --starts-file JSON array")?
        } else {
            let record = options.required_text("--record")?;
            let started_by = options.required_text("--started-by")?;
            let evidence = options.required_text("--evidence")?;
            let path = cwd.join(options.required("--progress-file")?);
            let progress = fs::read_to_string(&path)
                .with_context(|| format!("cannot read UTF-8 --progress-file {}", path.display()))?;
            vec![Object(StartEntry {
                record: record_selector(&bundle, record),
                started_by,
                evidence,
                progress,
            })]
        };
        normalize_start(Request {
            operation: START.to_owned(),
            scope: [Object(BundleScope { bundle })],
            input: Object(StartInput { starts, base }),
        })?
    };
    ensure!(
        dry_run || request["input"].get("base").is_some(),
        "{COMMAND} apply requires a checked write base"
    );
    Ok((request, json, dry_run))
}

pub fn parse_complete(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
) -> Result<(Value, bool, bool)> {
    const COMMAND: &str = "plan complete";
    const FLAGS: &[Flag] = &[
        JSON,
        DRY_RUN,
        BUNDLE_ID,
        Flag::value("--record"),
        Flag::value("--outcome-file"),
        Flag::value("--evidence").repeatable(),
        EXPECT,
        REQUEST,
    ];
    let mut options = parse_options(args, COMMAND, Some("invalid plan complete option"), FLAGS)?;
    let json = options.flag("--json");
    let dry_run = options.flag("--dry-run");
    let request = if let Some(request) = options.take("--request") {
        ensure!(
            options.inputs_empty(),
            "{COMMAND} --request cannot be combined with input flags"
        );
        parse_complete_request(&read_request_bytes(cwd, stdin, &request)?)?
    } else {
        let bundle = options.required_text("--bundle-id")?;
        let record = record_selector(&bundle, options.required_text("--record")?);
        let path = cwd.join(options.required("--outcome-file")?);
        let outcome = fs::read_to_string(&path)
            .with_context(|| format!("cannot read UTF-8 --outcome-file {}", path.display()))?;
        let base = options.text("--expect")?;
        let evidence = options.text_all("--evidence")?;
        normalize_complete(Request {
            operation: COMPLETE.to_owned(),
            scope: [Object(BundleScope { bundle })],
            input: Object(CompleteInput {
                record,
                outcome,
                evidence,
                member_dispositions: Vec::new(),
                base,
            }),
        })?
    };
    ensure!(
        dry_run || request["input"].get("base").is_some(),
        "{COMMAND} apply requires a checked write base"
    );
    Ok((request, json, dry_run))
}

pub fn parse_add(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
) -> Result<(Value, bool, bool)> {
    const COMMAND: &str = "plan add";
    const FLAGS: &[Flag] = &[
        JSON,
        DRY_RUN,
        READ_ONLY,
        BUNDLE_ID,
        Flag::value("--kind"),
        Flag::value("--title"),
        Flag::value("--slug"),
        Flag::value("--body-file"),
        Flag::value("--parent"),
        Flag::value("--planning-id"),
        Flag::value("--wave"),
        Flag::value("--reading-file"),
        Flag::value("--outcome"),
        Flag::value("--integration-check"),
        Flag::value("--write-resource").repeatable(),
        Flag::value("--depends-on").repeatable(),
        Flag::value("--specification").repeatable(),
        EXPECT,
        REQUEST,
    ];
    let mut options = parse_options(args, COMMAND, Some("invalid plan add option"), FLAGS)?;
    let json = options.flag("--json");
    let dry_run = options.flag("--dry-run");
    let read_only = options.flag("--read-only");
    let request = if let Some(request) = options.take("--request") {
        ensure!(
            options.inputs_empty() && !read_only,
            "{COMMAND} --request cannot be combined with input flags"
        );
        parse_add_request(&read_request_bytes(cwd, stdin, &request)?)?
    } else {
        let resources = options.text_all("--write-resource")?;
        let dependencies = options.text_all("--depends-on")?;
        let specifications = options
            .text_all("--specification")?
            .into_iter()
            .map(|value| {
                let (bundle, id) = crate::plan_read::qualified_locator(&value)
                    .with_context(|| format!("invalid qualified Specification {value:?}"))?;
                Ok(Object(QualifiedConcept {
                    bundle: bundle.to_owned(),
                    id: id.to_owned(),
                }))
            })
            .collect::<Result<Vec<_>>>()?;
        ensure!(
            !read_only || resources.is_empty(),
            "{COMMAND} cannot combine --read-only and --write-resource"
        );
        let bundle = options.required_text("--bundle-id")?;
        let kind = match options.required_text("--kind")?.as_str() {
            "work-item" => AddKind::WorkItem,
            "increment" => AddKind::Increment,
            _ => bail!("{COMMAND} --kind requires work-item or increment"),
        };
        let body_path = cwd.join(options.required("--body-file")?);
        let body = fs::read_to_string(&body_path)
            .with_context(|| format!("cannot read UTF-8 --body-file {}", body_path.display()))?;
        let reading = options
            .take("--reading-file")
            .map(|file| {
                let path = cwd.join(file);
                let bytes = fs::read(&path)
                    .with_context(|| format!("cannot read --reading-file {}", path.display()))?;
                serde_json::from_slice(&bytes).context("invalid --reading-file JSON array")
            })
            .transpose()?;
        let checkpoint = match (
            options.text("--outcome")?,
            options.text("--integration-check")?,
        ) {
            (Some(outcome), Some(integration_check)) => Some(Object(AddCheckpoint {
                outcome,
                integration_check,
            })),
            (None, None) => None,
            _ => bail!("{COMMAND} requires --outcome and --integration-check together"),
        };
        let input = AddInput {
            kind,
            title: options.required_text("--title")?,
            slug: options.required_text("--slug")?,
            body,
            parent: options
                .text("--parent")?
                .map(|value| record_selector(&bundle, value)),
            planning_id: options.text("--planning-id")?,
            specifications,
            depends_on: (!dependencies.is_empty()).then(|| {
                dependencies
                    .into_iter()
                    .map(|value| record_selector(&bundle, value))
                    .collect()
            }),
            wave: options
                .text("--wave")?
                .map(|value| {
                    let wave: i64 = value.parse().context("invalid --wave integer")?;
                    positive_wave(wave).context(WAVE_POSITIVE)
                })
                .transpose()?,
            complexity: None,
            write_resources: (read_only || !resources.is_empty()).then_some(resources),
            reading,
            checkpoint,
            base: options.text("--expect")?,
        };
        normalize_add(Request {
            operation: ADD.to_owned(),
            scope: [Object(BundleScope { bundle })],
            input: Object(input),
        })?
    };
    ensure_add_base(&request, dry_run)?;
    Ok((request, json, dry_run))
}

pub fn parse_depend(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
) -> Result<(Value, bool, bool)> {
    const COMMAND: &str = "plan depend";
    const FLAGS: &[Flag] = &[
        JSON,
        DRY_RUN,
        BUNDLE_ID,
        Flag::value("--record"),
        Flag::value("--add").repeatable(),
        Flag::value("--remove").repeatable(),
        EXPECT,
        REQUEST,
    ];
    let mut options = parse_options(args, COMMAND, Some("invalid plan depend option"), FLAGS)?;
    let json = options.flag("--json");
    let dry_run = options.flag("--dry-run");
    let request = if let Some(request) = options.take("--request") {
        ensure!(
            options.inputs_empty(),
            "{COMMAND} --request cannot be combined with input flags"
        );
        parse_depend_request(&read_request_bytes(cwd, stdin, &request)?)?
    } else {
        let bundle = options.required_text("--bundle-id")?;
        let record = record_selector(&bundle, options.required_text("--record")?);
        let selectors = |values: Vec<String>| {
            values
                .into_iter()
                .map(|value| record_selector(&bundle, value))
                .collect()
        };
        let add = selectors(options.text_all("--add")?);
        let remove = selectors(options.text_all("--remove")?);
        let base = options.text("--expect")?;
        normalize_depend(Request {
            operation: DEPEND.to_owned(),
            scope: [Object(BundleScope { bundle })],
            input: Object(DependInput {
                record,
                add,
                remove,
                base,
            }),
        })?
    };
    let input = &request["input"];
    if input.get("add").is_none() && input.get("remove").is_none() {
        ensure!(
            !dry_run,
            "{COMMAND} inspection is read-only; --dry-run requires --add or --remove"
        );
    } else {
        ensure!(
            dry_run || input.get("base").is_some(),
            "{COMMAND} apply requires a checked write base"
        );
    }
    Ok((request, json, dry_run))
}

const ADD_APPLY_INPUTS: &str =
    "plan add apply requires the selected Planning ID and a checked write base";

pub fn ensure_add_base(request: &Value, dry_run: bool) -> Result<()> {
    ensure!(
        dry_run
            || (request["input"].get("base").is_some()
                && request["input"].get("planning_id").is_some()),
        ADD_APPLY_INPUTS
    );
    Ok(())
}

fn record_selector(bundle: &str, record: String) -> Object<RecordSelector> {
    let (id, planning_id) = if record.starts_with('/') {
        (Some(record), None)
    } else {
        (None, Some(record))
    };
    Object(RecordSelector {
        bundle: bundle.to_owned(),
        planning_id,
        id,
    })
}

fn read_request_bytes(cwd: &Path, stdin: &mut dyn Read, request: &OsString) -> Result<Vec<u8>> {
    if request == "-" {
        let mut bytes = Vec::new();
        stdin
            .read_to_end(&mut bytes)
            .context("cannot read --request from standard input")?;
        Ok(bytes)
    } else {
        let path = cwd.join(request);
        fs::read(&path).with_context(|| format!("cannot read --request {}", path.display()))
    }
}

/// The assessment operations that share one flag-driven parser.
#[derive(Clone, Copy)]
enum Assessment {
    Context,
    Available,
    Check,
    Parallel,
    Prepare,
    Scope,
}

const FULL: Flag = Flag::switch("--full");
const CONTEXT_FLAGS: &[Flag] = &[BUNDLE_ID, Flag::value("--record"), REQUEST, JSON, FULL];
const AVAILABLE_FLAGS: &[Flag] = &[
    BUNDLE_ID,
    Flag::value("--increment"),
    Flag::value("--record"),
    Flag::switch("--compact"),
    REQUEST,
    JSON,
];
const CHECK_FLAGS: &[Flag] = &[
    BUNDLE_ID,
    Flag::value("--increment"),
    REPOSITORY,
    REQUEST,
    JSON,
];
const PARALLEL_FLAGS: &[Flag] = &[
    BUNDLE_ID,
    Flag::value("--increment"),
    REPOSITORY,
    Flag::value("--builders"),
    Flag::value("--alternatives"),
    EXECUTION_FILE,
    REQUEST,
    JSON,
];
const PREPARE_FLAGS: &[Flag] = &[
    BUNDLE_ID,
    Flag::value("--record").repeatable(),
    EXECUTION_FILE,
    REQUEST,
    JSON,
    FULL,
];
const SCOPE_FLAGS: &[Flag] = &[
    BUNDLE_ID,
    Flag::value("--root"),
    Flag::value("--direction"),
    REQUEST,
    JSON,
];

impl Assessment {
    fn command(self) -> &'static str {
        match self {
            Self::Context => "plan context",
            Self::Available => "plan available",
            Self::Check => "plan check",
            Self::Parallel => "plan parallel",
            Self::Prepare => "plan prepare-dispatch",
            Self::Scope => "plan scope",
        }
    }

    fn selector_option(self) -> &'static str {
        match self {
            Self::Context | Self::Prepare => "--record",
            Self::Available | Self::Check | Self::Parallel => "--increment",
            Self::Scope => "--root",
        }
    }

    fn flags(self) -> &'static [Flag] {
        match self {
            Self::Context => CONTEXT_FLAGS,
            Self::Available => AVAILABLE_FLAGS,
            Self::Check => CHECK_FLAGS,
            Self::Parallel => PARALLEL_FLAGS,
            Self::Prepare => PREPARE_FLAGS,
            Self::Scope => SCOPE_FLAGS,
        }
    }
}

fn parse_flags(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
    kind: Assessment,
) -> Result<(Value, OutputMode)> {
    let command = kind.command();
    let selector_option = kind.selector_option();
    let mut options = parse_options(args, command, None, kind.flags())?;
    // Only Context and Prepare Dispatch list --full in their flag tables.
    let mode = match (options.flag("--json"), options.flag("--full")) {
        (true, true) => {
            bail!("{command} --full applies to the text report and cannot be combined with --json")
        }
        (true, false) => OutputMode::Json,
        (false, true) => OutputMode::FullText,
        (false, false) => OutputMode::Text,
    };
    let bundle = options.text("--bundle-id")?;
    let selectors = options.text_all(selector_option)?;
    let repository = options.text("--repository")?;
    let builders = options.count("--builders")?;
    let alternatives = options.count("--alternatives")?;
    let direction = options.text("--direction")?;
    let execution_file = options.take("--execution-file");
    let available_record = if matches!(kind, Assessment::Available) {
        options.text("--record")?
    } else {
        None
    };
    let compact = options.flag("--compact");

    let normalized = if let Some(request) = options.take("--request") {
        ensure!(
            bundle.is_none() && selectors.is_empty(),
            "{command} --request cannot be combined with --bundle-id or {selector_option}"
        );
        ensure!(
            builders.is_none() && alternatives.is_none() && execution_file.is_none(),
            "{command} --request cannot be combined with --builders, --alternatives or --execution-file"
        );
        ensure!(
            direction.is_none(),
            "{command} --request cannot be combined with --direction"
        );
        ensure!(
            repository.is_none(),
            "{command} --request cannot be combined with --repository"
        );
        ensure!(
            available_record.is_none() && !compact,
            "{command} --request cannot be combined with --record or --compact"
        );
        let bytes = read_request_bytes(cwd, stdin, &request)?;
        match kind {
            Assessment::Context => parse_context_request(&bytes)?,
            Assessment::Available => parse_available_request(&bytes)?,
            Assessment::Check => parse_structure_request(&bytes)?,
            Assessment::Parallel => parse_parallel_request(&bytes)?,
            Assessment::Prepare => parse_prepare_request(&bytes)?,
            Assessment::Scope => parse_scope_request(&bytes)?,
        }
    } else {
        let bundle = bundle.with_context(|| format!("{command} requires --bundle-id"))?;
        let selector = |record| record_selector(&bundle, record);
        let scope = [Object(BundleScope {
            bundle: bundle.clone(),
        })];
        let comparison_scope = || {
            let mut scope = vec![ComparisonScope::Bundle(Object(BundleScope {
                bundle: bundle.clone(),
            }))];
            if let Some(repository) = repository {
                scope.push(ComparisonScope::Repository(Object(RepositoryScope {
                    repository,
                })));
            }
            scope
        };
        let record = selectors.first().cloned();
        match kind {
            Assessment::Context => {
                let record = selector(record.context("plan context requires --record")?);
                normalize_context(Request {
                    operation: CONTEXT.to_owned(),
                    scope,
                    input: Object(ContextInput { record }),
                })?
            }
            Assessment::Available => normalize_available(Request {
                operation: AVAILABLE.to_owned(),
                scope,
                input: Object(AvailableInput {
                    increment: record.map(selector),
                    record: available_record.map(selector),
                    compact,
                    prerequisite_dispositions: Vec::new(),
                }),
            })?,
            Assessment::Check => normalize_structure(Request {
                operation: STRUCTURE.to_owned(),
                scope: comparison_scope(),
                input: Object(StructureInput {
                    increment: record.map(selector),
                    pairs: Vec::new(),
                    resource_kinds: Vec::new(),
                }),
            })?,
            Assessment::Parallel => {
                let builders = builders.context("plan parallel requires --builders")?;
                let execution = execution_file
                    .map(|file| read_execution_file(cwd, Path::new(&file)))
                    .transpose()?;
                normalize_parallel(Request {
                    operation: PARALLEL.to_owned(),
                    scope: comparison_scope(),
                    input: Object(ParallelInput {
                        builders: NonZeroUsize::new(builders).context(BUILDERS_POSITIVE)?,
                        alternatives: alternatives.unwrap_or_else(default_alternatives),
                        increment: record.map(selector),
                        prerequisite_dispositions: Vec::new(),
                        resource_kinds: Vec::new(),
                        execution,
                    }),
                })?
            }
            Assessment::Prepare => {
                let execution = execution_file
                    .map(|file| read_execution_file(cwd, Path::new(&file)))
                    .transpose()?;
                normalize_prepare(Request {
                    operation: PREPARE.to_owned(),
                    scope: Vec::from(scope.map(ComparisonScope::Bundle)),
                    input: Object(PrepareInput {
                        records: selectors.into_iter().map(selector).collect(),
                        prerequisite_dispositions: Vec::new(),
                        resource_kinds: Vec::new(),
                        execution,
                    }),
                })?
            }
            Assessment::Scope => {
                let root = record.context("plan scope requires --root")?;
                let direction = direction.context("plan scope requires --direction")?;
                let (direction, root) = match direction.as_str() {
                    "work-item-to-product" => (ScopeDirection::WorkItemToProduct, selector(root)),
                    "design-to-planning" => {
                        let (product, path) = root
                            .strip_prefix("okf://")
                            .and_then(|locator| locator.split_once('/'))
                            .context("plan scope --root requires an exact okf:// design reference for design-to-planning")?;
                        (
                            ScopeDirection::DesignToPlanning,
                            Object(RecordSelector {
                                bundle: product.to_owned(),
                                id: Some(format!("/{path}")),
                                planning_id: None,
                            }),
                        )
                    }
                    _ => bail!(
                        "plan scope --direction requires work-item-to-product or design-to-planning"
                    ),
                };
                normalize_scope(Request {
                    operation: SCOPE.to_owned(),
                    scope,
                    input: Object(ScopeInput { direction, root }),
                })?
            }
        }
    };
    Ok((normalized, mode))
}

pub fn parse_structure(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
) -> Result<(Value, bool)> {
    parse_flags(args, stdin, cwd, Assessment::Check).map(|(request, mode)| (request, mode.json()))
}

pub fn parse_parallel(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
) -> Result<(Value, bool)> {
    parse_flags(args, stdin, cwd, Assessment::Parallel)
        .map(|(request, mode)| (request, mode.json()))
}

pub fn parse_scope(args: &[OsString], stdin: &mut dyn Read, cwd: &Path) -> Result<(Value, bool)> {
    parse_flags(args, stdin, cwd, Assessment::Scope).map(|(request, mode)| (request, mode.json()))
}

pub fn parse_retirement(
    args: &[OsString],
    stdin: &mut dyn Read,
    cwd: &Path,
) -> Result<(Value, bool)> {
    const COMMAND: &str = "plan retirement-preflight";
    const FLAGS: &[Flag] = &[
        JSON,
        BUNDLE_ID,
        Flag::value("--record"),
        REPOSITORY,
        Flag::value("--final-file"),
        Flag::value("--revision"),
        Flag::value("--baseline-path"),
        REQUEST,
    ];
    let mut options = parse_options(
        args,
        COMMAND,
        Some("invalid retirement preflight option"),
        FLAGS,
    )?;
    let json = options.flag("--json");
    if let Some(request) = options.take("--request") {
        ensure!(
            options.inputs_empty(),
            "{COMMAND} --request cannot be combined with input flags"
        );
        return Ok((
            parse_retirement_request(&read_request_bytes(cwd, stdin, &request)?)?,
            json,
        ));
    }
    let bundle = options.required_text("--bundle-id")?;
    let record = record_selector(&bundle, options.required_text("--record")?);
    let repository = options.required_text("--repository")?;
    let final_file = options.required_text("--final-file")?;
    let baseline = if options.contains("--revision") || options.contains("--baseline-path") {
        Some(Object(RetirementBaseline {
            revision: options.required_text("--revision")?,
            path: options.required_text("--baseline-path")?,
        }))
    } else {
        None
    };
    let request = normalize_retirement(Request {
        operation: RETIREMENT.to_owned(),
        scope: [
            ComparisonScope::Bundle(Object(BundleScope { bundle })),
            ComparisonScope::Repository(Object(RepositoryScope { repository })),
        ],
        input: Object(RetirementInput {
            record,
            final_file,
            baseline,
        }),
    })?;
    Ok((request, json))
}

fn read_option_value<'a>(
    args: &mut impl Iterator<Item = &'a OsString>,
    command: &str,
    option: &str,
) -> Result<&'a OsString> {
    args.next()
        .filter(|value| !value.is_empty() && !value.as_encoded_bytes().starts_with(b"--"))
        .with_context(|| format!("{command} {option} requires a value as the next argument"))
}

pub fn parse_context_request(bytes: &[u8]) -> Result<Value> {
    // Decode fields directly so serde rejects duplicate members before building a Value.
    let Object(request) =
        serde_json::from_slice(bytes).context("invalid plan context JSON request")?;
    normalize_context(request)
}

pub fn parse_assessment_request(bytes: &[u8]) -> Result<Value> {
    #[derive(Deserialize)]
    struct Operation {
        operation: String,
    }
    let Object(operation): Object<Operation> =
        serde_json::from_slice(bytes).context("invalid assessment JSON request")?;
    match operation.operation.as_str() {
        CONTEXT => parse_context_request(bytes),
        AVAILABLE => parse_available_request(bytes),
        STRUCTURE => parse_structure_request(bytes),
        PARALLEL => parse_parallel_request(bytes),
        PREPARE => parse_prepare_request(bytes),
        START => parse_start_request(bytes),
        COMPLETE => parse_complete_request(bytes),
        ADD => parse_add_request(bytes),
        DEPEND => parse_depend_request(bytes),
        SCOPE => parse_scope_request(bytes),
        RETIREMENT => parse_retirement_request(bytes),
        operation => bail!("unsupported assessment operation {operation:?}"),
    }
}

fn parse_retirement_request(bytes: &[u8]) -> Result<Value> {
    let Object(request) =
        serde_json::from_slice(bytes).context("invalid plan retirement-preflight JSON request")?;
    normalize_retirement(request)
}

type RetirementWire = Request<RetirementInput, [ComparisonScope; 2]>;

/// A validated `retirement-preflight` request, as the assessment reads it.
pub(crate) struct RetirementRequest {
    pub bundle: String,
    pub repository: String,
    pub record: RecordSelector,
    pub final_file: String,
    pub baseline: Option<RetirementBaseline>,
}

impl RetirementRequest {
    /// Read a request that `parse_retirement` or `parse_assessment_request` normalized.
    pub(crate) fn from_normalized(value: &Value) -> Result<Self> {
        let Object(wire) = Object::<RetirementWire>::deserialize(value)
            .context("invalid normalized plan retirement-preflight request")?;
        Self::try_from(wire)
    }
}

impl TryFrom<RetirementWire> for RetirementRequest {
    type Error = anyhow::Error;

    fn try_from(wire: RetirementWire) -> Result<Self> {
        let bundle = validate_retirement(&wire)?.to_owned();
        let repository = wire
            .scope
            .into_iter()
            .find_map(|entry| match entry {
                ComparisonScope::Repository(Object(scope)) => Some(scope.repository),
                ComparisonScope::Bundle(_) => None,
            })
            .context("plan retirement-preflight requires a repository scope")?;
        let Object(input) = wire.input;
        let Object(record) = input.record;
        Ok(Self {
            bundle,
            repository,
            record,
            final_file: input.final_file,
            baseline: input.baseline.map(|Object(baseline)| baseline),
        })
    }
}

fn normalize_retirement(request: RetirementWire) -> Result<Value> {
    validate_retirement(&request)?;
    serde_json::to_value(request).context("cannot normalize plan retirement-preflight request")
}

fn validate_retirement(request: &RetirementWire) -> Result<&str> {
    let command = "plan retirement-preflight";
    validate_operation(&request.operation, RETIREMENT, command)?;
    let bundle = comparison_bundle(&request.scope, command)?;
    validate_selector(&request.input.0.record.0, bundle, "record")?;
    validate_repository_path(&request.input.0.final_file)?;
    if let Some(Object(baseline)) = &request.input.0.baseline {
        validate_repository_path(&baseline.path)?;
        ensure!(
            matches!(baseline.revision.len(), 40 | 64)
                && baseline
                    .revision
                    .bytes()
                    .all(|byte| byte.is_ascii_hexdigit()),
            "revision must be a full Git commit ID"
        );
    }
    Ok(bundle)
}

fn validate_repository_path(path: &str) -> Result<()> {
    ensure!(
        !path.contains('\0') && path.split('/').all(|part| !matches!(part, "" | "." | "..")),
        "expected a repository-relative file path, got {path:?}"
    );
    Ok(())
}

fn parse_start_request(bytes: &[u8]) -> Result<Value> {
    let Object(request) =
        serde_json::from_slice(bytes).context("invalid plan start JSON request")?;
    normalize_start(request)
}

fn normalize_start(request: Request<StartInput>) -> Result<Value> {
    validate_start(&request)?;
    serde_json::to_value(request).context("cannot normalize plan start request")
}

fn validate_start(request: &Request<StartInput>) -> Result<()> {
    let bundle = request_bundle(request, START, "plan start")?;
    let input = &request.input.0;
    ensure!(
        !input.starts.is_empty(),
        "plan start requires at least one observed start"
    );
    let mut selectors = BTreeSet::new();
    for Object(start) in &input.starts {
        validate_selector(&start.record.0, bundle, "input.starts.record")?;
        let record = &start.record.0;
        ensure!(
            selectors.insert((record.id.as_deref(), record.planning_id.as_deref())),
            "plan start repeats a start selector"
        );
        for (name, value) in [
            ("started_by", &start.started_by),
            ("evidence", &start.evidence),
        ] {
            ensure!(
                !value.trim().is_empty() && !value.chars().any(char::is_control),
                "plan start requires a nonempty single-line {name} for each observation"
            );
        }
        ensure!(
            !start.progress.trim().is_empty(),
            "plan start requires nonempty Markdown progress for each observation"
        );
    }
    Ok(())
}

fn parse_complete_request(bytes: &[u8]) -> Result<Value> {
    let Object(request) =
        serde_json::from_slice(bytes).context("invalid plan complete JSON request")?;
    normalize_complete(request)
}

fn normalize_complete(request: Request<CompleteInput>) -> Result<Value> {
    validate_complete(&request)?;
    serde_json::to_value(request).context("cannot normalize plan complete request")
}

fn validate_complete(request: &Request<CompleteInput>) -> Result<()> {
    let bundle = request_bundle(request, COMPLETE, "plan complete")?;
    let input = &request.input.0;
    validate_selector(&input.record.0, bundle, "input.record")?;
    ensure!(
        !input.outcome.trim().is_empty(),
        "plan complete requires a nonempty Markdown outcome"
    );
    ensure!(
        !input.evidence.is_empty(),
        "plan complete requires evidence"
    );
    let usable_locator = |locator: &str| {
        !locator.is_empty() && locator.trim() == locator && !locator.chars().any(char::is_control)
    };
    let mut evidence = BTreeSet::new();
    for locator in &input.evidence {
        ensure!(
            usable_locator(locator),
            "plan complete requires nonempty single-line evidence locators"
        );
        ensure!(
            evidence.insert(locator),
            "plan complete repeats an evidence locator"
        );
    }
    let mut members = BTreeSet::new();
    for Object(disposition) in &input.member_dispositions {
        let record = &disposition.record.0;
        validate_selector(record, bundle, "input.member_dispositions.record")?;
        ensure!(
            members.insert((record.id.as_deref(), record.planning_id.as_deref())),
            "plan complete repeats a member disposition selector"
        );
        ensure!(
            usable_locator(&disposition.evidence),
            "plan complete requires nonempty single-line disposition evidence"
        );
    }
    Ok(())
}

fn parse_add_request(bytes: &[u8]) -> Result<Value> {
    let Object(request) = serde_json::from_slice(bytes).context("invalid plan add JSON request")?;
    normalize_add(request)
}

fn normalize_add(request: Request<AddInput>) -> Result<Value> {
    validate_add(&request)?;
    serde_json::to_value(request).context("cannot normalize plan add request")
}

fn validate_add(request: &Request<AddInput>) -> Result<()> {
    const COMMAND: &str = "plan add";
    let bundle = request_bundle(request, ADD, COMMAND)?;
    let input = &request.input.0;
    let nonblank = |value: &str| !value.trim().is_empty() && !value.contains('\0');
    ensure!(
        nonblank(&input.title) && !input.title.chars().any(char::is_control),
        "{COMMAND} requires a nonblank single-line title"
    );
    ensure!(
        nonblank(&input.body),
        "{COMMAND} requires a nonblank Markdown body"
    );
    ensure!(
        input.slug.split('-').all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        }),
        "{COMMAND} requires a lowercase, hyphen-separated slug"
    );
    if let Some(parent) = &input.parent {
        validate_selector(&parent.0, bundle, "input.parent")?;
    }
    if input.kind == AddKind::WorkItem {
        ensure!(
            input.parent.is_some(),
            "{COMMAND} WorkItem requires a parent"
        );
        ensure!(
            input.checkpoint.is_none(),
            "{COMMAND} WorkItem cannot have a checkpoint"
        );
        ensure!(
            input.planning_id.as_deref().is_none_or(|id| {
                id.rsplit_once('-').is_some_and(|(prefix, counter)| {
                    valid_increment_id(prefix)
                        && !counter.is_empty()
                        && !counter.starts_with('0')
                        && counter.bytes().all(|byte| byte.is_ascii_digit())
                })
            }),
            "{COMMAND} WorkItem requires a valid Planning ID"
        );
    } else {
        ensure!(
            input.planning_id.as_deref().is_some_and(valid_increment_id),
            "{COMMAND} Increment requires a valid Planning ID"
        );
        let checkpoint = &input
            .checkpoint
            .as_ref()
            .context("plan add Increment requires a checkpoint")?
            .0;
        ensure!(
            nonblank(&checkpoint.outcome) && nonblank(&checkpoint.integration_check),
            "{COMMAND} requires a nonblank outcome and integration check"
        );
        ensure!(
            input.wave.is_none()
                && input.complexity.is_none()
                && input.write_resources.is_none()
                && input.reading.is_none(),
            "{COMMAND} Increment cannot have WorkItem-only fields"
        );
    }
    let mut specs = BTreeSet::new();
    for Object(specification) in &input.specifications {
        let bundle = &specification.bundle;
        let id = &specification.id;
        let locator = format!("okf://{bundle}{id}");
        ensure!(
            crate::plan_read::qualified_locator(&locator) == Some((bundle, id)),
            "invalid qualified Specification {locator:?}"
        );
        ensure!(
            specs.insert((bundle, id)),
            "{COMMAND} repeats a Specification"
        );
    }
    let mut prerequisites = BTreeSet::new();
    for Object(record) in input.depends_on.iter().flatten() {
        validate_selector(record, bundle, "input.depends_on")?;
        ensure!(
            prerequisites.insert((&record.id, &record.planning_id)),
            "{COMMAND} repeats a prerequisite selector"
        );
    }
    let mut resources = BTreeSet::new();
    for resource in input.write_resources.iter().flatten() {
        ensure!(
            nonblank(resource),
            "{COMMAND} requires nonblank write resources"
        );
        ensure!(
            resources.insert(resource),
            "{COMMAND} repeats a write resource"
        );
    }
    for reading in input.reading.iter().flatten() {
        ensure!(
            crate::plan_read::valid_reading_declaration(&serde_json::to_value(reading)?),
            "{COMMAND} reading requires a qualified concept, nonblank purpose, and an optional nonempty heading path"
        );
    }
    Ok(())
}

fn parse_depend_request(bytes: &[u8]) -> Result<Value> {
    let Object(request) =
        serde_json::from_slice(bytes).context("invalid plan depend JSON request")?;
    normalize_depend(request)
}

fn normalize_depend(request: Request<DependInput>) -> Result<Value> {
    validate_depend(&request)?;
    serde_json::to_value(request).context("cannot normalize plan depend request")
}

fn validate_depend(request: &Request<DependInput>) -> Result<()> {
    const COMMAND: &str = "plan depend";
    let bundle = request_bundle(request, DEPEND, COMMAND)?;
    let input = &request.input.0;
    validate_selector(&input.record.0, bundle, "input.record")?;
    let key = |record: &RecordSelector| (record.id.clone(), record.planning_id.clone());
    let mut added = BTreeSet::new();
    for Object(record) in &input.add {
        validate_selector(record, bundle, "input.add")?;
        ensure!(
            added.insert(key(record)),
            "{COMMAND} repeats an added prerequisite selector"
        );
    }
    let mut removed = BTreeSet::new();
    for Object(record) in &input.remove {
        validate_selector(record, bundle, "input.remove")?;
        ensure!(
            removed.insert(key(record)),
            "{COMMAND} repeats a removed prerequisite selector"
        );
        ensure!(
            !added.contains(&key(record)),
            "{COMMAND} cannot add and remove the same prerequisite selector"
        );
    }
    ensure!(
        input.base.is_none() || !(input.add.is_empty() && input.remove.is_empty()),
        "{COMMAND} inspection is read-only and takes no write base"
    );
    Ok(())
}

/// A validated `depend` request, as the command reads it.
pub(crate) struct DependRequest {
    pub bundle: String,
    /// The normalized selector of the record whose prerequisites are inspected or changed.
    pub record: Value,
    /// The normalized selectors of prerequisites to add, in request order.
    pub add: Vec<Value>,
    /// The normalized selectors of prerequisites to remove, in request order.
    pub remove: Vec<Value>,
    pub base: Option<String>,
}

impl DependRequest {
    /// Read a request that `parse_depend` or `parse_assessment_request` normalized.
    pub(crate) fn from_normalized(value: &Value) -> Result<Self> {
        let Object(wire) = Object::<Request<DependInput>>::deserialize(value)
            .context("invalid normalized plan depend request")?;
        validate_depend(&wire)?;
        let [Object(scope)] = wire.scope;
        let Object(input) = wire.input;
        let selectors = |rows: Vec<Object<RecordSelector>>| {
            rows.into_iter()
                .map(selector_value)
                .collect::<Result<Vec<_>>>()
        };
        Ok(Self {
            bundle: scope.bundle,
            record: selector_value(input.record)?,
            add: selectors(input.add)?,
            remove: selectors(input.remove)?,
            base: input.base,
        })
    }

    /// Whether the request only inspects the record's prerequisites and dependents.
    pub(crate) fn inspects(&self) -> bool {
        self.add.is_empty() && self.remove.is_empty()
    }
}

/// A validated `start` request, as the write reads it.
pub(crate) struct StartRequest {
    pub bundle: String,
    pub starts: Vec<StartObservation>,
    pub base: Option<String>,
}

pub(crate) struct StartObservation {
    /// The normalized selector of the started record.
    pub record: Value,
    pub started_by: String,
    pub evidence: String,
    pub progress: String,
}

impl StartRequest {
    /// Read a request that `parse_start` or `parse_assessment_request` normalized.
    pub(crate) fn from_normalized(value: &Value) -> Result<Self> {
        let Object(wire) = Object::<Request<StartInput>>::deserialize(value)
            .context("invalid normalized plan start request")?;
        validate_start(&wire)?;
        let [Object(scope)] = wire.scope;
        let Object(input) = wire.input;
        let starts = input
            .starts
            .into_iter()
            .map(|Object(start)| {
                Ok(StartObservation {
                    record: selector_value(start.record)?,
                    started_by: start.started_by,
                    evidence: start.evidence,
                    progress: start.progress,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            bundle: scope.bundle,
            starts,
            base: input.base,
        })
    }
}

/// A validated `complete` request, as the write reads it.
pub(crate) struct CompleteRequest {
    pub bundle: String,
    /// The normalized selector of the completed record.
    pub record: Value,
    pub outcome: String,
    pub evidence: Vec<String>,
    pub member_dispositions: Vec<CompletionDisposition>,
    pub base: Option<String>,
}

pub(crate) struct CompletionDisposition {
    /// The normalized selector of the disposed member.
    pub record: Value,
    pub evidence: String,
}

impl CompleteRequest {
    /// Read a request that `parse_complete` or `parse_assessment_request` normalized.
    pub(crate) fn from_normalized(value: &Value) -> Result<Self> {
        let Object(wire) = Object::<Request<CompleteInput>>::deserialize(value)
            .context("invalid normalized plan complete request")?;
        validate_complete(&wire)?;
        let [Object(scope)] = wire.scope;
        let Object(input) = wire.input;
        let member_dispositions = input
            .member_dispositions
            .into_iter()
            .map(|Object(disposition)| {
                Ok(CompletionDisposition {
                    record: selector_value(disposition.record)?,
                    evidence: disposition.evidence,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            bundle: scope.bundle,
            record: selector_value(input.record)?,
            outcome: input.outcome,
            evidence: input.evidence,
            member_dispositions,
            base: input.base,
        })
    }
}

/// A validated `add` request, as the write reads it.
pub(crate) struct AddRequest {
    pub bundle: String,
    pub kind: AddKind,
    pub title: String,
    pub slug: String,
    pub body: String,
    /// The normalized selector of the owning Increment.
    pub parent: Option<Value>,
    pub planning_id: Option<String>,
    pub specifications: Vec<QualifiedConcept>,
    /// The normalized prerequisite selectors, in request order.
    pub depends_on: Vec<Value>,
    /// The optional creation fields the request supplies, as they are recorded.
    pub optional_fields: BTreeMap<&'static str, Value>,
    pub base: Option<String>,
}

impl AddRequest {
    /// Read a request that `parse_add` or `parse_assessment_request` normalized.
    pub(crate) fn from_normalized(value: &Value) -> Result<Self> {
        let Object(wire) = Object::<Request<AddInput>>::deserialize(value)
            .context("invalid normalized plan add request")?;
        validate_add(&wire)?;
        let [Object(scope)] = wire.scope;
        let Object(input) = wire.input;
        let encode = |value: Result<Value, serde_json::Error>| {
            value.context("cannot encode a plan add creation field")
        };
        let mut optional_fields = BTreeMap::new();
        if let Some(wave) = input.wave {
            optional_fields.insert("wave", encode(serde_json::to_value(wave))?);
        }
        if let Some(complexity) = input.complexity {
            optional_fields.insert("complexity", encode(serde_json::to_value(complexity))?);
        }
        if let Some(resources) = input.write_resources {
            optional_fields.insert("write_resources", encode(serde_json::to_value(resources))?);
        }
        if let Some(reading) = input.reading {
            optional_fields.insert("reading", encode(serde_json::to_value(reading))?);
        }
        if let Some(checkpoint) = input.checkpoint {
            optional_fields.insert("checkpoint", encode(serde_json::to_value(checkpoint))?);
        }
        Ok(Self {
            bundle: scope.bundle,
            kind: input.kind,
            title: input.title,
            slug: input.slug,
            body: input.body,
            parent: input.parent.map(selector_value).transpose()?,
            planning_id: input.planning_id,
            specifications: input
                .specifications
                .into_iter()
                .map(|Object(specification)| specification)
                .collect(),
            depends_on: input
                .depends_on
                .into_iter()
                .flatten()
                .map(selector_value)
                .collect::<Result<_>>()?,
            optional_fields,
            base: input.base,
        })
    }

    /// Check that an apply names the Planning ID and the checked write base.
    pub(crate) fn ensure_base(&self, dry_run: bool) -> Result<()> {
        ensure!(
            dry_run || (self.base.is_some() && self.planning_id.is_some()),
            ADD_APPLY_INPUTS
        );
        Ok(())
    }
}

fn selector_value(Object(selector): Object<RecordSelector>) -> Result<Value> {
    serde_json::to_value(selector).context("cannot encode a Planning selector")
}

fn parse_scope_request(bytes: &[u8]) -> Result<Value> {
    let Object(request) =
        serde_json::from_slice(bytes).context("invalid plan scope JSON request")?;
    normalize_scope(request)
}

fn normalize_scope(request: Request<ScopeInput>) -> Result<Value> {
    let bundle = request_bundle(&request, SCOPE, "plan scope")?;
    let input = &request.input.0;
    let root = &input.root.0;
    match input.direction {
        ScopeDirection::WorkItemToProduct => validate_selector(root, bundle, "input.root")?,
        ScopeDirection::DesignToPlanning => {
            let id = root
                .id
                .as_deref()
                .context("input.root requires an exact qualified design reference")?;
            ensure!(
                root.planning_id.is_none()
                    && !root.bundle.is_empty()
                    && root
                        .bundle
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric()
                            || matches!(byte, b'.' | b'_' | b'-'))
                    && valid_concept_id(id)
                    && !id
                        .chars()
                        .any(|c| c.is_whitespace() || matches!(c, '?' | '#')),
                "input.root requires an exact qualified design reference"
            );
        }
    }
    serde_json::to_value(request).context("cannot normalize plan scope request")
}

fn parse_structure_request(bytes: &[u8]) -> Result<Value> {
    let Object(request) =
        serde_json::from_slice(bytes).context("invalid plan check JSON request")?;
    normalize_structure(request)
}

fn normalize_structure(request: Request<StructureInput, Vec<ComparisonScope>>) -> Result<Value> {
    validate_operation(&request.operation, STRUCTURE, "plan check")?;
    let bundle = comparison_bundle(&request.scope, "plan check")?;
    if let Some(Object(selector)) = &request.input.0.increment {
        validate_selector(selector, bundle, "input.increment")?;
    }
    for Object(pair) in &request.input.0.pairs {
        validate_selector(&pair.left.0, bundle, "pair left")?;
        validate_selector(&pair.right.0, bundle, "pair right")?;
    }
    validate_resource_kinds(&request.input.0.resource_kinds)?;
    serde_json::to_value(request).context("cannot normalize plan check request")
}

fn comparison_bundle<'a>(scope: &'a [ComparisonScope], command: &str) -> Result<&'a str> {
    let mut bundle = None;
    let mut repository = None;
    for entry in scope {
        match entry {
            ComparisonScope::Bundle(Object(scope)) => {
                ensure!(
                    bundle.replace(&scope.bundle).is_none(),
                    "{command} requires one Planning bundle"
                );
            }
            ComparisonScope::Repository(Object(scope)) => {
                ensure!(
                    !scope.repository.trim().is_empty() && !scope.repository.contains('\0'),
                    "invalid repository namespace"
                );
                ensure!(
                    repository.replace(&scope.repository).is_none(),
                    "{command} accepts one repository namespace"
                );
            }
        }
    }
    let bundle = bundle.with_context(|| format!("{command} requires one Planning bundle"))?;
    validate_bundle(bundle)?;
    Ok(bundle)
}

fn validate_resource_kinds(rows: &[Object<ResourceClassification>]) -> Result<()> {
    for Object(classification) in rows {
        ensure!(
            !classification.resource.trim().is_empty()
                && !classification.evidence.trim().is_empty(),
            "resource classification requires a nonblank resource and evidence locator"
        );
    }
    Ok(())
}

fn parse_parallel_request(bytes: &[u8]) -> Result<Value> {
    let Object(request) =
        serde_json::from_slice(bytes).context("invalid plan parallel JSON request")?;
    normalize_parallel(request)
}

type ParallelWire = Request<ParallelInput, Vec<ComparisonScope>>;

/// A validated `parallel-work` request, as the assessment reads it.
pub(crate) struct ParallelRequest {
    pub bundle: String,
    scope: Vec<ComparisonScope>,
    pub builders: NonZeroUsize,
    pub alternatives: usize,
    pub increment: Option<RecordSelector>,
    pub prerequisite_dispositions: Vec<PrerequisiteDisposition>,
    pub resource_kinds: Vec<ResourceClassification>,
    pub execution: Option<ExecutionInput>,
}

impl ParallelRequest {
    /// Read a request that `parse_parallel` or `parse_assessment_request` normalized.
    pub(crate) fn from_normalized(value: &Value) -> Result<Self> {
        let Object(wire) = Object::<ParallelWire>::deserialize(value)
            .context("invalid normalized plan parallel request")?;
        Self::try_from(wire)
    }

    /// The scope entries as the report echoes them under `requested`.
    pub(crate) fn requested_scope(&self) -> Result<Vec<Value>> {
        self.scope
            .iter()
            .map(|entry| {
                serde_json::to_value(entry).context("cannot encode plan parallel scope entry")
            })
            .collect()
    }
}

impl TryFrom<ParallelWire> for ParallelRequest {
    type Error = anyhow::Error;

    fn try_from(wire: ParallelWire) -> Result<Self> {
        let bundle = validate_parallel(&wire)?.to_owned();
        let Object(input) = wire.input;
        Ok(Self {
            bundle,
            scope: wire.scope,
            builders: input.builders,
            alternatives: input.alternatives,
            increment: input.increment.map(|Object(selector)| selector),
            prerequisite_dispositions: input
                .prerequisite_dispositions
                .into_iter()
                .map(|Object(disposition)| disposition)
                .collect(),
            resource_kinds: input
                .resource_kinds
                .into_iter()
                .map(|Object(classification)| classification)
                .collect(),
            execution: input.execution.map(|Object(execution)| execution),
        })
    }
}

fn normalize_parallel(request: ParallelWire) -> Result<Value> {
    validate_parallel(&request)?;
    serde_json::to_value(request).context("cannot normalize plan parallel request")
}

fn validate_parallel(request: &ParallelWire) -> Result<&str> {
    validate_operation(&request.operation, PARALLEL, "plan parallel")?;
    let bundle = comparison_bundle(&request.scope, "plan parallel")?;
    let input = &request.input.0;
    if let Some(Object(selector)) = &input.increment {
        validate_selector(selector, bundle, "input.increment")?;
    }
    validate_dispositions(&input.prerequisite_dispositions, bundle)?;
    validate_resource_kinds(&input.resource_kinds)?;
    if let Some(Object(execution)) = &input.execution {
        validate_execution(execution, bundle)?;
    }
    Ok(bundle)
}

fn parse_prepare_request(bytes: &[u8]) -> Result<Value> {
    let Object(request) =
        serde_json::from_slice(bytes).context("invalid plan prepare-dispatch JSON request")?;
    normalize_prepare(request)
}

fn normalize_prepare(request: Request<PrepareInput, Vec<ComparisonScope>>) -> Result<Value> {
    let command = "plan prepare-dispatch";
    validate_operation(&request.operation, PREPARE, command)?;
    let bundle = comparison_bundle(&request.scope, command)?;
    let input = &request.input.0;
    ensure!(
        !input.records.is_empty(),
        "{command} requires at least one WorkItem"
    );
    let mut unique = BTreeSet::new();
    for Object(selector) in &input.records {
        validate_selector(selector, bundle, "input.records")?;
        ensure!(
            unique.insert((&selector.planning_id, &selector.id)),
            "{command} repeats a WorkItem selector"
        );
    }
    validate_dispositions(&input.prerequisite_dispositions, bundle)?;
    validate_resource_kinds(&input.resource_kinds)?;
    if let Some(Object(execution)) = &input.execution {
        validate_execution(execution, bundle)?;
    }
    serde_json::to_value(request).context("cannot normalize plan prepare-dispatch request")
}

fn read_execution_file(cwd: &Path, path: &Path) -> Result<Object<ExecutionInput>> {
    let path = cwd.join(path);
    let bytes = fs::read(&path)
        .with_context(|| format!("cannot read --execution-file {}", path.display()))?;
    serde_json::from_slice(&bytes)
        .with_context(|| format!("invalid --execution-file JSON {}", path.display()))
}

fn validate_execution(execution: &ExecutionInput, bundle: &str) -> Result<()> {
    fn validate_locator(locator: Option<&str>) -> Result<()> {
        ensure!(
            locator.is_none_or(|value| !value.trim().is_empty()),
            "execution evidence locator must be nonblank"
        );
        Ok(())
    }
    validate_locator(execution.evidence.as_deref())?;
    let mut identities = BTreeSet::new();
    for writer in execution.active_writers().into_iter().flatten() {
        ensure!(
            !writer.identity.trim().is_empty() && identities.insert(&writer.identity),
            "active writer identities must be nonblank and unique"
        );
        validate_locator(writer.evidence.as_deref())?;
        ensure!(
            writer.write_resources.as_ref().is_none_or(|resources| {
                resources.iter().all(|resource| !resource.trim().is_empty())
            }),
            "active writer resources must be nonblank"
        );
    }
    for row in execution.candidates() {
        validate_selector(&row.work_item.0, bundle, "execution candidate")?;
        validate_locator(row.evidence.as_deref())?;
    }
    Ok(())
}

pub fn parse_available_request(bytes: &[u8]) -> Result<Value> {
    let Object(request) =
        serde_json::from_slice(bytes).context("invalid plan available JSON request")?;
    normalize_available(request)
}

fn normalize_available(request: Request<AvailableInput>) -> Result<Value> {
    let bundle = request_bundle(&request, AVAILABLE, "plan available")?;
    if let Some(Object(selector)) = &request.input.0.increment {
        validate_selector(selector, bundle, "input.increment")?;
    }
    if let Some(Object(selector)) = &request.input.0.record {
        ensure!(
            request.input.0.increment.is_none() && !request.input.0.compact,
            "plan available record selection cannot be combined with an Increment or compact output"
        );
        validate_selector(selector, bundle, "input.record")?;
    }
    validate_dispositions(&request.input.0.prerequisite_dispositions, bundle)?;
    serde_json::to_value(request).context("cannot normalize plan available request")
}

fn validate_dispositions(rows: &[Object<PrerequisiteDisposition>], bundle: &str) -> Result<()> {
    for Object(observation) in rows {
        validate_selector(&observation.dependent.0, bundle, "disposition dependent")?;
        validate_selector(
            &observation.prerequisite.0,
            bundle,
            "disposition prerequisite",
        )?;
        ensure!(
            !observation.evidence.trim().is_empty(),
            "prerequisite disposition requires an evidence locator"
        );
    }
    Ok(())
}

fn normalize_context(request: Request<ContextInput>) -> Result<Value> {
    let bundle = request_bundle(&request, CONTEXT, "plan context")?;
    validate_selector(&request.input.0.record.0, bundle, "input.record")?;
    serde_json::to_value(request).context("cannot normalize plan context request")
}

fn request_bundle<'a, T>(
    request: &'a Request<T>,
    operation: &str,
    command: &str,
) -> Result<&'a str> {
    validate_operation(&request.operation, operation, command)?;
    let [Object(scope)] = &request.scope;
    validate_bundle(&scope.bundle)?;
    Ok(&scope.bundle)
}

fn validate_operation(actual: &str, operation: &str, command: &str) -> Result<()> {
    ensure!(
        actual == operation,
        "{command} requires operation {operation:?}, got {actual:?}"
    );
    Ok(())
}

fn validate_bundle(bundle: &str) -> Result<()> {
    ensure!(
        valid_bundle_id(bundle),
        "invalid Planning bundle ID {bundle:?}"
    );
    Ok(())
}

/// Whether `id` is a bundle ID native OKF accepts in a catalog: two or more nonempty
/// dot-separated segments of ASCII letters, digits, `-` and `_`.
pub(crate) fn valid_bundle_id(id: &str) -> bool {
    id.contains('.')
        && id.split('.').all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        })
}

fn validate_selector(record: &RecordSelector, bundle: &str, field: &str) -> Result<()> {
    ensure!(
        record.bundle == bundle,
        "{field} bundle {:?} does not match scope bundle {bundle:?}",
        record.bundle
    );
    match (record.planning_id.as_deref(), record.id.as_deref()) {
        (Some(id), None) => ensure!(valid_planning_id(id), "invalid Planning ID {id:?}"),
        (None, Some(id)) => ensure!(
            valid_concept_id(id),
            "invalid bundle-local concept ID {id:?}"
        ),
        _ => bail!("{field} requires exactly one of planning_id and id"),
    }
    Ok(())
}

fn valid_planning_id(id: &str) -> bool {
    // A selector may identify an Increment. The reader checks the selected record's type.
    let mnemonic = match id.rsplit_once('-') {
        Some((prefix, counter)) if counter.bytes().all(|byte| byte.is_ascii_digit()) => {
            if counter.is_empty() || counter.starts_with('0') {
                return false;
            }
            prefix
        }
        _ => id,
    };
    valid_increment_id(mnemonic)
}

pub(crate) fn valid_increment_id(mnemonic: &str) -> bool {
    mnemonic.split('-').all(|segment| {
        let mut bytes = segment.bytes();
        bytes.next().is_some_and(|byte| byte.is_ascii_uppercase())
            && bytes.all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
    })
}

pub(crate) fn valid_concept_id(id: &str) -> bool {
    id.strip_prefix('/').is_some_and(|path| {
        !path.ends_with(".md")
            && !path.contains('\\')
            && !path.chars().any(char::is_control)
            && path
                .split('/')
                .all(|segment| !matches!(segment, "" | "." | ".."))
    })
}

pub fn write_report(
    report: &Value,
    json: bool,
    text: impl FnOnce(&Value) -> Result<String>,
    output: &mut dyn Write,
) -> Result<()> {
    ensure!(report.is_object(), "plan report must be an object");
    if json {
        // Stream the encoding instead of building a second copy of a large report.
        let mut buffered = std::io::BufWriter::new(&mut *output);
        return match serde_json::to_writer(&mut buffered, report) {
            Err(error) if !error.is_io() => Err(error).context("cannot encode plan report"),
            encoded => encoded
                .map_err(std::io::Error::from)
                .and_then(|()| buffered.write_all(b"\n"))
                .and_then(|()| buffered.flush())
                .context("cannot write standard output"),
        };
    }
    let rendered = text(report).context("cannot format plan report")?;
    output
        .write_all(rendered.as_bytes())
        .and_then(|()| output.flush())
        .context("cannot write standard output")
}

#[cfg(test)]
mod tests;
