#![cfg(unix)]

mod common;
#[expect(
    dead_code,
    reason = "each test crate uses a subset of the plan fixtures"
)]
mod plan_support;

use common::*;
use plan_support::*;
use serde_json::{Value, json};
use std::fs;
use std::process::Command;

const SCOPE_PLAN: &str = "invoice.planning";
const SCOPE_PRODUCT: &str = "invoice.product";
const SCOPE_DESIGN: &str = "/technical-design/export";
const SCOPE_DESIGN_LOCATOR: &str = "okf://invoice.product/technical-design/export";

fn scope_fixture() -> Fixture {
    let fixture = Fixture::new();
    fs::write(
        fixture.cwd.join("product/ontology.yaml"),
        include_str!("../../product/ontology.yaml"),
    )
    .unwrap();
    for directory in ["invoice", "archive"] {
        let path = fixture.cwd.join(directory).join("ontology.yaml");
        let ontology = fs::read_to_string(&path)
            .unwrap()
            .replace("target: product.main:Specification",
                "target:\n        - invoice.product:Specification\n        - offline.product:Specification");
        fs::write(path, ontology).unwrap();
    }
    for (id, kind, title, refs) in [
        (
            SCOPE_DESIGN,
            "TechnicalDesign",
            "Invoice export design",
            vec![],
        ),
        (
            "/components/export",
            "Component",
            "Invoice CSV component",
            vec![],
        ),
        (
            "/specifications/a",
            "Specification",
            "Name invoice exports",
            vec![
                "designs=/technical-design/export",
                "affected=/components/export",
            ],
        ),
        (
            "/specifications/b",
            "Specification",
            "Serialize invoice exports",
            vec!["designs=/technical-design/export"],
        ),
    ] {
        let mut args = vec!["add", id, "--type", kind, "--title", title];
        for reference in refs {
            args.extend(["--ref", reference]);
        }
        fixture.okf(SCOPE_PRODUCT, &args);
    }
    for (plan, record, specifications) in [
        (
            SCOPE_PLAN,
            INVOICE,
            "[okf://invoice.product/specifications/a, okf://invoice.product/specifications/b, okf://invoice.product/specifications/a]",
        ),
        (
            SCOPE_PLAN,
            "/increments/export",
            "[okf://invoice.product/specifications/a]",
        ),
        (
            SCOPE_PLAN,
            "/increments/export/tasks/EXPORT-1-contract",
            "[okf://invoice.product/specifications/a]",
        ),
        (
            "archive.planning",
            ARCHIVE,
            "[okf://invoice.product/specifications/a]",
        ),
    ] {
        fixture.okf(
            plan,
            &[
                "edit",
                record,
                "--set-yaml",
                &format!("specifications={specifications}"),
            ],
        );
    }
    fixture
}

fn scope_command(fixture: &Fixture, options: &[&str]) -> Command {
    let mut command = fixture.command(CENTIMANE);
    command.args(["plan", "scope"]).args(options);
    command
}

fn scope_flags(fixture: &Fixture, plan: &str, direction: &str, root: &str, json: bool) -> Command {
    let mut command = scope_command(
        fixture,
        &[
            "--bundle-id",
            plan,
            "--root",
            root,
            "--direction",
            direction,
        ],
    );
    if json {
        command.arg("--json");
    }
    command
}

fn scope_parity(
    fixture: &Fixture,
    plan: &str,
    direction: &str,
    flag_root: &str,
    root: Value,
) -> (Value, String) {
    let request = json!({
        "operation": "attributed-scope",
        "scope": [{"bundle":plan}],
        "input": {"direction": direction, "root": root}
    });
    let bytes = serde_json::to_vec(&request).unwrap();
    fs::write(fixture.cwd.join("scope.json"), &bytes).unwrap();
    let result = report(
        scope_flags(fixture, plan, direction, flag_root, true)
            .output()
            .unwrap(),
    );
    assert_eq!(
        result,
        report(
            scope_command(fixture, &["--request", "scope.json", "--json"])
                .output()
                .unwrap()
        ),
    );
    assert_eq!(
        result,
        report(with_stdin(
            scope_command(fixture, &["--request", "-", "--json"]),
            &bytes
        )),
    );
    let text = delivered(
        scope_flags(fixture, plan, direction, flag_root, false)
            .output()
            .unwrap(),
    );
    assert_eq!(
        text,
        delivered(
            scope_command(fixture, &["--request", "scope.json"])
                .output()
                .unwrap()
        ),
    );
    assert_eq!(
        text,
        delivered(with_stdin(
            scope_command(fixture, &["--request", "-"]),
            &bytes
        )),
    );
    (result, text)
}

fn scope_id(bundle: &str, id: &str) -> Value {
    json!({"bundle":bundle, "id":id})
}

fn scope_edge(from: &Value, kind: &str, to: &Value) -> Value {
    json!({"from":from, "kind":kind, "to":to})
}

#[test]
fn scope_attributes_distinct_paths_after_a_move_and_selects_only_one_plan() {
    let fixture = scope_fixture();
    let moved = "/increments/export/tasks/EXPORT-2-moved";
    fixture.okf(SCOPE_PLAN, &["mv", INVOICE, moved]);
    let item = scope_id(SCOPE_PLAN, moved);
    let increment = scope_id(SCOPE_PLAN, "/increments/export");
    let other = scope_id(SCOPE_PLAN, "/increments/export/tasks/EXPORT-1-contract");
    let spec_a = scope_id(SCOPE_PRODUCT, "/specifications/a");
    let spec_b = scope_id(SCOPE_PRODUCT, "/specifications/b");
    let design = scope_id(SCOPE_PRODUCT, SCOPE_DESIGN);
    let component = scope_id(SCOPE_PRODUCT, "/components/export");
    let to_a = scope_edge(&item, "contributes-to", &spec_a);
    let to_b = scope_edge(&item, "contributes-to", &spec_b);
    let change_a = scope_edge(&spec_a, "changes", &design);
    let change_b = scope_edge(&spec_b, "changes", &design);
    let (forward, text) = scope_parity(
        &fixture,
        SCOPE_PLAN,
        "work-item-to-product",
        "EXPORT-2",
        json!({"bundle":SCOPE_PLAN, "planning_id":"EXPORT-2"}),
    );
    assert_eq!(forward["scope"]["complete"], true);
    assert_eq!(forward["result"]["selection"]["record"], item);
    assert_eq!(
        forward["result"]["paths"],
        json!([
            {"specification":spec_a, "edges":[to_a, scope_edge(&spec_a, "affects", &component)]},
            {"specification":spec_a, "edges":[to_a, change_a]},
            {"specification":spec_b, "edges":[to_b, change_b]},
        ]),
    );
    assert!(text.contains(moved));
    assert!(
        text.contains(
            "invoice.product:/specifications/a affects invoice.product:/components/export"
        )
    );
    assert!(text.contains(
        "invoice.product:/specifications/b changes invoice.product:/technical-design/export"
    ));
    assert!(!text.contains("archive.planning"));
    let exact = report(
        scope_flags(&fixture, SCOPE_PLAN, "work-item-to-product", moved, true)
            .output()
            .unwrap(),
    );
    assert_eq!(exact["result"]["paths"], forward["result"]["paths"]);
    let old = report(
        scope_flags(&fixture, SCOPE_PLAN, "work-item-to-product", INVOICE, true)
            .output()
            .unwrap(),
    );
    assert_eq!(old["result"]["selection"]["status"], "not-found");
    assert_eq!(old["result"]["paths"], json!([]));

    let (reverse, text) = scope_parity(
        &fixture,
        SCOPE_PLAN,
        "design-to-planning",
        SCOPE_DESIGN_LOCATOR,
        design.clone(),
    );
    assert_eq!(reverse["scope"], forward["scope"]);
    assert_eq!(reverse["result"]["root"], design);
    assert_eq!(
        reverse["result"]["paths"],
        json!([
            {"specification":spec_a, "edges":[change_a, scope_edge(&increment, "selects", &spec_a)], "planning_record_type":"Increment", "planning_id":"EXPORT"},
            {"specification":spec_a, "edges":[change_a, scope_edge(&other, "contributes-to", &spec_a)], "planning_record_type":"WorkItem", "planning_id":"EXPORT-1"},
            {"specification":spec_a, "edges":[change_a, to_a], "planning_record_type":"WorkItem", "planning_id":"EXPORT-2"},
            {"specification":spec_b, "edges":[change_b, to_b], "planning_record_type":"WorkItem", "planning_id":"EXPORT-2"},
        ]),
    );
    assert!(text.contains("to Increment EXPORT"));
    assert!(text.contains("to WorkItem EXPORT-2"));
    assert!(!text.contains("/components/export"));
    let archive = report(
        scope_flags(
            &fixture,
            "archive.planning",
            "design-to-planning",
            SCOPE_DESIGN_LOCATOR,
            true,
        )
        .output()
        .unwrap(),
    );
    assert_eq!(
        archive["result"]["paths"],
        json!([{"specification":spec_a,
            "edges":[change_a, scope_edge(&scope_id("archive.planning", ARCHIVE), "contributes-to", &spec_a)],
            "planning_record_type":"WorkItem", "planning_id":"EXPORT-2"}]),
    );

    let product_only = fixture.ndjson(
        SCOPE_PRODUCT,
        &[
            "graph",
            "--root",
            SCOPE_DESIGN,
            "--direction",
            "incoming",
            "--depth",
            "2",
            "--kind",
            "changes",
            "--kind",
            "contributes-to",
            "--kind",
            "selects",
            "--json",
        ],
    );
    let edges: Vec<_> = product_only
        .iter()
        .filter(|row| row["kind"] == "bundle-edge")
        .collect();
    assert_eq!(edges.len(), 2);
    assert!(
        edges
            .iter()
            .all(|edge| edge["source"]["bundle"] == SCOPE_PRODUCT
                && edge["target"]["bundle"] == SCOPE_PRODUCT)
    );
}

#[test]
fn scope_keeps_reverse_paths_for_a_work_item_without_a_planning_id() {
    let fixture = scope_fixture();
    fixture.okf(SCOPE_PLAN, &["edit", INVOICE, "--unset", "planning_id"]);
    let work_item = scope_id(SCOPE_PLAN, INVOICE);
    let design = scope_id(SCOPE_PRODUCT, SCOPE_DESIGN);
    let (report, text) = scope_parity(
        &fixture,
        SCOPE_PLAN,
        "design-to-planning",
        SCOPE_DESIGN_LOCATOR,
        design.clone(),
    );
    assert_eq!(report["scope"]["complete"], false);
    let paths = report["result"]["paths"].as_array().unwrap();
    assert_eq!(paths.len(), 4);
    let expected = ["/specifications/a", "/specifications/b"].map(|id| {
        let specification = scope_id(SCOPE_PRODUCT, id);
        json!({
            "specification": specification,
            "edges": [
                scope_edge(&specification, "changes", &design),
                scope_edge(&work_item, "contributes-to", &specification)
            ],
            "planning_record_type": "WorkItem"
        })
    });
    let attributed = paths
        .iter()
        .filter(|path| path["edges"][1]["from"] == work_item)
        .collect::<Vec<_>>();
    assert_eq!(attributed, expected.iter().collect::<Vec<_>>());
    assert_eq!(
        report["result"]["findings"],
        json!([{
            "code": "invalid-planning-field",
            "record": work_item,
            "field": "planning_id",
            "reason": "The contributing record has no usable Planning ID."
        }])
    );
    assert!(text.contains("Examination: incomplete"));
    assert!(text.contains(&format!("to WorkItem {SCOPE_PLAN}:{INVOICE}")));
    assert!(text.contains("The contributing record has no usable Planning ID."));
}

#[test]
fn scope_reports_missing_sources_and_preserves_independent_paths_in_both_formats() {
    let fixture = scope_fixture();
    fixture.okf(
        SCOPE_PLAN,
        &[
            "edit",
            INVOICE,
            "--add",
            "specifications=okf://offline.product/specifications/unavailable",
        ],
    );
    fs::remove_file(fixture.cwd.join("product/technical-design/export.md")).unwrap();

    let (forward, text) = scope_parity(
        &fixture,
        SCOPE_PLAN,
        "work-item-to-product",
        "EXPORT-2",
        json!({"bundle":SCOPE_PLAN, "planning_id":"EXPORT-2"}),
    );
    assert_eq!(forward["scope"]["complete"], false);
    assert_eq!(
        forward["scope"]["unavailable"][0]["bundle"],
        "offline.product"
    );
    let paths = forward["result"]["paths"].as_array().unwrap();
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0]["edges"][1]["kind"], "affects");
    let findings = forward["result"]["findings"].as_array().unwrap();
    assert_eq!(
        findings
            .iter()
            .filter(|finding| finding["edge"]["to"]["id"] == SCOPE_DESIGN
                && finding["reason"]
                    .as_str()
                    .unwrap()
                    .contains("missing-target"))
            .count(),
        2,
    );
    assert!(text.contains("Examination: incomplete"));
    assert!(text.contains("Unavailable offline.product"));
    assert!(text.contains("missing-target"));
    assert!(text.contains("affects invoice.product:/components/export"));

    let (reverse, text) = scope_parity(
        &fixture,
        SCOPE_PLAN,
        "design-to-planning",
        SCOPE_DESIGN_LOCATOR,
        scope_id(SCOPE_PRODUCT, SCOPE_DESIGN),
    );
    assert_eq!(reverse["scope"]["complete"], false);
    assert_eq!(reverse["result"]["paths"], json!([]));
    assert!(text.contains("Examination: incomplete"));
    assert!(text.contains("changes invoice.product:/technical-design/export"));

    fixture.okf(SCOPE_PLAN, &["edit", INVOICE, "--unset", "specifications"]);
    let empty = report(
        scope_flags(
            &fixture,
            SCOPE_PLAN,
            "work-item-to-product",
            "EXPORT-2",
            true,
        )
        .output()
        .unwrap(),
    );
    assert_eq!(empty["scope"]["complete"], true);
    assert_eq!(empty["scope"]["requested"], json!([{"bundle":SCOPE_PLAN}]));
    assert_eq!(empty["result"]["paths"], json!([]));
    let filtered = report(
        scope_flags(
            &fixture,
            SCOPE_PLAN,
            "design-to-planning",
            "okf://offline.product/technical-design/export",
            true,
        )
        .output()
        .unwrap(),
    );
    assert_eq!(filtered["scope"]["complete"], true);
    assert_eq!(filtered["result"]["paths"], json!([]));
    assert_eq!(
        filtered["scope"]["requested"],
        json!([{"bundle":SCOPE_PLAN}, {"bundle":SCOPE_PRODUCT}])
    );
}

#[test]
fn scope_withholds_paths_from_an_incoherent_product_bundle() {
    let fixture = scope_fixture();
    let result = report(fixture.interpose(
        &mut scope_flags(
            &fixture,
            SCOPE_PLAN,
            "work-item-to-product",
            "EXPORT-2",
            true,
        ),
        r#"
case " $* " in
  *" links /specifications/a "*)
    printf '\nChanged while acquiring relationships.\n' >> product/specifications/a.md ;;
esac
"#,
    ));
    assert_eq!(result["result"]["selection"]["status"], "resolved");
    assert_eq!(result["result"]["paths"], json!([]));
    assert_eq!(result["scope"]["complete"], false);
    assert_eq!(
        result["scope"]["examined"],
        json!([{"bundle":SCOPE_PLAN, "working_tree":true}])
    );
    assert_eq!(result["scope"]["unavailable"][0]["bundle"], SCOPE_PRODUCT);
    assert!(
        result["scope"]["unavailable"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("baseline changed")
    );
}

#[test]
fn scope_help_and_usage_and_execution_failures_follow_the_cli_contract() {
    let fixture = Fixture::new();
    let empty_context = fixture.root.path().join("outside");
    fs::create_dir(&empty_context).unwrap();
    for (args, expected) in [
        (
            vec!["plan", "--help"],
            "scope         Trace attributed relationships",
        ),
        (
            vec!["plan", "scope", "--help"],
            "Usage: centimane plan scope",
        ),
    ] {
        let output = fixture
            .command(CENTIMANE)
            .args(args)
            .current_dir(&empty_context)
            .env("PATH", "")
            .output()
            .unwrap();
        assert!(delivered(output).contains(expected));
    }
    let valid = [
        "--bundle-id",
        SCOPE_PLAN,
        "--direction",
        "work-item-to-product",
        "--root",
        "EXPORT-2",
    ];
    for invalid in [
        vec!["--bundle-id", SCOPE_PLAN, "--request", "-"],
        vec!["--direction", "work-item-to-product", "--request", "-"],
        vec!["--root", "EXPORT-2", "--request", "-"],
        vec!["--bundle-id", SCOPE_PLAN, "--root", "EXPORT-2"],
        vec![
            "--bundle-id",
            SCOPE_PLAN,
            "--direction",
            "design-to-planning",
            "--root",
            SCOPE_DESIGN,
        ],
        valid
            .into_iter()
            .chain(["--direction", "design-to-planning"])
            .collect(),
    ] {
        let rejected = scope_command(&fixture, &invalid).output().unwrap();
        assert_status(&rejected, 2);
        assert!(rejected.stdout.is_empty());
        assert!(!rejected.stderr.is_empty());
    }
    for invalid in [
        r#"{"operation":"context","scope":[{"bundle":"invoice.planning"}],"input":{"record":{"bundle":"invoice.planning","planning_id":"EXPORT-2"}}}"#,
        r#"{"operation":"attributed-scope","scope":[{"bundle":"invoice.planning"},{"bundle":"invoice.product"}],"input":{"direction":"design-to-planning","root":{"bundle":"invoice.product","id":"/technical-design/export"}}}"#,
        r#"{"operation":"attributed-scope","scope":[{"bundle":"invoice.planning"}],"input":{"direction":"design-to-planning","root":{"bundle":"invoice.product","id":"relative/path"}}}"#,
        r#"{"operation":"attributed-scope","scope":[{"bundle":"invoice.planning"}],"input":{"direction":"design-to-planning","root":{"bundle":"invoice.product","id":"/one","id":"/two"}}}"#,
    ] {
        let rejected = with_stdin(
            scope_command(&fixture, &["--request", "-", "--json"]),
            invalid.as_bytes(),
        );
        assert_status(&rejected, 2);
        assert!(rejected.stdout.is_empty());
        assert!(!rejected.stderr.is_empty());
    }
    let failed = scope_command(&fixture, &valid)
        .env("PATH", "")
        .output()
        .unwrap();
    assert_status(&failed, 1);
    assert!(failed.stdout.is_empty());
    assert!(!failed.stderr.is_empty());
}

#[test]
fn scope_follows_only_each_ontology_rules_exact_target_types_and_bundles() {
    let fixture = scope_fixture();
    let product_schema = fixture.cwd.join("product/ontology.yaml");
    let plan_schema = fixture.cwd.join("invoice/ontology.yaml");
    fs::write(
        fixture.cwd.join("shared/ontology.yaml"),
        r#"okf_ontology: '0.1'
concepts:
  ExportSpecification:
    references:
      designs:
        target: ExportDesign
        cardinality: 0..n
    relationships:
      design_change:
        reference: designs
        kind: changes
        inverse: changed-by
  ExportDesign: {}
"#,
    )
    .unwrap();
    let alias_product = "shared.formats";
    let alias_spec = "/specifications/alias";
    let alias_design = "/technical-design/alias";
    let alias_root = "okf://shared.formats/technical-design/alias";
    fixture.okf(
        alias_product,
        &[
            "add",
            alias_design,
            "--type",
            "ExportDesign",
            "--title",
            "Export design alias",
        ],
    );
    fixture.okf(
        alias_product,
        &[
            "add",
            alias_spec,
            "--type",
            "ExportSpecification",
            "--title",
            "Export specification alias",
            "--ref",
            "designs=/technical-design/alias",
        ],
    );
    let base_specifications = "specifications=[okf://invoice.product/specifications/a, okf://invoice.product/specifications/b]";
    fixture.okf(
        SCOPE_PLAN,
        &[
            "edit",
            INVOICE,
            "--set-yaml",
            "specifications=[okf://invoice.product/specifications/a, okf://invoice.product/specifications/b, okf://shared.formats/specifications/alias]",
        ],
    );

    let no_alias_read = r#"
case " $* " in
  *" --bundle-id shared.formats "* | *" --bundle-id=shared.formats "*)
    printf 'Unexpected read of shared.formats\n' >&2
    touch unexpected-alias-read ;;
esac
"#;
    let forward = || {
        scope_flags(
            &fixture,
            SCOPE_PLAN,
            "work-item-to-product",
            "EXPORT-2",
            true,
        )
    };
    let reverse = || scope_flags(&fixture, SCOPE_PLAN, "design-to-planning", alias_root, true);
    let denied = report(fixture.interpose(&mut forward(), no_alias_read));
    assert_eq!(denied["result"]["paths"].as_array().unwrap().len(), 3);
    assert_eq!(denied["scope"]["complete"], false);
    assert_eq!(
        denied["result"]["findings"][0]["edge"]["to"],
        scope_id(alias_product, alias_spec)
    );
    assert!(!fixture.cwd.join("unexpected-alias-read").exists());

    let ontology = fs::read_to_string(&plan_schema).unwrap().replace(
        "- invoice.product:Specification",
        "- invoice.product:Specification\n        - shared.formats:ExportSpecification",
    );
    fs::write(plan_schema, ontology).unwrap();
    let allowed = report(forward().output().unwrap());
    assert_eq!(allowed["scope"]["complete"], true, "{allowed}");
    assert_eq!(allowed["result"]["paths"].as_array().unwrap().len(), 4);
    assert!(allowed["result"]["paths"].as_array().unwrap().iter().any(
        |path| path["specification"] == scope_id(alias_product, alias_spec)
            && path["edges"][1]["to"] == scope_id(alias_product, alias_design)
    ));

    fixture.okf(
        SCOPE_PLAN,
        &["edit", INVOICE, "--set-yaml", base_specifications],
    );
    fixture.okf(
        SCOPE_PRODUCT,
        &[
            "edit",
            "/specifications/a",
            "--add",
            "designs=okf://shared.formats/technical-design/alias",
        ],
    );
    let denied = report(fixture.interpose(&mut forward(), no_alias_read));
    assert_eq!(denied["scope"]["complete"], false);
    assert_eq!(denied["result"]["paths"].as_array().unwrap().len(), 3);
    assert_eq!(
        denied["result"]["findings"][0]["edge"]["to"],
        scope_id(alias_product, alias_design)
    );
    let denied = report(fixture.interpose(&mut reverse(), no_alias_read));
    assert_eq!(denied["scope"]["complete"], false);
    assert_eq!(denied["result"]["paths"], json!([]));
    assert!(!fixture.cwd.join("unexpected-alias-read").exists());

    let ontology = fs::read_to_string(&product_schema).unwrap().replace(
        "        target: TechnicalDesign\n        cardinality: 0..n",
        "        target:\n        - TechnicalDesign\n        - shared.formats:ExportDesign\n        cardinality: 0..n",
    );
    fs::write(product_schema, ontology).unwrap();
    let allowed = report(forward().output().unwrap());
    assert_eq!(allowed["scope"]["complete"], true, "{allowed}");
    assert_eq!(allowed["result"]["paths"].as_array().unwrap().len(), 4);
    let allowed = report(reverse().output().unwrap());
    assert_eq!(allowed["scope"]["complete"], true, "{allowed}");
    let paths = allowed["result"]["paths"].as_array().unwrap();
    assert_eq!(paths.len(), 3);
    assert!(
        paths
            .iter()
            .all(|path| path["edges"][0]["to"] == scope_id(alias_product, alias_design))
    );
}

#[test]
fn scope_reports_each_untyped_product_endpoint_once() {
    let fixture = scope_fixture();
    // Both Specifications reach these endpoints, so each one is typed more than once.
    for file in ["technical-design/export.md", "components/export.md"] {
        let path = fixture.cwd.join("product").join(file);
        let text = fs::read_to_string(&path).unwrap();
        let untyped: String = text
            .lines()
            .filter(|line| !line.starts_with("type:"))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_ne!(untyped, text, "{file} declared a type");
        fs::write(path, untyped).unwrap();
    }

    let output = scope_flags(
        &fixture,
        SCOPE_PLAN,
        "work-item-to-product",
        "EXPORT-2",
        true,
    )
    .output()
    .unwrap();
    let forward: Value = serde_json::from_slice(&output.stdout).unwrap();
    let untyped: Vec<String> = forward["result"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| {
            finding["code"] == "unverified-record"
                && finding.to_string().contains("no verified type")
        })
        .map(Value::to_string)
        .collect();
    assert_eq!(untyped.len(), 2, "{forward}");
    assert_ne!(untyped[0], untyped[1], "{forward}");
}
