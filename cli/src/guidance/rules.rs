use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use super::source::{safe_path, valid_slug};

/// The installed procedure that declares the shared consultations. Its decision table is the one
/// maintained declaration of the built-in vocabulary.
const PROCEDURE: &str =
    include_str!("../../../package/harness-src/resources/procedures/project-guidance.md");
/// Package-relative path of [`PROCEDURE`] reported as the source of shared consultations.
pub(super) const SHARED_RESOURCE: &str = "resources/procedures/project-guidance.md";
const TABLE_HEADER: &str = "| Decision | Skills | When they consult guidance |";
const TABLE_SEPARATOR: &str = "| --- | --- | --- |";

/// One row of the shared decision table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Consultation {
    pub(super) decision: String,
    pub(super) skills: Vec<String>,
    pub(super) when: String,
}

/// Parse the shared consultation table with the grammar the package build enforces.
pub(super) fn parse_table(text: &str) -> Result<Vec<Consultation>> {
    let lines: Vec<_> = text.lines().collect();
    ensure!(
        lines.iter().filter(|line| **line == TABLE_HEADER).count() == 1,
        "project-guidance procedure requires exactly one consultation table"
    );
    let Some(header) = lines.iter().position(|line| *line == TABLE_HEADER) else {
        bail!("project-guidance procedure requires exactly one consultation table");
    };
    let start = header + 1;
    ensure!(
        lines.get(start) == Some(&TABLE_SEPARATOR),
        "consultation table requires its separator row"
    );
    let mut rows: Vec<Consultation> = Vec::new();
    for line in lines[start + 1..]
        .iter()
        .take_while(|line| line.starts_with('|'))
    {
        let row = parse_row(line).with_context(|| format!("malformed consultation row: {line}"))?;
        ensure!(
            valid_slug(&row.decision),
            "invalid consultation decision key: {}",
            row.decision
        );
        ensure!(
            rows.iter().all(|seen| seen.decision != row.decision),
            "repeated consultation decision key: {}",
            row.decision
        );
        let unique: BTreeSet<_> = row.skills.iter().collect();
        ensure!(
            unique.len() == row.skills.len(),
            "repeated skill in consultation {}: {}",
            row.decision,
            row.skills.join(", ")
        );
        rows.push(row);
    }
    ensure!(!rows.is_empty(), "consultation table has no rows");
    Ok(rows)
}

// Mirrors CONSULTATION_ROW in scripts/package-harness.py:
// | `key` | `skill`(, `skill`)* | when |
fn parse_row(line: &str) -> Option<Consultation> {
    let body = line.strip_prefix("| ")?.strip_suffix(" |")?;
    let mut cells = body.split('|');
    let (key, skills, when) = (cells.next()?, cells.next()?, cells.next()?);
    if cells.next().is_some() {
        return None;
    }
    let decision = quoted(key.strip_suffix(' ')?)?;
    let mut list = skills.strip_prefix(' ')?.strip_suffix(' ')?;
    let mut parsed = Vec::new();
    loop {
        let rest = list.strip_prefix('`')?;
        let (skill, rest) = rest.split_once('`')?;
        if skill.is_empty() {
            return None;
        }
        parsed.push(skill.to_owned());
        if rest.is_empty() {
            break;
        }
        list = rest.strip_prefix(", ")?;
    }
    let when = when.strip_prefix(' ')?;
    if when.chars().next().is_none_or(char::is_whitespace) {
        return None;
    }
    Some(Consultation {
        decision,
        skills: parsed,
        when: when.to_owned(),
    })
}

fn quoted(cell: &str) -> Option<String> {
    let inner = cell.strip_prefix('`')?.strip_suffix('`')?;
    (!inner.is_empty() && !inner.contains('`')).then(|| inner.to_owned())
}

/// Shared consultations embedded from the procedure at build time.
pub(super) fn shared() -> Result<&'static [Consultation]> {
    static SHARED: OnceLock<std::result::Result<Vec<Consultation>, String>> = OnceLock::new();
    SHARED
        .get_or_init(|| {
            let rows = parse_table(PROCEDURE).map_err(|error| format!("{error:#}"))?;
            match rows
                .iter()
                .flat_map(|row| &row.skills)
                .find(|skill| !valid_slug(skill))
            {
                Some(skill) => Err(format!("consultation table names invalid skill {skill:?}")),
                None => Ok(rows),
            }
        })
        .as_deref()
        .map_err(|error| anyhow::anyhow!("embedded shared consultation table: {error}"))
}

/// A project skill's consultation declaration and its owning concept.
pub(super) struct Declaration {
    pub(super) keys: BTreeSet<String>,
    pub(super) bundle: String,
    pub(super) id: String,
}

pub(super) struct Vocabulary {
    shared: &'static [Consultation],
    pub(super) project: BTreeMap<String, Declaration>,
}

impl Vocabulary {
    pub(super) fn shared() -> Result<Self> {
        Ok(Self {
            shared: shared()?,
            project: BTreeMap::new(),
        })
    }

    pub(super) fn declare(&mut self, fields: &Value, bundle: &str, id: &str) -> Result<()> {
        nonblank(&fields["title"], "title")?;
        let skill = nonblank(&fields["skill"], "skill")?;
        ensure!(
            !self.built_in_skill(skill),
            "project declarations may not redefine a built-in skill {skill:?}"
        );
        let keys = decision_keys(fields)?;
        ensure!(
            !self.project.contains_key(skill),
            "more than one consultation declaration for skill {skill:?}"
        );
        self.project.insert(
            skill.to_owned(),
            Declaration {
                keys,
                bundle: bundle.to_owned(),
                id: id.to_owned(),
            },
        );
        Ok(())
    }

    fn built_in_skill(&self, skill: &str) -> bool {
        self.shared
            .iter()
            .any(|row| row.skills.iter().any(|known| known == skill))
    }

    pub(super) fn supports(&self, consumer: &str, key: &str) -> bool {
        let extension = self.project.get(consumer);
        let built_in = self.shared.iter().find(|row| row.decision == key);
        // Two rules the table does not encode: Advise may request any built-in key, and a
        // declared project skill may consult external-source.
        built_in.is_some_and(|row| {
            consumer == "advise"
                || row.skills.iter().any(|skill| skill == consumer)
                || key == "external-source" && extension.is_some()
        }) || extension.is_some_and(|declaration| declaration.keys.contains(key))
    }

    pub(super) fn knows(&self, key: &str) -> bool {
        self.shared.iter().any(|row| row.decision == key)
            || self
                .project
                .values()
                .any(|declaration| declaration.keys.contains(key))
    }

    pub(super) fn knows_skill(&self, skill: &str) -> bool {
        self.built_in_skill(skill) || self.project.contains_key(skill)
    }

    pub(super) fn table(&self) -> &'static [Consultation] {
        self.shared
    }
}

pub(super) fn skill_restriction(fields: &Value) -> Option<(&'static str, &Value)> {
    fields
        .get("skills")
        .map(|value| ("skills", value))
        .or_else(|| fields.get("consumers").map(|value| ("consumers", value)))
}

pub(super) fn rule(fields: &Value, vocab: &Vocabulary, registered: &BTreeSet<&str>) -> Result<()> {
    nonblank(&fields["title"], "title")?;
    nonblank(&fields["owner"], "owner")?;
    nonblank(&fields["applies_when"], "applies_when")?;
    let keys = decision_keys(fields)?;
    for key in &keys {
        ensure!(vocab.knows(key), "unsupported guidance decision {key:?}");
    }
    ensure!(
        fields.get("skills").is_none() || fields.get("consumers").is_none(),
        "a rule cannot specify both skills and consumers"
    );
    if let Some((field, value)) = skill_restriction(fields) {
        for consumer in strings(value, field)? {
            ensure!(
                keys.iter().any(|key| vocab.supports(consumer, key)),
                "consumer {consumer:?} does not support any of the rule's decisions"
            );
        }
    }
    if let Some(value) = fields.get("paths") {
        for path in strings(value, "paths")? {
            safe_path(path)?;
        }
    }
    match nonblank(&fields["effect"], "effect")? {
        "alternative" => {
            let reference = &fields["alternative_for"];
            only_fields(
                reference,
                "alternative_for",
                &["kind", "locator", "heading"],
            )?;
            let locator = nonblank(&reference["locator"], "alternative_for.locator")?;
            match nonblank(&reference["kind"], "alternative_for.kind")? {
                "concept" => concept_locator(locator, registered)?,
                "repository-entry" => safe_path(locator)?,
                "host-skill" => {}
                kind => anyhow::bail!("unsupported alternative_for.kind {kind:?}"),
            }
            heading(reference)?;
        }
        "obligation" | "preference" => ensure!(
            fields.get("alternative_for").is_none(),
            "alternative_for is permitted only for an alternative"
        ),
        effect => anyhow::bail!("unsupported guidance effect {effect:?}"),
    }
    if let Some(references) = fields.get("rule_refs") {
        let references = references.as_array().context("rule_refs requires a list")?;
        for (index, reference) in references.iter().enumerate() {
            only_fields(reference, "rule_refs item", &["locator", "heading"])?;
            let locator = nonblank(&reference["locator"], "rule_refs[].locator")?;
            concept_locator(locator, registered)?;
            heading(reference)?;
            ensure!(
                !references[..index].contains(reference),
                "repeated rule reference {locator:?}"
            );
        }
    }
    if let Some(skill) = fields.get("supporting_skill") {
        only_fields(skill, "supporting_skill", &["name", "use", "fallback"])?;
        nonblank(&skill["name"], "supporting_skill.name")?;
        ensure!(
            matches!(skill["use"].as_str(), Some("required" | "optional")),
            "supporting_skill.use must be required or optional"
        );
        if let Some(fallback) = skill.get("fallback") {
            nonblank(fallback, "supporting_skill.fallback")?;
        }
    }
    Ok(())
}

fn only_fields(value: &Value, name: &str, allowed: &[&str]) -> Result<()> {
    for key in value
        .as_object()
        .with_context(|| format!("{name} requires a mapping"))?
        .keys()
    {
        ensure!(
            allowed.contains(&key.as_str()),
            "{name} contains an unknown field {key:?}"
        );
    }
    Ok(())
}

fn decision_keys(fields: &Value) -> Result<BTreeSet<String>> {
    strings(&fields["decisions"], "decisions")?
        .into_iter()
        .map(|decision| {
            ensure!(valid_slug(decision), "invalid decision key {decision:?}");
            Ok(decision.to_owned())
        })
        .collect()
}

fn concept_locator(locator: &str, registered: &BTreeSet<&str>) -> Result<()> {
    let (bundle, path) = locator
        .strip_prefix("okf://")
        .and_then(|value| value.split_once('/'))
        .context("expected a qualified OKF concept locator")?;
    ensure!(registered.contains(bundle), "unknown bundle {bundle:?}");
    ensure!(
        !path.ends_with(".md")
            && !path.contains(['#', '?'])
            && !path.chars().any(char::is_whitespace),
        "expected an extensionless concept locator, got {locator:?}"
    );
    safe_path(path)?;
    Ok(())
}

fn heading(reference: &Value) -> Result<()> {
    if let Some(value) = reference.get("heading") {
        let heading = value
            .as_array()
            .filter(|heading| !heading.is_empty())
            .context("heading requires a nonempty Markdown heading path")?;
        for element in heading {
            nonblank(element, "heading component")?;
        }
    }
    Ok(())
}

pub(super) fn nonblank<'a>(value: &'a Value, field: &str) -> Result<&'a str> {
    value
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .with_context(|| format!("{field} requires a nonblank string"))
}

fn strings<'a>(value: &'a Value, field: &str) -> Result<BTreeSet<&'a str>> {
    let values = value
        .as_array()
        .filter(|v| !v.is_empty())
        .with_context(|| format!("{field} requires a nonempty list"))?;
    let strings: BTreeSet<_> = values
        .iter()
        .map(|v| nonblank(v, field))
        .collect::<Result<_>>()?;
    ensure!(
        strings.len() == values.len(),
        "{field} contains duplicate entries"
    );
    Ok(strings)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROWS: &str = "| Decision | Skills | When they consult guidance |\n| --- | --- | --- |\n";

    // The package build rejects a row naming a skill without a package skill file.
    fn known_skills(rows: &[Consultation], known: &BTreeSet<String>) -> Result<()> {
        for row in rows {
            for skill in &row.skills {
                ensure!(
                    known.contains(skill),
                    "consultation {} names unknown skill: {skill}",
                    row.decision
                );
            }
        }
        Ok(())
    }

    #[test]
    fn installed_vocabulary_matches_the_procedure_table() {
        // Compare the runtime vocabulary with the rows under the consultation header.
        let loose: Vec<_> = PROCEDURE
            .lines()
            .skip_while(|line| *line != TABLE_HEADER)
            .skip(2)
            .take_while(|line| line.starts_with('|'))
            .filter_map(|line| {
                line.strip_prefix("| `")?
                    .split_once("` |")
                    .map(|(key, _)| key)
            })
            .collect();
        let rows = shared().unwrap();
        let keys: Vec<_> = rows.iter().map(|row| row.decision.as_str()).collect();
        assert_eq!(loose, keys);
        let acceptance = rows
            .iter()
            .find(|row| row.decision == "acceptance-check")
            .unwrap();
        assert_eq!(acceptance.skills, ["build", "verify"]);
        assert!(acceptance.when.starts_with("Build and Verify before"));

        // Each skill names a package skill. okf-feedback is a package skill without a row.
        let skills =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../package/harness-src/skills");
        let known: BTreeSet<_> = std::fs::read_dir(skills)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
            .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
            .filter(|stem| stem != "index")
            .collect();
        known_skills(rows, &known).unwrap();
        let used: BTreeSet<_> = rows.iter().flat_map(|row| row.skills.clone()).collect();
        assert!(known.contains("okf-feedback") && !used.contains("okf-feedback"));

        let vocabulary = Vocabulary::shared().unwrap();
        for row in rows {
            assert!(vocabulary.knows(&row.decision));
            for skill in &row.skills {
                assert!(vocabulary.supports(skill, &row.decision));
            }
        }
        assert!(vocabulary.supports("advise", "work-planning"));
        assert!(!vocabulary.supports("build", "work-planning"));
        assert!(!vocabulary.knows_skill("okf-feedback"));
    }

    #[test]
    fn consultation_parser_ignores_other_tables_with_code_in_the_first_cell() {
        let text = format!(
            "| Before | Meaning |\n| --- | --- |\n| `ready` | All bundles examined. |\n\n\
             {ROWS}| `alpha` | `build` | Build first. |\n\n\
             | After | Meaning |\n| --- | --- |\n| `partial` | A bundle is unavailable. |\n"
        );
        let rows = parse_table(&text).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].decision, "alpha");
    }

    #[test]
    fn table_grammar_rejects_malformed_rows_repeated_keys_and_unknown_skills() {
        let good = format!("{ROWS}| `alpha` | `build`, `verify` | Build first. |\n\nAfter.\n");
        let rows = parse_table(&good).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].when, "Build first.");
        for (text, expected) in [
            (
                format!("{ROWS}| `alpha` | build | Build first. |\n"),
                "malformed",
            ),
            (
                format!("{ROWS}| `alpha` | `build` |  Build first. |\n"),
                "malformed",
            ),
            (format!("{ROWS}| `alpha` | `build` | |\n"), "malformed"),
            (
                format!("{ROWS}| `alpha` | `build` | Build | first. |\n"),
                "malformed",
            ),
            (
                format!("{ROWS}| `alpha` | `build`,`verify` | Build first. |\n"),
                "malformed",
            ),
            (
                format!("{ROWS}|`alpha` | `build` | Build first. |\n"),
                "malformed",
            ),
            (
                format!("{ROWS}| `Alpha` | `build` | Build first. |\n"),
                "invalid consultation decision key",
            ),
            (
                format!("{ROWS}| `alpha` | `build` | One. |\n| `alpha` | `verify` | Two. |\n"),
                "repeated consultation decision key",
            ),
            (
                format!("{ROWS}| `alpha` | `build`, `build` | One. |\n"),
                "repeated skill",
            ),
            (format!("{ROWS}\n"), "no rows"),
            (
                "| Decision | Skills | When they consult guidance |\n| - | - | - |\n".to_owned(),
                "separator",
            ),
            (
                format!("{ROWS}| `alpha` | `build` | One. |\n\n{ROWS}"),
                "exactly one",
            ),
        ] {
            let error = format!("{:#}", parse_table(&text).unwrap_err());
            assert!(error.contains(expected), "{text:?}: {error}");
        }

        // An unknown skill is rejected against the package skill set.
        let known = ["build", "verify"].map(str::to_owned).into();
        let unknown = parse_table(&format!("{ROWS}| `alpha` | `buld` | Build first. |\n")).unwrap();
        let error = known_skills(&unknown, &known).unwrap_err().to_string();
        assert!(error.contains("unknown skill: buld"), "{error}");
    }
}
