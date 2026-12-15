#![cfg(unix)]

#[expect(
    dead_code,
    reason = "each test crate uses a subset of the shared helpers"
)]
mod common;

use common::*;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ONTOLOGY: &str =
    include_str!("../../package/harness-src/resources/distribution/guidance-ontology.yaml");
const LEGACY_ONTOLOGY: &str = "okf_ontology: '0.1'
concepts:
  GuidanceRule:
    fields:
      consumers:
        type: list
        item: string
        min: 1
        unique_items: true
  GuidanceConsumer: {}
";
const CATALOG: &str = "catalog_version: 2
default_bundle: records.other
bundles:
  records.other: {location: {type: directory, path: deliberately-broken}}
  guidance.local: {location: {type: directory, path: local}}
  guidance.team: {location: {type: directory, path: ../team}}
";
const VERIFY: &[&str] = &["--consumer", "verify", "--decision", "acceptance-check"];

struct Fixture {
    directory: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().expect("the fixture directory must be created");
        let fixture = Self { directory };
        for root in ["receiver", "exporter"] {
            fixture.write(&format!("{root}/okf-catalog.yaml"), CATALOG);
            fixture.write(
                &format!("{root}/deliberately-broken/okf-bundle.yaml"),
                "manifest_version: 99\n",
            );
            fixture.bundle(&format!("{root}/local"));
        }
        fixture.bundle("team");
        fixture.write(
            "receiver/local/check.md",
            rule(
                "acceptance-check",
                "Receiver fixture applies.",
                "Receiver instructions.",
                "",
            ),
        );
        fixture.write(
            "exporter/local/check.md",
            rule(
                "acceptance-check",
                "Exporter fixture applies.",
                "Exporter instructions.",
                "",
            ),
        );
        fixture.write(
            "team/shared.md",
            rule(
                "acceptance-check",
                "Team fixture applies.",
                "Team instructions.",
                "",
            ),
        );
        fixture.write(
            "team/irrelevant.md",
            rule(
                "investigation",
                "Investigate logs.",
                "IRRELEVANT-BODY-MARKER",
                "",
            ),
        );
        fixture
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.directory.path().join(relative)
    }

    fn write(&self, relative: &str, value: impl AsRef<[u8]>) {
        let destination = self.path(relative);
        fs::create_dir_all(
            destination
                .parent()
                .expect("a fixture file has a directory"),
        )
        .expect("the fixture directory must be created");
        fs::write(destination, value).expect("the fixture file must be written");
    }

    fn bundle(&self, relative: &str) {
        self.write(
            &format!("{relative}/okf-bundle.yaml"),
            "manifest_version: 1\n",
        );
        self.write(&format!("{relative}/ontology.yaml"), ONTOLOGY);
    }

    fn command(&self, target: &str, start: &str, args: &[&str]) -> Command {
        let mut command = Command::new(CENTIMANE);
        command.current_dir(self.path(start));
        isolate_okf(&mut command, self.path("native-cache")).env_remove("OKF_CATALOG");
        command
            .args(["guidance", "check", "--target"])
            .arg(self.path(target))
            .args(args)
            .arg("--json");
        command
    }

    fn check(&self, target: &str, start: &str, args: &[&str], code: i32) -> Value {
        result(self.command(target, start, args).output().unwrap(), code)
    }

    fn list_command(&self, target: &str, start: &str, args: &[&str]) -> Command {
        let mut command = Command::new(CENTIMANE);
        command.current_dir(self.path(start));
        isolate_okf(&mut command, self.path("native-cache")).env_remove("OKF_CATALOG");
        command
            .args(["guidance", "list", "--target"])
            .arg(self.path(target))
            .args(args);
        command
    }

    fn list(&self, target: &str, start: &str, args: &[&str], code: i32) -> Value {
        let output = self
            .list_command(target, start, &[args, &["--json"]].concat())
            .output()
            .unwrap();
        listing(output, code)
    }

    fn wrap_native(&self, script: &str) -> PathBuf {
        let native = native_okf();
        write_executable(
            &self.path("bin/okf"),
            format!("#!/bin/sh\n{script}\nexec \"$GUIDANCE_TEST_NATIVE\" \"$@\"\n"),
        );
        native
    }

    fn run_wrapped(&self, target: &str, native: &Path, code: i32) -> Value {
        let path = path_with_first(self.path("bin"));
        result(
            self.command(target, "", VERIFY)
                .env("GUIDANCE_TEST_NATIVE", native)
                .env("GUIDANCE_TEST_ROOT", self.directory.path())
                .env("PATH", path)
                .output()
                .unwrap(),
            code,
        )
    }
}

fn rule(decision: &str, condition: &str, body: &str, additional: &str) -> String {
    format!(
        "---\ntype: GuidanceRule\ntitle: Choose the fixture\ndecisions:\n- {decision}\nowner: Integration team\napplies_when: {condition}\neffect: obligation\n{additional}---\n# Choose the fixture\n\n{body}\n"
    )
}

fn consultations(kind: &str) -> String {
    format!(
        "---\ntype: {kind}\ntitle: Audit windows\nskill: window-audit\ndecisions:\n- window-approval\n---\n# Audit windows\n\nCheck policy before approving a window.\n"
    )
}

fn listing(output: Output, code: i32) -> Value {
    assert_status(&output, code);
    if code == 2 {
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
        return Value::Null;
    }
    let data: Value = serde_json::from_slice(&output.stdout).unwrap();
    let status = data["status"].as_str().unwrap();
    assert_eq!(status == "partial", code == 1, "{data}");
    for field in [
        "bundles",
        "consultations",
        "candidates",
        "instructions",
        "findings",
    ] {
        assert!(data[field].is_array(), "{field}: {data}");
    }
    if code == 1 {
        // A gap in coverage always names its bundle.
        for bundle in data["bundles"].as_array().unwrap() {
            if bundle["coverage"] != "complete" {
                assert!(
                    data["findings"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|finding| finding["bundle"] == bundle["id"]),
                    "{data}"
                );
            }
        }
    }
    data
}

/// The shared decision table, read independently of the executable.
fn shared_table() -> Vec<(String, Vec<String>, String)> {
    let procedure =
        include_str!("../../package/harness-src/resources/procedures/project-guidance.md");
    let (_, table) = procedure
        .split_once("| Decision | Skills | When they consult guidance |\n| --- | --- | --- |\n")
        .unwrap();
    table
        .lines()
        .take_while(|line| line.starts_with('|'))
        .map(|line| {
            let cells: Vec<_> = line.trim_matches('|').split(" | ").map(str::trim).collect();
            let skills = cells[1]
                .split(", ")
                .map(|skill| skill.trim_matches('`').to_owned())
                .collect();
            (
                cells[0].trim_matches('`').to_owned(),
                skills,
                cells[2].to_owned(),
            )
        })
        .collect()
}

fn rows(data: &Value, field: &str) -> Vec<(String, String)> {
    data[field]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["bundle"].as_str().unwrap().to_owned(),
                row["id"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn decisions(data: &Value) -> Vec<&str> {
    data["consultations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["decision"].as_str().unwrap())
        .collect()
}

fn result(output: Output, code: i32) -> Value {
    assert_status(&output, code);
    if code == 2 {
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
        return Value::Null;
    }
    let data: Value = serde_json::from_slice(&output.stdout).unwrap();
    if code == 1 {
        assert_eq!(data["status"], "unresolved");
        assert_eq!(data["candidates"], json!([]));
        assert!(!data["findings"].as_array().unwrap().is_empty());
    }
    data
}

#[test]
fn target_enrollment_ignores_launch_override_and_unrelated_manifest() {
    let fixture = Fixture::new();
    fixture.bundle("alternate");
    fixture.write(
        "alternate/wrong.md",
        rule(
            "acceptance-check",
            "Wrong source applies.",
            "Wrong body.",
            "",
        ),
    );
    fixture.write(
        "exporter/okf.toml",
        "catalog_overrides = \"overrides.yaml\"\n",
    );
    fixture.write(
        "exporter/overrides.yaml",
        "bundles:\n  guidance.team: ../alternate\n",
    );

    let from_target = fixture.check("receiver", "receiver", VERIFY, 0);
    let from_launch = fixture.check("receiver", "exporter", VERIFY, 0);
    assert_eq!(from_target, from_launch);
    assert_eq!(from_launch["status"], "ready");
    assert_eq!(from_launch["bundles"].as_array().unwrap().len(), 2);
    assert_eq!(
        from_launch["candidates"],
        json!([
            {"bundle":"guidance.local", "id":"/check", "decisions":["acceptance-check"], "applies_when":"Receiver fixture applies."},
            {"bundle":"guidance.team", "id":"/shared", "decisions":["acceptance-check"], "applies_when":"Team fixture applies."}
        ])
    );
    assert!(!from_launch.to_string().contains("IRRELEVANT-BODY-MARKER"));
    assert!(!from_launch.to_string().contains("Team instructions."));

    let unexpected = fixture.check("exporter", "receiver", VERIFY, 1);
    assert_eq!(unexpected["findings"][0]["code"], "native-context");
    let expected_root = format!("guidance.team={}", fixture.path("alternate").display());
    let authorized = [VERIFY, &["--expect-root", &expected_root]].concat();
    let group = fixture.check("exporter", "receiver", &authorized, 0);
    assert_eq!(
        group["candidates"][0]["applies_when"],
        "Exporter fixture applies."
    );
    assert_eq!(group["candidates"][1]["id"], "/wrong");
}

#[test]
fn absence_is_distinct_from_bad_catalog_or_unavailable_bundle() {
    let fixture = Fixture::new();
    let absent = fixture.check("", "", VERIFY, 0);
    assert_eq!(absent["status"], "unenrolled");
    assert_eq!(absent["candidates"], json!([]));

    fixture.write("okf-catalog.yaml", "# guidance.team: mention only\ncatalog_version: 2\nbundles:\n  other.notes:\n    location: {type: directory, path: missing}\n");
    assert_eq!(fixture.check("", "", VERIFY, 0)["status"], "unenrolled");
    for malformed in [
        "catalog_version: 2\nbundles:\n  records.other: {location: {type: git}}\n",
        "catalog_version: 2\ndefault_bundle: missing.records\nbundles: {}\n",
        "catalog_version: 2\nbundles: {}\nbundles: {}\n",
    ] {
        fixture.write("okf-catalog.yaml", malformed);
        assert_eq!(
            fixture.check("", "", VERIFY, 1)["findings"][0]["code"],
            "catalog"
        );
    }
    fixture.write(
        "okf-catalog.yaml",
        "catalog_version: 2\nbundles:\n  \"guidance.missing\": {location: {type: directory, path: missing}}\n",
    );
    let missing = fixture.check("", "", VERIFY, 1);
    assert_eq!(missing["findings"][0]["code"], "native-context");
    assert_eq!(missing["findings"][0]["bundle"], "guidance.missing");
    assert!(
        missing["findings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("guidance.missing"),
        "{missing}"
    );
}

#[test]
fn complete_query_cannot_hide_malformed_routing() {
    let fixture = Fixture::new();
    for (text, expected) in [
        (
            rule("acceptance-chek", "Typo.", "Body.", ""),
            "unsupported guidance decision",
        ),
        (
            rule(
                "investigation",
                "Governing.",
                "Body.",
                "decisions: [acceptance-check]\n",
            ),
            "duplicate",
        ),
        (
            rule("acceptance-check", "Governing.", "Body.", "").replacen(
                "GuidanceRule",
                "GuidanceRuel",
                1,
            ),
            "guidanceruel",
        ),
    ] {
        fixture.write("team/bad.md", text);
        let error = fixture.check("receiver", "", VERIFY, 1);
        assert!(
            error.to_string().to_lowercase().contains(expected),
            "{error}"
        );
    }
}

#[test]
fn applies_skill_limits_and_project_consultations() {
    let fixture = Fixture::new();
    fixture.write(
        "team/shared.md",
        rule(
            "acceptance-check",
            "Review applies.",
            "Body.",
            "skills:\n- verify\n",
        ),
    );
    let build = fixture.check(
        "receiver",
        "",
        &["--consumer", "build", "--decision", "acceptance-check"],
        0,
    );
    assert_eq!(build["candidates"].as_array().unwrap().len(), 1);
    let verify = fixture.check("receiver", "", VERIFY, 0);
    assert_eq!(verify["candidates"].as_array().unwrap().len(), 2);
    fixture.write("team/consultations.md", consultations("SkillConsultations"));
    fixture.write(
        "team/custom.md",
        rule("window-approval", "Window changes.", "Body.", ""),
    );
    let custom = fixture.check(
        "receiver",
        "",
        &[
            "--consumer",
            "window-audit",
            "--decision",
            "window-approval",
        ],
        0,
    );
    assert_eq!(custom["candidates"][0]["id"], "/custom");
    fixture.check(
        "receiver",
        "",
        &["--consumer", "verify", "--decision", "window-approval"],
        2,
    );
    fixture.check("receiver", "", &["--consumer", "verify"], 2);
    fixture.check("receiver", "", &["--decision", "acceptance-check"], 2);
    fixture.check(
        "receiver",
        "",
        &[VERIFY, &["--decision", "acceptance-check"]].concat(),
        2,
    );
}

#[test]
fn current_checker_reads_legacy_and_current_bundles_together() {
    let fixture = Fixture::new();
    fixture.write("team/ontology.yaml", LEGACY_ONTOLOGY);
    fixture.write("team/consultations.md", consultations("GuidanceConsumer"));
    fixture.write(
        "team/shared.md",
        rule(
            "acceptance-check",
            "Legacy rule applies.",
            "Body.",
            "consumers:\n- verify\n",
        ),
    );
    fixture.write(
        "receiver/local/custom.md",
        rule(
            "window-approval",
            "Window changes.",
            "Body.",
            "skills:\n- window-audit\n",
        ),
    );

    let authoring = fixture.check("receiver", "", &[], 0);
    assert_eq!(authoring["inspected_rules"], 4);
    let verify = fixture.check("receiver", "", VERIFY, 0);
    assert_eq!(verify["candidates"][1]["bundle"], "guidance.team");
    assert_eq!(verify["candidates"][1]["id"], "/shared");
    let build = fixture.check(
        "receiver",
        "",
        &["--consumer", "build", "--decision", "acceptance-check"],
        0,
    );
    assert_eq!(build["candidates"].as_array().unwrap().len(), 1);
    assert_eq!(build["candidates"][0]["bundle"], "guidance.local");
    let audit = fixture.check(
        "receiver",
        "",
        &[
            "--consumer",
            "window-audit",
            "--decision",
            "window-approval",
        ],
        0,
    );
    assert_eq!(audit["candidates"].as_array().unwrap().len(), 1);
    assert_eq!(audit["candidates"][0]["id"], "/custom");

    fixture.write(
        "receiver/local/consultations.md",
        consultations("SkillConsultations"),
    );
    let duplicate = fixture.check("receiver", "", VERIFY, 1);
    assert!(
        duplicate["findings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("more than one consultation declaration")
    );
}

#[test]
fn incompatible_skill_limits_and_missing_concept_declarations_are_unresolved() {
    let fixture = Fixture::new();
    fixture.write(
        "team/shared.md",
        rule(
            "acceptance-check",
            "Ambiguous scope.",
            "Body.",
            "skills:\n- verify\nconsumers:\n- build\n",
        ),
    );
    let ambiguous = fixture.check("receiver", "", VERIFY, 1);
    assert!(
        ambiguous["findings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("cannot specify both skills and consumers")
    );

    fs::remove_file(fixture.path("team/shared.md")).unwrap();
    fs::remove_file(fixture.path("team/irrelevant.md")).unwrap();
    for kind in ["GuidanceRule", "SkillConsultations"] {
        fixture.write(
            "team/ontology.yaml",
            format!("okf_ontology: '0.1'\nconcepts:\n  {kind}: {{}}\n"),
        );
        let missing = fixture.check("receiver", "", VERIFY, 1);
        assert_eq!(missing["findings"][0]["code"], "metadata");
        assert!(
            missing["findings"][0]["message"]
                .as_str()
                .unwrap()
                .contains("must declare GuidanceRule and SkillConsultations")
        );
    }
}

#[test]
fn native_lint_enforces_inline_locator_and_enum_constraints() {
    let fixture = Fixture::new();
    for (field, text) in [
        (
            "effect",
            rule("acceptance-check", "Applies.", "Body.", "")
                .replace("effect: obligation", "effect: recommendation"),
        ),
        (
            "rule_refs",
            rule(
                "acceptance-check",
                "Applies.",
                "Body.",
                "rule_refs:\n- locator: relative/definition\n",
            ),
        ),
        (
            "alternative_for.kind",
            rule(
                "acceptance-check",
                "Applies.",
                "Body.",
                "alternative_for:\n  kind: other\n  locator: AGENTS.md\n",
            )
            .replace("effect: obligation", "effect: alternative"),
        ),
        (
            "supporting_skill.use",
            rule(
                "acceptance-check",
                "Applies.",
                "Body.",
                "supporting_skill:\n  name: reader-audit\n  use: recommended\n",
            ),
        ),
    ] {
        fixture.write("team/shared.md", text);
        let result = fixture.check("receiver", "", VERIFY, 1);
        let finding = &result["findings"][0];
        assert_eq!(finding["code"], "native-lint", "{result}");
        assert!(
            finding["message"].as_str().unwrap().contains(field),
            "{result}"
        );
    }
}

#[test]
fn model_selection_routes_to_its_consumers() {
    let fixture = Fixture::new();
    fixture.write(
        "team/models.md",
        rule(
            "model-selection\n- calibration-cases",
            "Model selection applies.",
            "Body.",
            "",
        ),
    );
    assert_eq!(fixture.check("receiver", "", &[], 0)["inspected_rules"], 4);
    let expected = json!([
        {"bundle":"guidance.team", "id":"/models", "decisions":["model-selection"], "applies_when":"Model selection applies."}
    ]);
    for consumer in ["orchestrate", "calibrate", "advise"] {
        let reply = fixture.check(
            "receiver",
            "",
            &["--consumer", consumer, "--decision", "model-selection"],
            0,
        );
        assert_eq!(reply["status"], "ready");
        assert_eq!(reply["candidates"], expected);
    }
    let mixed = fixture.check(
        "receiver",
        "",
        &[
            "--consumer",
            "calibrate",
            "--decision",
            "model-selection",
            "--decision",
            "calibration-cases",
        ],
        0,
    );
    let mut expected_mixed = expected;
    expected_mixed[0]["decisions"] = json!(["model-selection", "calibration-cases"]);
    assert_eq!(mixed["candidates"], expected_mixed);

    fixture.check(
        "receiver",
        "",
        &["--consumer", "verify", "--decision", "model-selection"],
        2,
    );
}

#[test]
fn authoring_checks_exact_governing_section() {
    let fixture = Fixture::new();
    let catalog = CATALOG.replace("deliberately-broken", "product");
    fixture.write("receiver/okf-catalog.yaml", catalog);
    fixture.write("receiver/product/okf-bundle.yaml", "manifest_version: 1\n");
    fixture.write("receiver/product/owner.md", "---\ntype: Contract\ntitle: Format\n---\n# Format\n\n## Stable reader\n\nRequired adapter.\n");
    let reference =
        "rule_refs:\n- locator: okf://records.other/owner\n  heading: [Format, Stable reader]\n";
    fixture.write(
        "receiver/local/check.md",
        rule("acceptance-check", "Governing.", "Body.", reference),
    );
    let author = fixture.check("receiver", "", &[], 0);
    assert_eq!(author["inspected_rules"], 3);
    fixture.write(
        "receiver/local/check.md",
        rule(
            "acceptance-check",
            "Governing.",
            "Body.",
            &reference.replace("Stable reader", "Missing reader"),
        ),
    );
    let error = fixture.check("receiver", "", &[], 1);
    assert_eq!(error["findings"][0]["code"], "governing-reference");
    assert_eq!(error["findings"][0]["id"], "/check");

    // A locator and its heading still resolve when the governing type is wrong.
    let typed_ontology = ONTOLOGY.replacen(
        "  GuidanceRule:\n",
        "  GuidanceRule:\n    references:\n      governing:\n        selector: rule_refs[].locator\n        target: records.other:Contract\n        cardinality: 0..n\n    relationships:\n      governing_scope:\n        reference: governing\n        kind: governs-with\n        inverse: governs-rule\n",
        1,
    );
    fixture.write("receiver/local/ontology.yaml", typed_ontology);
    fixture.write(
        "receiver/local/check.md",
        rule("acceptance-check", "Governing.", "Body.", reference),
    );
    fixture.write(
        "receiver/product/owner.md",
        "---\ntype: Note\ntitle: Format\n---\n# Format\n\n## Stable reader\n\nRequired adapter.\n",
    );
    let mismatch = fixture.check("receiver", "", &[], 1);
    assert_eq!(mismatch["findings"][0]["code"], "governing-reference");
    assert!(
        mismatch["findings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("outside its declared target namespace/types"),
        "{mismatch}"
    );
}

/// Run a check without `--json` and return its exit code and human-readable output.
fn check_text(fixture: &Fixture, target: &str, args: &[&str]) -> (i32, String) {
    let mut command = Command::new(CENTIMANE);
    command.current_dir(fixture.path(""));
    isolate_okf(&mut command, fixture.path("native-cache")).env_remove("OKF_CATALOG");
    command
        .args(["guidance", "check", "--target"])
        .arg(fixture.path(target))
        .args(args);
    let output = command.output().unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
    )
}

/// A fixture whose `records.other` registration is a readable governing bundle.
fn governed_fixture() -> Fixture {
    let fixture = Fixture::new();
    let catalog = CATALOG.replace("deliberately-broken", "product");
    fixture.write("receiver/okf-catalog.yaml", catalog);
    fixture.write("receiver/product/okf-bundle.yaml", "manifest_version: 1\n");
    fixture.write("receiver/product/owner.md", "---\ntype: Contract\ntitle: Format\n---\n# Format\n\n## Stable reader\n\nRequired adapter.\n");
    fixture
}

#[test]
fn keyed_check_resolves_shortlisted_governing_references() {
    let fixture = governed_fixture();
    let reference =
        "rule_refs:\n- locator: okf://records.other/owner\n  heading: [Format, Stable reader]\n";
    fixture.write(
        "receiver/local/check.md",
        rule("acceptance-check", "Governing.", "Body.", reference),
    );
    let ready = fixture.check("receiver", "", VERIFY, 0);
    assert_eq!(ready["status"], "ready");
    assert_eq!(
        rows(&ready, "candidates"),
        [("guidance.local", "/check"), ("guidance.team", "/shared")]
            .map(|(bundle, id)| (bundle.to_owned(), id.to_owned()))
    );

    // A shortlisted rule with a missing heading or concept leaves the decision unresolved.
    for (broken, missing) in [
        (
            reference.replace("Stable reader", "Missing reader"),
            "heading [\"Format\",\"Missing reader\"]",
        ),
        (
            reference.replace("records.other/owner", "records.other/absent"),
            "okf://records.other/absent",
        ),
    ] {
        fixture.write(
            "receiver/local/check.md",
            rule("acceptance-check", "Governing.", "Body.", &broken),
        );
        let error = fixture.check("receiver", "", VERIFY, 1);
        assert_eq!(error["findings"].as_array().unwrap().len(), 1, "{error}");
        let finding = &error["findings"][0];
        assert_eq!(finding["code"], "governing-reference");
        assert_eq!(finding["bundle"], "guidance.local");
        assert_eq!(finding["id"], "/check");
        let message = finding["message"].as_str().unwrap();
        assert!(message.contains(missing), "{error}");
        assert!(message.contains("okf://records.other/"), "{error}");
        let (code, text) = check_text(&fixture, "receiver", VERIFY);
        assert_eq!(code, 1, "{text}");
        assert!(
            text.starts_with("Project guidance unresolved for "),
            "{text}"
        );
        assert!(
            text.contains("governing-reference · guidance.local · /check · read governing"),
            "{text}"
        );
        assert!(!text.contains("okf://guidance."), "{text}");
    }

    // A broken reference in a rule for another decision does not affect this lookup.
    fixture.write(
        "receiver/local/check.md",
        rule("acceptance-check", "Governing.", "Body.", reference),
    );
    fixture.write(
        "team/irrelevant.md",
        rule(
            "investigation",
            "Investigate logs.",
            "Body.",
            &reference.replace("Stable reader", "Missing reader"),
        ),
    );
    assert_eq!(fixture.check("receiver", "", VERIFY, 0), ready);
    let (code, text) = check_text(&fixture, "receiver", VERIFY);
    assert_eq!(code, 0, "{text}");
    assert!(text.starts_with("Project guidance ready for "), "{text}");
    assert!(
        text.contains("okf://guidance.local/check · acceptance-check"),
        "{text}"
    );
    let listed = fixture.list("receiver", "", &[], 1);
    assert_eq!(listed["bundles"][1]["id"], "guidance.team");
    assert_eq!(listed["bundles"][1]["coverage"], "invalid");
    assert_eq!(listed["findings"][0]["code"], "governing-reference");
    assert_eq!(listed["findings"][0]["id"], "/irrelevant");
    // The same rule is shortlisted for its own decision, and the authoring check reports it.
    let shortlisted = fixture.check(
        "receiver",
        "",
        &["--consumer", "explore", "--decision", "investigation"],
        1,
    );
    assert_eq!(shortlisted["findings"][0]["bundle"], "guidance.team");
    assert_eq!(shortlisted["findings"][0]["id"], "/irrelevant");
    let author = fixture.check("receiver", "", &[], 1);
    assert_eq!(author["findings"][0]["code"], "governing-reference");
    assert_eq!(author["findings"][0]["id"], "/irrelevant");
}

#[test]
fn check_attributes_metadata_findings_to_the_owning_bundle() {
    let fixture = Fixture::new();
    for (text, code, expected) in [
        (
            rule(
                "investigation",
                "Governing.",
                "Body.",
                "decisions: [acceptance-check]\n",
            ),
            "metadata",
            "duplicate",
        ),
        (
            "---\ntype: GuidanceRule\ntitle: [unclosed\ndecisions:\n- acceptance-check\n---\n# Bad\n"
                .to_owned(),
            "native-lint",
            "yaml parse error",
        ),
        (
            "---\n- a\n- b\n---\n# Bad\n".to_owned(),
            "native-lint",
            "yaml parse error",
        ),
        (
            "---\ntype: GuidanceRule\ntitle: Unclosed\n# Bad\n".to_owned(),
            "metadata",
            "missing closing yaml frontmatter delimiter",
        ),
    ] {
        fixture.write("team/bad.md", &text);
        for args in [VERIFY, &[]] {
            let error = fixture.check("receiver", "", args, 1);
            let finding = &error["findings"][0];
            assert_eq!(finding["code"], code, "{error}");
            assert_eq!(finding["bundle"], "guidance.team", "{error}");
            assert_eq!(finding["id"], "/bad", "{error}");
            assert!(
                finding["message"]
                    .as_str()
                    .unwrap()
                    .to_lowercase()
                    .contains(expected),
                "{error}"
            );
        }
        let (status, output) = check_text(&fixture, "receiver", VERIFY);
        assert_eq!(status, 1, "{output}");
        assert!(
            output.contains(&format!("{code} · guidance.team · /bad · ")),
            "{output}"
        );
    }
    // The local bundle owns its own malformed concept, though lint scopes both bundles.
    fs::remove_file(fixture.path("team/bad.md")).unwrap();
    fixture.write("receiver/local/bad.md", "---\n- a\n---\n# Bad\n");
    let local = fixture.check("receiver", "", VERIFY, 1);
    assert_eq!(local["findings"][0]["bundle"], "guidance.local", "{local}");
    assert_eq!(local["findings"][0]["id"], "/bad", "{local}");
}

#[test]
fn observable_edit_during_native_census_leaves_decision_unresolved() {
    let fixture = Fixture::new();
    fixture.write(
        "updated.md",
        rule(
            "acceptance-check",
            "Changed after lint.",
            "Replaced source.",
            "",
        ),
    );
    let native = fixture.wrap_native(
        r#"for arg in "$@"; do
    if [ "$arg" = --full-scan ]; then
        cp "$GUIDANCE_TEST_ROOT/updated.md" "$GUIDANCE_TEST_ROOT/team/shared.md"
        break
    fi
done"#,
    );
    let response = fixture.run_wrapped("receiver", &native, 1);
    assert_eq!(response["findings"][0]["code"], "input-changed");
}

#[test]
fn runtime_batches_the_native_context_lint_and_census() {
    let fixture = Fixture::new();
    let native = fixture.wrap_native(r#"printf '%s\n' "$*" >> "$GUIDANCE_TEST_ROOT/commands.log""#);
    let response = fixture.run_wrapped("receiver", &native, 0);
    assert_eq!(response["status"], "ready");
    let log = fs::read_to_string(fixture.path("commands.log")).unwrap();
    let calls: Vec<_> = log.lines().collect();
    assert_eq!(calls.len(), 3, "{log}");
    for (call, operation) in calls.iter().zip(["bundle context", "lint", "search"]) {
        assert!(call.contains(operation), "{call}");
        assert!(call.contains("--scope-bundle=guidance.team"), "{call}");
        assert!(!call.contains("--catalog-scope"), "{call}");
    }
    assert!(calls[2].contains("--full-scan"), "{log}");
    assert!(!calls[2].contains("--body"), "{log}");
    assert!(!calls[2].contains("--facet-filter"), "{log}");
}

#[test]
fn a_successful_native_page_does_not_authorize_an_incomplete_shortlist() {
    let fixture = Fixture::new();
    let native = fixture.wrap_native(
        r#"for arg in "$@"; do
    if [ "$arg" = --full-scan ]; then
        set -- "$@" --limit 1
        break
    fi
done"#,
    );
    let response = fixture.run_wrapped("receiver", &native, 1);
    assert_eq!(response["findings"][0]["code"], "metadata");
    assert!(
        response["findings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("did not deliver every examined concept"),
        "{response}"
    );
}

#[test]
fn documented_project_guidance_resolves_in_a_consumer_without_harness_assets() {
    // Exercise the files a maintainer authors from the distribution guide.
    let guide = include_str!("../../package/harness-src/resources/distribution/README.md");
    let setup = guide
        .split_once("## Add project guidance")
        .unwrap()
        .1
        .split_once("\n## Adopt from a marketplace")
        .unwrap()
        .0;
    let example = |heading: &str, language: &str| {
        setup
            .split_once(heading)
            .unwrap()
            .1
            .split_once(&format!("```{language}\n"))
            .unwrap()
            .1
            .split_once("\n```")
            .unwrap()
            .0
    };
    let fixture = Fixture::new();
    let consumer = "consumer";
    for (heading, language, path) in [
        ("### Example catalog", "yaml", "okf-catalog.yaml"),
        (
            "### Local rule",
            "markdown",
            "guidance/delivery/receipt-check.md",
        ),
        (
            "### Shared rule",
            "markdown",
            "team-guidance/delivery/receipt-evidence.md",
        ),
        (
            "### Owning contract",
            "markdown",
            "product/contracts/receipt-format.md",
        ),
        (
            "### Extension declaration",
            "markdown",
            "guidance/tools/receipt-review.md",
        ),
        (
            "### Select an explicitly permitted alternative",
            "markdown",
            "guidance/delivery/planning-sample.md",
        ),
    ] {
        fixture.write(&format!("{consumer}/{path}"), example(heading, language));
    }
    for bundle in ["guidance", "team-guidance"] {
        let root = format!("{consumer}/{bundle}");
        fixture.write(
            &format!("{root}/okf-bundle.yaml"),
            example("### Guidance bundle manifest", "yaml"),
        );
        fixture.write(&format!("{root}/ontology.yaml"), ONTOLOGY);
    }
    fixture.write(
        &format!("{consumer}/product/okf-bundle.yaml"),
        "manifest_version: 1\n",
    );
    let checker = |args: &[&str]| fixture.check(consumer, "", args, 0);
    let author = checker(&[]);
    assert_eq!(author["inspected_rules"], 3);
    assert_eq!(author["candidates"], serde_json::json!([]));
    let verification = checker(&[
        "--consumer",
        "verify",
        "--decision",
        "acceptance-check",
        "--decision",
        "acceptance-evidence",
    ]);
    assert_eq!(verification["status"], "ready");
    let candidates: Vec<_> = verification["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| {
            (
                rule["bundle"].as_str().unwrap(),
                rule["id"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        candidates,
        [
            ("guidance.receipts", "/delivery/receipt-check"),
            ("guidance.team", "/delivery/receipt-evidence"),
        ]
    );
    assert_eq!(verification["bundles"].as_array().unwrap().len(), 2);
    assert!(
        !verification
            .to_string()
            .contains("retained prior-reader fixture")
    );
    let planning = checker(&["--consumer", "plan-work", "--decision", "work-planning"]);
    assert_eq!(planning["candidates"].as_array().unwrap().len(), 1);
    assert_eq!(planning["candidates"][0]["id"], "/delivery/planning-sample");
}

#[test]
fn help_lists_check_and_list() {
    let help = |args: &[&str]| {
        let output = Command::new(CENTIMANE).args(args).output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    };
    let guidance = help(&["guidance", "--help"]);
    assert!(
        guidance.contains("centimane guidance check --target"),
        "{guidance}"
    );
    assert!(
        guidance.contains("centimane guidance list --target"),
        "{guidance}"
    );
    let list = help(&["guidance", "list", "--help"]);
    assert!(list.contains("this Centimane installation"), "{list}");
    assert!(
        list.contains(
            "okf --catalog <absolute-root>/okf-catalog.yaml --bundle-id <bundle> show <id>"
        ),
        "{list}"
    );
    let check = help(&["guidance", "check", "--help"]);
    assert!(check.contains("unavailable bundle"), "{check}");
    assert!(check.contains("centimane guidance list"), "{check}");
    assert!(help(&["--help"]).contains("guidance"));
}

#[test]
fn listing_shows_shared_consultations_without_enrollment() {
    let fixture = Fixture::new();
    let table = shared_table();
    for target in ["", "unenrolled"] {
        if target == "unenrolled" {
            fixture.write(
                "unenrolled/okf-catalog.yaml",
                "catalog_version: 2\nbundles:\n  product.only: {location: {type: directory, path: product}}\n",
            );
        }
        let data = fixture.list(target, "", &[], 0);
        assert_eq!(data["status"], "unenrolled");
        assert_eq!(data["bundles"], json!([]));
        assert_eq!(data["candidates"], json!([]));
        assert_eq!(data["findings"], json!([]));
        let consultations = data["consultations"].as_array().unwrap();
        assert_eq!(consultations.len(), table.len());
        for (row, (decision, skills, when)) in consultations.iter().zip(&table) {
            assert_eq!(row["decision"], *decision);
            assert_eq!(row["skills"], json!(skills));
            assert_eq!(row["when"], *when);
            assert_eq!(row["candidates"], 0);
            assert_eq!(
                row["source"],
                json!({"kind": "shared", "resource": "resources/procedures/project-guidance.md", "version": env!("CARGO_PKG_VERSION")})
            );
        }
    }

    let acceptance = fixture.list("", "", &["--decision", "acceptance-check"], 0);
    assert_eq!(decisions(&acceptance), ["acceptance-check"]);
    let text = fixture.list_command("", "", &[]).output().unwrap();
    assert!(text.status.success());
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(
        text.starts_with("Project guidance listing unenrolled for "),
        "{text}"
    );
    assert!(
        text.contains("acceptance-check\n  build, verify · shared "),
        "{text}"
    );

    // A complete scope makes an unknown key or skill an invalid invocation.
    for args in [
        &["--decision", "acceptance-chek"][..],
        &["--consumer", "okf-feedback"],
        &["--decision", "adoption", "--decision", "adoption"],
        &["--consumer", "build", "--consumer", "build"],
        &["--consumer", " "],
    ] {
        fixture.list("", "", args, 2);
    }
    let relative = Command::new(CENTIMANE)
        .args(["guidance", "list", "--target", "relative/root", "--json"])
        .output()
        .unwrap();
    listing(relative, 2);
}

#[test]
fn listing_returns_qualified_candidates_and_project_consultations() {
    let fixture = Fixture::new();
    fixture.write("team/consultations.md", consultations("SkillConsultations"));
    fixture.write(
        "team/custom.md",
        rule("window-approval", "Window changes.", "Body.", ""),
    );
    // The same local ID in two bundles.
    fixture.write(
        "team/check.md",
        rule(
            "acceptance-check",
            "Team check applies.",
            "TEAM-CHECK-BODY",
            "skills:\n- verify\npaths:\n- src/receipts\n",
        ),
    );
    fixture.write(
        "receiver/local/check.md",
        rule(
            "acceptance-check",
            "Receiver fixture applies.",
            "LOCAL-CHECK-BODY",
            "",
        ),
    );

    let data = fixture.list("receiver", "", &[], 0);
    assert_eq!(data["status"], "ready");
    for bundle in data["bundles"].as_array().unwrap() {
        assert_eq!(bundle["coverage"], "complete");
        assert_eq!(bundle["version"], "working-tree");
    }
    assert_eq!(
        rows(&data, "candidates"),
        [
            ("guidance.local", "/check"),
            ("guidance.team", "/check"),
            ("guidance.team", "/custom"),
            ("guidance.team", "/irrelevant"),
            ("guidance.team", "/shared"),
        ]
        .map(|(bundle, id)| (bundle.to_owned(), id.to_owned()))
    );
    assert_eq!(
        data["candidates"][1],
        json!({"bundle": "guidance.team", "id": "/check", "decisions": ["acceptance-check"],
            "applies_when": "Team check applies.", "paths": ["src/receipts"],
            "skills": ["verify"], "effect": "obligation"})
    );
    let project = data["consultations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["source"]["kind"] == "project")
        .unwrap();
    assert_eq!(
        *project,
        json!({"decision": "window-approval", "skills": ["window-audit"], "when": null,
            "source": {"kind": "project", "bundle": "guidance.team", "id": "/consultations"},
            "candidates": 1})
    );
    let acceptance = &data["consultations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["decision"] == "acceptance-check")
        .unwrap()["candidates"];
    assert_eq!(*acceptance, 3);
    assert!(!data.to_string().contains("IRRELEVANT-BODY-MARKER"));
    assert!(!data.to_string().contains("CHECK-BODY"));

    // Each qualified identity opens its own rule through native OKF, unchanged.
    let catalog = fixture.path("receiver/okf-catalog.yaml");
    for (bundle, marker) in [
        ("guidance.local", "LOCAL-CHECK-BODY"),
        ("guidance.team", "TEAM-CHECK-BODY"),
    ] {
        let row = data["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["bundle"] == bundle && row["id"] == "/check")
            .unwrap();
        let shown = Command::new("okf")
            .current_dir(fixture.path("receiver"))
            .env("OKF_CACHE_DIR", fixture.path("native-cache"))
            .arg("--catalog")
            .arg(&catalog)
            .args(["--bundle-id", row["bundle"].as_str().unwrap()])
            .args(["show", row["id"].as_str().unwrap()])
            .output()
            .unwrap();
        assert!(shown.status.success());
        let body = String::from_utf8(shown.stdout).unwrap();
        assert!(body.contains(marker), "{body}");
    }

    let text = fixture.list_command("receiver", "", &[]).output().unwrap();
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(
        text.contains("Bundle guidance.team · complete · "),
        "{text}"
    );
    assert!(
        text.contains("guidance.team · /check · acceptance-check · verify · obligation"),
        "{text}"
    );
    assert!(
        text.contains(
            "window-approval\n  window-audit · project guidance.team · /consultations · 1 candidate"
        ),
        "{text}"
    );
    assert!(!text.contains("IRRELEVANT-BODY-MARKER"));
}

#[test]
fn listing_filters_select_any_value_within_a_flag_and_all_flags() {
    let fixture = Fixture::new();
    fixture.write(
        "team/shared.md",
        rule(
            "acceptance-check",
            "Review applies.",
            "Body.",
            "skills:\n- verify\n",
        ),
    );
    fixture.write(
        "team/plan.md",
        rule(
            "work-planning\n- acceptance-check",
            "Planning applies.",
            "Body.",
            "",
        ),
    );
    let candidates = |args: &[&str]| {
        let data = fixture.list("receiver", "", args, 0);
        let ids: Vec<_> = rows(&data, "candidates")
            .into_iter()
            .map(|(bundle, id)| format!("{bundle}{id}"))
            .collect();
        (
            ids,
            decisions(&data)
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        )
    };
    let (all, _) = candidates(&[]);
    assert_eq!(all.len(), 4);
    let (ids, keys) = candidates(&["--decision", "acceptance-check"]);
    assert_eq!(
        ids,
        [
            "guidance.local/check",
            "guidance.team/plan",
            "guidance.team/shared"
        ]
    );
    assert_eq!(keys, ["acceptance-check"]);
    let (ids, keys) = candidates(&[
        "--decision",
        "acceptance-check",
        "--decision",
        "investigation",
    ]);
    assert_eq!(ids.len(), 4);
    assert_eq!(keys, ["acceptance-check", "investigation"]);
    let (ids, keys) = candidates(&["--consumer", "build"]);
    assert_eq!(ids, ["guidance.local/check", "guidance.team/plan"]);
    assert!(
        keys.contains(&"delivery-completion".to_owned())
            && !keys.contains(&"work-planning".to_owned())
    );
    let (ids, _) = candidates(&["--consumer", "build", "--consumer", "explore"]);
    assert_eq!(
        ids,
        [
            "guidance.local/check",
            "guidance.team/irrelevant",
            "guidance.team/plan"
        ]
    );
    // Both flags: the consulting skill must consult a selected key the rule lists.
    let (ids, keys) = candidates(&["--consumer", "plan-work", "--decision", "acceptance-check"]);
    assert!(ids.is_empty() && keys.is_empty(), "{ids:?} {keys:?}");
    let (ids, keys) = candidates(&["--consumer", "plan-work", "--decision", "work-planning"]);
    assert_eq!(ids, ["guidance.team/plan"]);
    assert_eq!(keys, ["work-planning"]);
    let (ids, _) = candidates(&["--consumer", "verify", "--decision", "acceptance-check"]);
    assert_eq!(ids.len(), 3);
    // A complete result with zero matches stays ready.
    let (ids, keys) = candidates(&["--decision", "adoption"]);
    assert!(ids.is_empty());
    assert_eq!(keys, ["adoption"]);
}

#[test]
fn listing_omits_only_the_shared_consultation_rows() {
    let fixture = Fixture::new();
    fixture.write("team/consultations.md", consultations("SkillConsultations"));
    fixture.write(
        "team/custom.md",
        rule("window-approval", "Window changes.", "Body.", ""),
    );
    let kinds = |data: &Value| -> Vec<String> {
        data["consultations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["source"]["kind"].as_str().unwrap().to_owned())
            .collect()
    };
    let full = fixture.list("receiver", "", &[], 0);
    let omitted = fixture.list("receiver", "", &["--omit-shared", "--omit-shared"], 0);
    assert!(kinds(&full).contains(&"shared".to_owned()));
    assert_eq!(kinds(&omitted), ["project"]);
    for field in [
        "status",
        "target",
        "bundles",
        "candidates",
        "instructions",
        "findings",
    ] {
        assert_eq!(full[field], omitted[field], "{field}");
    }
    let project: Vec<_> = full["consultations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["source"]["kind"] == "project")
        .cloned()
        .collect();
    assert_eq!(omitted["consultations"], json!(project));
    assert_eq!(
        omitted.as_object().unwrap().keys().collect::<Vec<_>>(),
        full.as_object().unwrap().keys().collect::<Vec<_>>()
    );

    // A decision filter selects as before; shared rows then drop out of the result.
    let data = fixture.list(
        "receiver",
        "",
        &["--omit-shared", "--decision", "acceptance-check"],
        0,
    );
    assert_eq!(data["consultations"], json!([]));
    assert_eq!(
        data["candidates"],
        full_filtered(&fixture, &["--decision", "acceptance-check"])
    );
    let data = fixture.list(
        "receiver",
        "",
        &["--decision", "window-approval", "--omit-shared"],
        0,
    );
    assert_eq!(kinds(&data), ["project"]);
    // A consumer filter that only a shared skill satisfies leaves no consultation rows.
    let data = fixture.list("receiver", "", &["--omit-shared", "--consumer", "build"], 0);
    assert_eq!(data["consultations"], json!([]));
    assert_eq!(
        data["candidates"],
        full_filtered(&fixture, &["--consumer", "build"])
    );
    let data = fixture.list(
        "receiver",
        "",
        &["--omit-shared", "--consumer", "window-audit"],
        0,
    );
    assert_eq!(kinds(&data), ["project"]);

    // Validation still uses the full vocabulary: shared keys and skills stay valid.
    fixture.list(
        "receiver",
        "",
        &[
            "--omit-shared",
            "--decision",
            "adoption",
            "--consumer",
            "adopt",
        ],
        0,
    );
    for args in [
        &["--omit-shared", "--decision", "acceptance-chek"][..],
        &["--omit-shared", "--consumer", "okf-feedback"],
    ] {
        fixture.list("receiver", "", args, 2);
    }

    // The check command does not accept the option.
    let check = fixture
        .command("receiver", "", &["--omit-shared"])
        .output()
        .unwrap();
    assert_eq!(check.status.code(), Some(2));

    // Text mode ends the consultation section with the omission line.
    let text = fixture
        .list_command("receiver", "", &["--omit-shared"])
        .output()
        .unwrap();
    assert!(text.status.success());
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(
        text.contains(
            "window-approval\n  window-audit · project guidance.team · /consultations · 1 candidate\n\
             Shared consultations omitted\n\nCandidates\n"
        ),
        "{text}"
    );
    assert!(!text.contains(" · shared "), "{text}");
    assert!(!text.contains("acceptance-check\n"), "{text}");

    // An unenrolled target keeps its status with no rows.
    let data = fixture.list("", "", &["--omit-shared"], 0);
    assert_eq!(data["status"], "unenrolled");
    assert_eq!(data["consultations"], json!([]));
    let text = fixture
        .list_command("", "", &["--omit-shared"])
        .output()
        .unwrap();
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(
        text.starts_with("Project guidance listing unenrolled for ")
            && text.ends_with("\nConsultations\nShared consultations omitted\n"),
        "{text}"
    );

    // Omission never turns a partial listing into a usable one.
    fixture.write("team/bad.md", rule("acceptance-chek", "Typo.", "Body.", ""));
    let partial = fixture.list("receiver", "", &["--omit-shared"], 1);
    let full_partial = fixture.list("receiver", "", &[], 1);
    assert_eq!(partial["status"], "partial");
    for field in ["bundles", "candidates", "findings"] {
        assert_eq!(partial[field], full_partial[field], "{field}");
    }
    assert_eq!(kinds(&partial), ["project"]);
    let missing = fixture.list("missing-target", "", &["--omit-shared"], 1);
    assert_eq!(missing["status"], "partial");
    assert_eq!(missing["findings"][0]["code"], "target");
    assert_eq!(missing["consultations"], json!([]));
    // An unknown key in an incomplete scope stays a finding, not an invalid invocation.
    fs::rename(fixture.path("team"), fixture.path("team-away")).unwrap();
    let unknown = fixture.list(
        "receiver",
        "",
        &["--omit-shared", "--decision", "window-approval"],
        1,
    );
    assert_eq!(unknown["findings"][1]["code"], "unknown-decision");
}

fn full_filtered(fixture: &Fixture, args: &[&str]) -> Value {
    fixture.list("receiver", "", args, 0)["candidates"].clone()
}

#[test]
fn listing_help_describes_omit_shared() {
    let output = Command::new(CENTIMANE)
        .args(["guidance", "list", "--help"])
        .output()
        .unwrap();
    let help = String::from_utf8(output.stdout).unwrap();
    for text in [
        "[--omit-shared]",
        "leaves out only the shared consultation rows",
        "remain known from the shared",
        "candidates, bundles and findings are unaffected",
        "Shared consultations omitted",
    ] {
        assert!(help.contains(text), "{text}: {help}");
    }
    let guidance = Command::new(CENTIMANE)
        .args(["guidance", "--help"])
        .output()
        .unwrap();
    assert!(
        String::from_utf8(guidance.stdout)
            .unwrap()
            .contains("--omit-shared")
    );
}

#[test]
fn listing_keeps_healthy_rows_and_names_each_gap() {
    let fixture = Fixture::new();
    fs::rename(fixture.path("team"), fixture.path("team-away")).unwrap();
    let partial = fixture.list("receiver", "", &[], 1);
    assert_eq!(
        partial["bundles"][1],
        json!({"id": "guidance.team", "root": fixture.directory.path().canonicalize().unwrap().join("team"),
            "version": null, "coverage": "unavailable"})
    );
    assert_eq!(partial["bundles"][0]["coverage"], "complete");
    assert_eq!(
        rows(&partial, "candidates"),
        [("guidance.local".to_owned(), "/check".to_owned())]
    );
    assert_eq!(partial["findings"][0]["code"], "unavailable");
    assert!(
        partial["findings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("guidance.team")
    );
    assert!(!partial["consultations"].as_array().unwrap().is_empty());
    // An unknown requested key or skill is a finding while coverage is incomplete.
    let unknown = fixture.list(
        "receiver",
        "",
        &[
            "--decision",
            "window-approval",
            "--consumer",
            "window-audit",
        ],
        1,
    );
    let codes: Vec<_> = unknown["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|finding| finding["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["unavailable", "unknown-decision", "unknown-skill"]);
    // The strict check names the bundle and clears its candidates.
    let strict = fixture.check("receiver", "", VERIFY, 1);
    assert_eq!(strict["findings"][0]["bundle"], "guidance.team");
    assert!(
        strict["findings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("guidance.team"),
        "{strict}"
    );
    fs::rename(fixture.path("team-away"), fixture.path("team")).unwrap();

    // Invalid routing omits the concept, names it and marks its bundle invalid.
    for (text, expected) in [
        (
            rule("acceptance-chek", "Typo.", "Body.", ""),
            "unsupported guidance decision",
        ),
        (
            rule(
                "investigation",
                "Governing.",
                "Body.",
                "decisions: [acceptance-check]\n",
            ),
            "duplicate",
        ),
    ] {
        fixture.write("team/bad.md", text);
        let invalid = fixture.list("receiver", "", &[], 1);
        assert_eq!(invalid["bundles"][1]["coverage"], "invalid");
        assert_eq!(invalid["bundles"][1]["version"], "working-tree");
        let finding = &invalid["findings"][0];
        assert_eq!(finding["bundle"], "guidance.team");
        assert_eq!(finding["id"], "/bad");
        assert!(
            finding["message"].as_str().unwrap().contains(expected),
            "{invalid}"
        );
        assert_eq!(
            rows(&invalid, "candidates"),
            [
                ("guidance.local", "/check"),
                ("guidance.team", "/irrelevant"),
                ("guidance.team", "/shared")
            ]
            .map(|(bundle, id)| (bundle.to_owned(), id.to_owned()))
        );
        fixture.check("receiver", "", VERIFY, 1);
    }
}

#[test]
fn listing_attributes_an_incomplete_native_census_to_its_bundle() {
    let fixture = Fixture::new();
    let native = fixture.wrap_native(
        r#"for arg in "$@"; do
    if [ "$arg" = --full-scan ]; then
        set -- "$@" --limit 1
        break
    fi
done"#,
    );
    let path = std::env::join_paths(std::iter::once(fixture.path("bin")).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .unwrap();
    let output = fixture
        .list_command("receiver", "", &["--json"])
        .env("GUIDANCE_TEST_NATIVE", native)
        .env("PATH", path)
        .output()
        .unwrap();
    let data = listing(output, 1);
    // The local bundle has one concept, so its page is complete; the team page is not.
    assert_eq!(data["bundles"][0]["coverage"], "complete");
    assert_eq!(data["bundles"][1]["coverage"], "incomplete");
    assert_eq!(data["findings"][0]["code"], "metadata");
    assert_eq!(
        rows(&data, "candidates"),
        [("guidance.local".to_owned(), "/check".to_owned())]
    );
}

#[test]
fn listing_retries_per_bundle_when_native_context_reports_an_unenrolled_bundle() {
    let fixture = Fixture::new();
    // Rewrite a batched context reply so one enrolled bundle is replaced by an unknown
    // unavailable bundle; the counts still agree with the enrolled set.
    let native = fixture.wrap_native(
        r#"case " $* " in
    *" bundle context "*)
        set +e
        "$GUIDANCE_TEST_NATIVE" "$@" > "$GUIDANCE_TEST_ROOT/context.out"
        python3 -I - "$GUIDANCE_TEST_ROOT/context.out" <<'PY'
import json, sys
rows = [json.loads(line) for line in open(sys.argv[1])]
scope = next(row for row in rows if row["kind"] == "context-scope")
rewritten = len(scope["examined"]) > 1
if rewritten:
    scope["examined"].pop()
    scope["unavailable"] = ["guidance.unknown"]
    scope["complete"] = False
    end = rows[-1]
    end.update(exit_code=1, outcome="failed", reasons=["context-scope-unavailable"])
for row in rows:
    print(json.dumps(row))
sys.exit(1 if rewritten else rows[-1]["exit_code"])
PY
        exit $?
        ;;
esac"#,
    );
    let path = std::env::join_paths(std::iter::once(fixture.path("bin")).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .unwrap();
    let output = fixture
        .list_command("receiver", "", &["--json"])
        .env("GUIDANCE_TEST_NATIVE", native)
        .env("GUIDANCE_TEST_ROOT", fixture.path(""))
        .env("PATH", path)
        .output()
        .unwrap();
    let data = listing(output, 0);
    assert_eq!(data["bundles"][0]["coverage"], "complete");
    assert_eq!(data["bundles"][1]["coverage"], "complete");
}

#[test]
fn listing_follows_the_target_and_its_current_working_tree() {
    let fixture = Fixture::new();
    fixture.bundle("alternate");
    fixture.write(
        "alternate/wrong.md",
        rule(
            "acceptance-check",
            "Wrong source applies.",
            "Wrong body.",
            "",
        ),
    );
    fixture.write(
        "exporter/okf.toml",
        "catalog_overrides = \"overrides.yaml\"\n",
    );
    fixture.write(
        "exporter/overrides.yaml",
        "bundles:\n  guidance.team: ../alternate\n",
    );

    let from_target = fixture.list("receiver", "receiver", &[], 0);
    let from_launch = fixture.list("receiver", "exporter", &[], 0);
    assert_eq!(from_target, from_launch);
    assert!(!from_launch.to_string().contains("Wrong source"));
    let exporter = fixture.list("exporter", "receiver", &[], 1);
    assert_eq!(exporter["bundles"][1]["coverage"], "unavailable");
    assert_eq!(exporter["findings"][0]["code"], "root");
    assert_eq!(
        rows(&exporter, "candidates"),
        [("guidance.local".to_owned(), "/check".to_owned())]
    );
    assert_eq!(
        exporter["candidates"][0]["applies_when"],
        "Exporter fixture applies."
    );
    let expected_root = format!("guidance.team={}", fixture.path("alternate").display());
    let authorized = fixture.list(
        "exporter",
        "receiver",
        &["--expect-root", &expected_root],
        0,
    );
    assert_eq!(
        rows(&authorized, "candidates"),
        [("guidance.local", "/check"), ("guidance.team", "/wrong")]
            .map(|(bundle, id)| (bundle.to_owned(), id.to_owned()))
    );
    fixture.list("exporter", "", &["--expect-root", "guidance.none=/tmp"], 2);

    fixture.write(
        "receiver/local/check.md",
        rule("acceptance-check", "Edited receiver fixture.", "Body.", ""),
    );
    let edited = fixture.list("receiver", "", &["--decision", "acceptance-check"], 0);
    assert_eq!(
        edited["candidates"][0]["applies_when"],
        "Edited receiver fixture."
    );
}

#[test]
fn listing_accepts_legacy_and_current_schemas() {
    let fixture = Fixture::new();
    fixture.write("team/ontology.yaml", LEGACY_ONTOLOGY);
    fixture.write("team/consultations.md", consultations("GuidanceConsumer"));
    fixture.write(
        "team/shared.md",
        rule(
            "acceptance-check",
            "Legacy rule applies.",
            "Body.",
            "consumers:\n- verify\n",
        ),
    );
    let data = fixture.list("receiver", "", &[], 0);
    let shared = data["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == "/shared")
        .unwrap();
    assert_eq!(shared["skills"], json!(["verify"]));
    let build = fixture.list("receiver", "", &["--consumer", "build"], 0);
    assert_eq!(
        rows(&build, "candidates"),
        [("guidance.local".to_owned(), "/check".to_owned())]
    );
    let project: Vec<_> = data["consultations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["source"]["kind"] == "project")
        .collect();
    assert_eq!(project.len(), 1);
    assert_eq!(project[0]["source"]["id"], "/consultations");
}

#[test]
fn listing_and_check_leave_repository_state_unchanged() {
    let fixture = Fixture::new();
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .current_dir(fixture.path("receiver"))
            .args([
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "fixture"]);
    let state = || {
        let status: Vec<String> = git(&[
            "--no-optional-locks",
            "status",
            "--porcelain",
            "--untracked-files=all",
        ])
        .lines()
        .filter(|line| !line.ends_with(".okf-transaction.lock"))
        .map(str::to_owned)
        .collect();
        (
            git(&["rev-parse", "HEAD"]),
            git(&["ls-files", "-s"]),
            git(&["for-each-ref"]),
            status,
        )
    };
    let before = state();
    fixture.list("receiver", "", &[], 0);
    fixture.list("receiver", "", &["--decision", "acceptance-check"], 0);
    fixture.check("receiver", "", VERIFY, 0);
    fixture.check("receiver", "", &[], 0);
    assert_eq!(state(), before);
    assert!(!fixture.path("receiver/local/.okf-transaction").exists());
}

const SECOND_FORMAT: &str = "---\ntype: Contract\ntitle: Window\n---\n# Window\n\n## Limits\n\nLimits.\n\n## Dup\n\nA\n\n## Dup\n\nB\n";

/// A fixture with two readable governing bundles, `records.other` and `records.second`.
fn two_owner_fixture() -> Fixture {
    let fixture = governed_fixture();
    fixture.write(
        "receiver/okf-catalog.yaml",
        CATALOG.replace("deliberately-broken", "product")
            + "  records.second: {location: {type: directory, path: second}}\n",
    );
    fixture.write("receiver/second/okf-bundle.yaml", "manifest_version: 1\n");
    fixture.write("receiver/second/window.md", SECOND_FORMAT);
    fixture
}

fn refs(entries: &[(&str, Option<&str>)]) -> String {
    let mut text = String::from("rule_refs:\n");
    for (locator, heading) in entries {
        text.push_str(&format!("- locator: okf://{locator}\n"));
        if let Some(heading) = heading {
            text.push_str(&format!("  heading: {heading}\n"));
        }
    }
    text
}

fn native_calls(fixture: &Fixture) -> Vec<String> {
    fs::read_to_string(fixture.path("commands.log"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn operation_count(calls: &[String], operation: &str) -> usize {
    calls
        .iter()
        .filter(|call| call.contains(&format!("--guidance off {operation} ")))
        .count()
}

#[test]
fn references_across_owning_bundles_resolve_in_one_read_each() {
    let fixture = two_owner_fixture();
    let entries = refs(&[
        ("records.other/owner", Some("[Format, Stable reader]")),
        ("records.second/window", Some("[Window, Limits]")),
        ("records.other/owner", None),
        ("records.second/window", None),
        ("records.other/owner", Some("[Format]")),
        ("records.second/window", Some("[Window]")),
    ]);
    fixture.write(
        "receiver/local/check.md",
        rule("acceptance-check", "Governing.", "Body.", &entries),
    );
    let native = fixture.wrap_native(r#"printf '%s\n' "$*" >> "$GUIDANCE_TEST_ROOT/commands.log""#);
    let ready = fixture.run_wrapped("receiver", &native, 0);
    assert_eq!(ready["status"], "ready");
    let calls = native_calls(&fixture);
    // One read for each owning bundle and no per-reference show.
    assert_eq!(operation_count(&calls, "read"), 2, "{calls:#?}");
    assert_eq!(operation_count(&calls, "show"), 0, "{calls:#?}");
    for owner in ["records.other", "records.second"] {
        let own: Vec<_> = calls
            .iter()
            .filter(|call| call.contains(&format!("--bundle-id={owner}")))
            .collect();
        let kinds: Vec<_> = own
            .iter()
            .map(|call| {
                ["bundle context", "read"]
                    .into_iter()
                    .find(|kind| call.contains(kind))
                    .unwrap()
            })
            .collect();
        // Open, read, then the closing identity comparison.
        assert_eq!(
            kinds,
            ["bundle context", "read", "bundle context"],
            "{own:#?}"
        );
    }
    // The read delivers the same listing and check outcome as before.
    let listed = fixture.list("receiver", "", &[], 0);
    assert_eq!(listed["findings"], json!([]));
}

#[test]
fn the_first_failing_reference_in_document_order_is_reported() {
    let fixture = two_owner_fixture();
    let ok_other = ("records.other/owner", Some("[Format, Stable reader]"));
    let ok_second = ("records.second/window", Some("[Window, Limits]"));
    let missing_second = ("records.second/window", Some("[Window, Absent]"));
    let missing_other = ("records.other/owner", Some("[Format, Gone]"));
    let report = |entries: &[(&str, Option<&str>)]| {
        fixture.write(
            "receiver/local/check.md",
            rule("acceptance-check", "Governing.", "Body.", &refs(entries)),
        );
        let author = fixture.check("receiver", "", &[], 1);
        let keyed = fixture.check("receiver", "", VERIFY, 1);
        for error in [&author, &keyed] {
            assert_eq!(error["findings"].as_array().unwrap().len(), 1, "{error}");
            assert_eq!(error["findings"][0]["code"], "governing-reference");
            assert_eq!(error["findings"][0]["bundle"], "guidance.local");
            assert_eq!(error["findings"][0]["id"], "/check");
        }
        assert_eq!(
            author["findings"][0]["message"],
            keyed["findings"][0]["message"]
        );
        author["findings"][0]["message"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    // Across bundles the earlier reference wins whichever bundle owns it.
    let message = report(&[ok_other, missing_second, missing_other, ok_second]);
    assert!(
        message.contains("okf://records.second/window heading [\"Window\",\"Absent\"]"),
        "{message}"
    );
    let message = report(&[ok_second, missing_other, missing_second, ok_other]);
    assert!(
        message.contains("okf://records.other/owner heading [\"Format\",\"Gone\"]"),
        "{message}"
    );
    // A missing document, an ambiguous heading and a partial path fail like a missing heading.
    let message = report(&[
        ok_other,
        ("records.second/window", Some("[Window, Dup]")),
        ("records.other/absent", None),
    ]);
    assert!(
        message.contains("heading [\"Window\",\"Dup\"]"),
        "{message}"
    );
    assert!(message.contains("omitted section"), "{message}");
    let message = report(&[
        ok_second,
        ("records.second/window", Some("[Limits]")),
        ("records.other/owner", None),
    ]);
    assert!(message.contains("heading [\"Limits\"]"), "{message}");
    let message = report(&[ok_other, ("records.other/absent", None), missing_second]);
    assert!(message.contains("okf://records.other/absent"), "{message}");
    assert!(message.contains("omitted outline"), "{message}");

    // The listing reports the first failing reference of each rule and keeps the others.
    fixture.write(
        "receiver/local/check.md",
        rule(
            "acceptance-check",
            "Governing.",
            "Body.",
            &refs(&[ok_other, missing_second, missing_other]),
        ),
    );
    fixture.write(
        "team/shared.md",
        rule(
            "acceptance-check",
            "Team fixture applies.",
            "Team instructions.",
            &refs(&[ok_second, ok_other, ("records.other/owner", None)]),
        ),
    );
    let listed = fixture.list("receiver", "", &[], 1);
    let findings = listed["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1, "{listed}");
    assert_eq!(findings[0]["id"], "/check");
    assert!(
        findings[0]["message"]
            .as_str()
            .unwrap()
            .contains("heading [\"Window\",\"Absent\"]"),
        "{listed}"
    );
    assert_eq!(listed["bundles"][1]["coverage"], "complete");
}

#[test]
fn a_root_change_during_the_reads_is_caught_by_the_closing_comparison() {
    let fixture = two_owner_fixture();
    let heading = Some("[Format, Stable reader]");
    fixture.write(
        "receiver/local/check.md",
        rule(
            "acceptance-check",
            "Governing.",
            "Body.",
            &refs(&[
                ("records.other/owner", heading),
                ("records.other/owner", None),
            ]),
        ),
    );
    // Point the owner at a different root once its read has been delivered.
    fixture.write(
        "moved-catalog.yaml",
        CATALOG.replace("deliberately-broken", "elsewhere"),
    );
    fixture.write(
        "receiver/elsewhere/okf-bundle.yaml",
        "manifest_version: 1\n",
    );
    fixture.write(
        "receiver/elsewhere/owner.md",
        "---\ntype: Contract\ntitle: Format\n---\n# Format\n\n## Stable reader\n\nMoved.\n",
    );
    let native = fixture.wrap_native("");
    write_executable(
        &fixture.path("bin/okf"),
        r#"#!/bin/sh
case " $* " in
*" read "*)
    "$GUIDANCE_TEST_NATIVE" "$@"
    status=$?
    cp "$GUIDANCE_TEST_ROOT/moved-catalog.yaml" "$GUIDANCE_TEST_ROOT/receiver/okf-catalog.yaml"
    exit $status
    ;;
esac
exec "$GUIDANCE_TEST_NATIVE" "$@"
"#,
    );
    let error = fixture.run_wrapped("receiver", &native, 1);
    let finding = &error["findings"][0];
    assert_eq!(finding["code"], "governing-reference", "{error}");
    assert_eq!(finding["id"], "/check");
    let message = finding["message"].as_str().unwrap();
    assert!(message.contains("records.other"), "{error}");
    assert!(message.contains("elsewhere"), "{error}");
}

#[test]
fn a_reference_native_read_rejects_degrades_only_itself() {
    let fixture = two_owner_fixture();
    let mut good = Vec::new();
    for index in 0..40 {
        fixture.write(
            &format!("receiver/second/doc{index}.md"),
            format!(
                "---\ntype: Contract\ntitle: Doc {index}\n---\n# Doc {index}\n\n## Part\n\nText.\n"
            ),
        );
        good.push((
            format!("records.second/doc{index}"),
            format!("[Doc {index}, Part]"),
        ));
    }
    let entries = |extra: &[(&str, Option<&str>)]| {
        let mut all: Vec<(&str, Option<&str>)> = good
            .iter()
            .map(|(locator, heading)| (locator.as_str(), Some(heading.as_str())))
            .collect();
        all.extend_from_slice(extra);
        refs(&all)
    };
    // The reserved index concept makes native read reject a whole request that carries it.
    fixture.write(
        "receiver/local/check.md",
        rule("acceptance-check", "Governing.", "Body.", &entries(&[])),
    );
    fixture.write(
        "team/shared.md",
        rule(
            "acceptance-check",
            "Team fixture applies.",
            "Team instructions.",
            &entries(&[("records.second/index", None)]),
        ),
    );
    let native = fixture.wrap_native(r#"printf '%s\n' "$*" >> "$GUIDANCE_TEST_ROOT/commands.log""#);
    let path = std::env::join_paths(std::iter::once(fixture.path("bin")).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .unwrap();
    let output = fixture
        .list_command("receiver", "", &["--json"])
        .env("GUIDANCE_TEST_NATIVE", &native)
        .env("GUIDANCE_TEST_ROOT", fixture.directory.path())
        .env("PATH", path)
        .output()
        .unwrap();
    let listed = listing(output, 1);
    let findings = listed["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1, "{listed}");
    assert_eq!(findings[0]["id"], "/shared");
    assert!(
        findings[0]["message"]
            .as_str()
            .unwrap()
            .contains("okf://records.second/index"),
        "{listed}"
    );
    let calls = native_calls(&fixture);
    // One read and, for the rejected reference alone, one show.
    assert_eq!(operation_count(&calls, "read"), 1, "{calls:#?}");
    assert_eq!(operation_count(&calls, "show"), 1, "{calls:#?}");
}

#[test]
fn an_early_failure_does_not_open_a_later_owner_bundle() {
    let fixture = two_owner_fixture();
    let entries = refs(&[
        ("records.other/owner", Some("[Format, Missing]")),
        ("records.second/window", Some("[Window, Limits]")),
        ("records.second/window", None),
    ]);
    fixture.write(
        "receiver/local/check.md",
        rule("acceptance-check", "Governing.", "Body.", &entries),
    );
    let native = fixture.wrap_native(r#"printf '%s\n' "$*" >> "$GUIDANCE_TEST_ROOT/commands.log""#);
    let error = fixture.run_wrapped("receiver", &native, 1);
    assert_eq!(error["findings"][0]["code"], "governing-reference");
    assert!(
        error["findings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("heading [\"Format\",\"Missing\"]"),
        "{error}"
    );
    let calls = native_calls(&fixture);
    assert!(
        !calls.iter().any(|call| call.contains("records.second")),
        "{calls:#?}"
    );
    assert!(
        !fixture
            .path("receiver/second/.okf-transaction.lock")
            .exists()
    );
}
