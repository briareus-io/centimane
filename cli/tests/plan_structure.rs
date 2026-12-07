#![cfg(unix)]

mod common;
#[expect(
    dead_code,
    reason = "each test crate uses a subset of the plan fixtures"
)]
mod plan_support;

use common::*;
use plan_support::available::*;
use plan_support::structure::*;
use plan_support::*;
use serde_json::{Value, json};
use std::fs;

#[test]
fn structure_preserves_ordered_cycles_and_coverage_through_public_inputs() {
    let fixture = structure_fixture();
    let request = structure_request("EXPORT");
    let valid = structure_request_report(&fixture, &request);
    assert_eq!(valid["scope"]["complete"], true);
    assert_eq!(valid["result"]["cycles"], json!([]));
    assert_eq!(valid["result"]["waves"][0]["owner"], selector(EXPORT_API));

    set_availability_record(&fixture, MOVED, "depends_on", "[/increments/export]");
    let nested = structure_request_report(&fixture, &request);
    assert_eq!(
        nested["result"]["cycles"][0]["path"],
        json!([
            structure_edge(MOVED, "depends-on", EXPORT_ROOT),
            structure_edge(EXPORT_ROOT, "needs-member-outcome", EXPORT_API),
            structure_edge(EXPORT_API, "needs-member-outcome", MOVED),
        ])
    );

    let expected = cross_increment_cycle(&fixture);
    set_availability_record(&fixture, SIBLING, "depends_on", &format!("[{MISSING}]"));
    let request_bytes = serde_json::to_vec(&request).unwrap();
    fs::write(fixture.cwd.join("structure.json"), &request_bytes).unwrap();
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "--", "invoice", "okf-catalog.yaml", "structure.json"]);
    let initial_index = fs::read(fixture.cwd.join(".git/index")).unwrap();
    let initial_status = fixture.git(&["status", "--porcelain", "--untracked-files=all"]);
    let flags = ["--bundle-id", AVAILABLE_BUNDLE, "--increment", "EXPORT"];
    let from_flags = report(
        structure_command(&fixture, &flags)
            .arg("--json")
            .output()
            .unwrap(),
    );
    assert_eq!(from_flags, structure_request_report(&fixture, &request));
    assert_eq!(
        from_flags,
        report(
            structure_command(&fixture, &["--request", "structure.json", "--json"])
                .output()
                .unwrap()
        )
    );
    let view = delivered(structure_command(&fixture, &flags).output().unwrap());
    assert_eq!(
        view,
        delivered(with_stdin(
            structure_command(&fixture, &["--request", "-"]),
            &request_bytes
        ))
    );
    assert_eq!(
        view,
        delivered(
            structure_command(&fixture, &["--request", "structure.json"])
                .output()
                .unwrap()
        )
    );
    assert_eq!(from_flags["scope"]["complete"], false);
    assert_eq!(from_flags["result"]["cycles"].as_array().unwrap().len(), 1);
    assert_eq!(from_flags["result"]["cycles"][0]["kind"], "execution");
    assert_eq!(from_flags["result"]["cycles"][0]["path"], expected);
    assert_eq!(
        from_flags["result"]["cycles"][0]["records"][0],
        json!({"record": selector(MOVED), "planning_id": "EXPORT-2"})
    );
    assert_eq!(
        from_flags["result"]["cycles"][0]["assumptions"][0]["recorded_state"],
        "Cancelled"
    );
    assert_eq!(
        from_flags["result"]["cycles"][0]["assumptions"][0]["membership"],
        structure_edge(POST, "part-of", SETTLEMENT)
    );
    assert_eq!(
        from_flags["result"]["findings"][0]["edge"],
        structure_edge(SIBLING, "depends-on", MISSING)
    );
    assert_eq!(
        from_flags["result"]["waves"][0]["owner"],
        selector(EXPORT_API)
    );
    assert_eq!(
        from_flags["result"]["waves"][0]["work_items"][0]["record"],
        selector(MOVED)
    );
    assert_eq!(
        from_flags["result"]["waves"][1]["owner"],
        selector(SETTLEMENT)
    );
    assert_eq!(
        from_flags["result"]["waves"][0]["wave"],
        from_flags["result"]["waves"][1]["wave"]
    );

    let mut previous = 0;
    for edge in expected.as_array().unwrap() {
        let id = |side: &str| {
            format!(
                "okf://{}{}",
                AVAILABLE_BUNDLE,
                edge[side]["id"].as_str().unwrap()
            )
        };
        let line = format!(
            "{} {} {}",
            id("from"),
            edge["kind"].as_str().unwrap(),
            id("to")
        );
        let position = view
            .find(&line)
            .unwrap_or_else(|| panic!("missing {line} in {view}"));
        assert!(position > previous);
        previous = position;
    }
    for evidence in ["scope incomplete", "Cancelled", "Wave 1", MISSING] {
        assert!(view.contains(evidence), "missing {evidence} in {view}");
    }
    assert_eq!(
        initial_status,
        fixture.git(&["status", "--porcelain", "--untracked-files=all"])
    );
    assert_eq!(
        initial_index,
        fs::read(fixture.cwd.join(".git/index")).unwrap()
    );
}

#[test]
fn structure_distinguishes_containment_and_execution_cycle_edges() {
    let fixture = structure_fixture();
    set_availability_record(&fixture, EXPORT_ROOT, "parent", EXPORT_API);
    let result = structure_request_report(&fixture, &structure_request("EXPORT"));
    let cycles = result["result"]["cycles"].as_array().unwrap();
    assert_eq!(result["scope"]["complete"], true);
    assert_eq!(cycles.len(), 2);
    assert_eq!(cycles[0]["kind"], "containment");
    assert_eq!(
        cycles[0]["path"],
        json!([
            structure_edge(EXPORT_ROOT, "part-of", EXPORT_API),
            structure_edge(EXPORT_API, "part-of", EXPORT_ROOT),
        ])
    );
    assert_eq!(cycles[1]["kind"], "execution");
    assert_eq!(
        cycles[1]["path"],
        json!([
            structure_edge(EXPORT_ROOT, "needs-member-outcome", EXPORT_API),
            structure_edge(EXPORT_API, "needs-member-outcome", EXPORT_ROOT),
        ])
    );
}

#[test]
fn structure_keeps_pair_id_resolution_separate_from_closure_and_missing_edges() {
    let fixture = structure_fixture();
    let expected = cross_increment_cycle(&fixture);
    let mut request = structure_request(EXPORT_ROOT);
    request["input"]["pairs"] = json!([
        write_pair("EXPORT-2", "SETTLEMENT-1"),
        write_pair("EXPORT-3", "EXPORT-99"),
        write_pair(MOVED, READ_ONLY),
    ]);
    let complete = structure_request_report(&fixture, &request);
    assert_eq!(complete["scope"]["complete"], true);
    assert_eq!(
        complete["result"]["overlaps"][0]["left"]["record"],
        selector(MOVED)
    );
    assert_eq!(
        complete["result"]["overlaps"][0]["left"]["write_scope"]["resources"],
        json!(["./src/export/", "queue"])
    );
    assert_eq!(
        complete["result"]["overlaps"][1]["right"]["status"],
        "not-found"
    );
    assert!(
        complete["result"]["overlaps"][1]["right"]
            .get("write_scope")
            .is_none()
    );

    let partial_search = r#"
case " $* " in
    *" search "*)
        "$CENTIMANE_TEST_NATIVE_OKF" "$@" | sed 's/"scan_complete":true/"scan_complete":false/'
        exit 0
        ;;
esac
"#;
    let stdin_path = fixture.cwd.join("structure.json");
    let run_partial = || {
        report(fixture.interpose(
            &mut structure_command(&fixture, &["--request", "structure.json", "--json"]),
            partial_search,
        ))
    };
    fs::write(&stdin_path, serde_json::to_vec(&request).unwrap()).unwrap();
    let partial = run_partial();
    assert_eq!(partial["scope"]["complete"], false);
    let pairs = &partial["result"]["overlaps"];
    assert_eq!(pairs[1]["left"]["status"], "unresolved");
    assert!(pairs[1]["left"].get("write_scope").is_none());
    assert_eq!(pairs[1]["left"]["matches"], json!([selector(SIBLING)]));
    assert_eq!(pairs[1]["right"]["status"], "unresolved");
    assert!(pairs[1]["right"].get("matches").is_none());
    assert_eq!(pairs[2]["status"], "no-declared-overlap");
    assert_eq!(partial["result"]["cycles"][0]["path"], expected);

    let duplicate = "/increments/release/tasks/EXPORT-2-copy";
    structure_add(&fixture, "/increments/release", "Increment", "RELEASE", &[]);
    structure_add(
        &fixture,
        duplicate,
        "WorkItem",
        "EXPORT-2",
        &["--set", "parent=/increments/release"],
    );
    for candidate in [structure_request_report(&fixture, &request), run_partial()] {
        assert_eq!(
            candidate["result"]["selection"]["record"],
            selector(EXPORT_ROOT)
        );
        assert_eq!(candidate["result"]["cycles"][0]["path"], expected);
        let matches = json!([selector(MOVED), selector(duplicate)]);
        assert_eq!(
            candidate["result"]["collisions"][0]["planning_id"],
            "EXPORT-2"
        );
        assert_eq!(candidate["result"]["collisions"][0]["records"], matches);
        assert_eq!(
            candidate["result"]["overlaps"][0]["left"]["status"],
            "ambiguous"
        );
        assert_eq!(
            candidate["result"]["overlaps"][0]["left"]["matches"],
            matches
        );
        assert_eq!(
            candidate["result"]["overlaps"][2]["status"],
            "no-declared-overlap"
        );
    }
}

#[test]
fn structure_compares_declared_resources_using_attributed_classifications() {
    let fixture = structure_fixture();
    let mut request = structure_request("EXPORT");
    request["scope"]
        .as_array_mut()
        .unwrap()
        .push(json!({"repository": "."}));
    request["input"]["pairs"] = json!([
        write_pair("EXPORT-2", "SETTLEMENT-1"),
        write_pair("EXPORT-2", "EXPORT-3"),
        write_pair("EXPORT-2", "EXPORT-1"),
        write_pair("EXPORT-2", "EXPORT-5"),
        write_pair("EXPORT-1", "EXPORT-5"),
    ]);
    request["input"]["resource_kinds"] = json!([
        resource_kind("./src/export/", "directory", "assignment#new-directory"),
        resource_kind("src/export/serialize.rs", "file", "assignment#serializer"),
        resource_kind("src/exporter.rs", "file", "assignment#sibling"),
        resource_kind("queue", "shared", "assignment#queue"),
    ]);
    let full = structure_request_report(&fixture, &request);
    assert_eq!(full["scope"]["complete"], true);
    let pairs = &full["result"]["overlaps"];
    assert_eq!(pairs[0]["status"], "possible-overlap");
    assert_eq!(pairs[0]["right"]["record"], selector(POST));
    let matches = &pairs[0]["matches"];
    assert_eq!(matches[0]["kind"], "directory-containment");
    assert_eq!(
        matches[0]["directory_evidence"][0]["evidence"],
        "assignment#new-directory"
    );
    assert_eq!(
        matches[0]["descendant_evidence"][0]["evidence"],
        "assignment#serializer"
    );
    assert_eq!(matches[1]["kind"], "equal-resource");
    assert_eq!(pairs[1]["status"], "no-declared-overlap");
    assert_eq!(
        pairs[1]["right"]["write_scope"],
        json!({"status": "declared", "resources": ["src/exporter.rs"]})
    );
    assert!(
        pairs[1]["reason"]
            .as_str()
            .unwrap()
            .contains("compared declarations")
    );
    assert_eq!(pairs[2]["status"], "unknown");
    assert_eq!(pairs[2]["unknowns"][0]["code"], "unassessed-write-scope");
    assert_eq!(pairs[2]["right"]["write_scope"]["status"], "omitted");
    assert!(pairs[2]["right"]["write_scope"].get("resources").is_none());
    assert_eq!(pairs[3]["status"], "no-declared-overlap");
    assert_eq!(
        pairs[3]["right"]["write_scope"],
        json!({"status": "declared", "resources": []})
    );
    assert!(
        pairs[3]["reason"]
            .as_str()
            .unwrap()
            .contains("explicitly declares no writes")
    );
    assert_eq!(pairs[4]["status"], "no-declared-overlap");
    assert_eq!(pairs[4]["left"]["write_scope"]["status"], "omitted");
    let text = delivered(with_stdin(
        structure_command(&fixture, &["--request", "-"]),
        &serde_json::to_vec(&request).unwrap(),
    ));
    for value in [
        "possible-overlap",
        "no-declared-overlap",
        "unknown",
        "directory-containment",
        "assignment#serializer",
        "assignment#new-directory",
        "equal-resource",
        "unassessed-write-scope",
        "Start and compatibility decisions require applicable outcomes and current execution evidence.",
        "Declared writes [\"src/exporter.rs\"]",
        "Declared writes []",
        "Write scope omitted",
        "explicitly declares no writes",
        "compared declarations",
    ] {
        assert!(text.contains(value), "missing {value} in {text}");
    }

    request["input"]["resource_kinds"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    let mixed = structure_request_report(&fixture, &request);
    let overlap = &mixed["result"]["overlaps"][0];
    assert_eq!(overlap["status"], "possible-overlap");
    assert_eq!(overlap["matches"][0]["kind"], "equal-resource");
    assert_eq!(overlap["unknowns"][0]["code"], "unresolved-containment");
    set_availability_record(
        &fixture,
        POST,
        "write_resources",
        "[src/export/serialize.rs]",
    );
    assert_eq!(
        structure_request_report(&fixture, &request)["result"]["overlaps"][0]["status"],
        "unknown"
    );

    request["input"]["resource_kinds"]
        .as_array_mut()
        .unwrap()
        .extend([
            resource_kind("./src/export/", "directory", "assignment#dir"),
            resource_kind("./src/export/", "file", "assignment#file"),
        ]);
    let contradictory = structure_request_report(&fixture, &request);
    let overlap = &contradictory["result"]["overlaps"][0];
    assert_eq!(overlap["status"], "unknown");
    assert_eq!(
        overlap["unknowns"][0]["directory_evidence"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    set_availability_record(&fixture, MOVED, "write_resources", "['.']");
    request["input"]["resource_kinds"]
        .as_array_mut()
        .unwrap()
        .push(resource_kind(".", "directory", "assignment#root"));
    let root = structure_request_report(&fixture, &request);
    assert_eq!(root["result"]["overlaps"][0]["status"], "possible-overlap");
    assert_eq!(
        root["result"]["overlaps"][0]["matches"][0]["directory"],
        "."
    );

    request["input"]["resource_kinds"] = json!([
        resource_kind(".", "file", "assignment#non-directory"),
        resource_kind("src/export/serialize.rs", "file", "assignment#serializer"),
    ]);
    let excluded = structure_request_report(&fixture, &request);
    let excluded_pair = &excluded["result"]["overlaps"][0];
    assert_eq!(excluded_pair["status"], "no-declared-overlap");
    assert_eq!(
        excluded_pair["exclusions"][0]["kind"],
        "file-ancestor-exclusion"
    );
    assert_eq!(
        excluded_pair["exclusions"][0]["directory_evidence"][0]["evidence"],
        "assignment#non-directory"
    );
    let excluded_text = delivered(with_stdin(
        structure_command(&fixture, &["--request", "-"]),
        &serde_json::to_vec(&request).unwrap(),
    ));
    assert!(excluded_text.contains("file-ancestor-exclusion"));
    assert!(excluded_text.contains(". as file · assignment#non-directory"));

    set_availability_record(&fixture, POST, "write_resources", "false");
    let unusable = structure_request_report(&fixture, &request);
    assert_eq!(unusable["scope"]["complete"], false);
    assert_eq!(
        unusable["result"]["overlaps"][0]["right"]["write_scope"]["status"],
        "unavailable"
    );
    assert!(
        unusable["result"]["overlaps"][0]["right"]["write_scope"]
            .get("resources")
            .is_none()
    );
    let unusable_text = delivered(with_stdin(
        structure_command(&fixture, &["--request", "-"]),
        &serde_json::to_vec(&request).unwrap(),
    ));
    assert!(unusable_text.contains("scope incomplete"));
    assert!(unusable_text.contains("Write scope unavailable"));
    assert!(unusable_text.contains("invalid-planning-field"));
}

#[test]
fn structure_distinguishes_path_aliases_from_shared_names_and_kind_gaps() {
    let fixture = structure_fixture();
    set_availability_record(&fixture, MOVED, "write_resources", "[outputs/csv]");
    set_availability_record(&fixture, POST, "write_resources", "[./outputs//csv/]");
    let mut request = structure_request("EXPORT");
    request["scope"] = json!([{"bundle": AVAILABLE_BUNDLE}, {"repository":"."}]);
    request["input"]["pairs"] = json!([write_pair("EXPORT-2", "SETTLEMENT-1")]);
    let compare = |request: &Value| {
        structure_request_report(&fixture, request)["result"]["overlaps"][0].clone()
    };
    let left = resource_kind("outputs/csv", "directory", "assignment#left");
    let right = resource_kind("./outputs//csv/", "directory", "assignment#right");
    request["input"]["resource_kinds"] = json!([left, right]);
    let pair = compare(&request);
    assert_eq!(pair["status"], "possible-overlap");
    assert_eq!(pair["unknowns"], json!([]));
    let matched = &pair["matches"][0];
    assert_eq!(matched["kind"], "same-repository-path");
    assert_eq!(matched["left"], "outputs/csv");
    assert_eq!(matched["right"], "./outputs//csv/");
    assert_eq!(matched["left_evidence"][0], left);
    assert_eq!(matched["right_evidence"][0], right);

    let right_file = resource_kind("./outputs//csv/", "file", "assignment#file");
    for classifications in [json!([left, right_file]), json!([left, right, right_file])] {
        request["input"]["resource_kinds"] = classifications;
        let pair = compare(&request);
        assert_eq!(pair["status"], "possible-overlap");
        assert_eq!(pair["matches"][0]["kind"], "same-repository-path");
        let conflict = &pair["unknowns"][0];
        assert_eq!(conflict["code"], "conflicting-path-kinds");
        assert_eq!(conflict["left_evidence"][0], left);
        assert!(
            conflict["right_evidence"]
                .as_array()
                .unwrap()
                .contains(&right_file)
        );
    }
    let view = delivered(with_stdin(
        structure_command(&fixture, &["--request", "-"]),
        &serde_json::to_vec(&request).unwrap(),
    ));
    for expected in [
        "same-repository-path",
        "outputs/csv / ./outputs//csv/",
        "conflicting-path-kinds",
        "assignment#left",
        "assignment#right",
        "assignment#file",
    ] {
        assert!(view.contains(expected), "missing {expected} in {view}");
    }

    let shared = resource_kind("./outputs//csv/", "shared", "assignment#shared");
    for classifications in [json!([left]), json!([left, right, shared])] {
        request["input"]["resource_kinds"] = classifications;
        let pair = compare(&request);
        assert_eq!(pair["status"], "unknown");
        assert_eq!(pair["matches"], json!([]));
        assert_eq!(pair["unknowns"][0]["code"], "unresolved-path-alias");
    }
    request["input"]["resource_kinds"] = json!([left, shared]);
    let excluded = compare(&request);
    assert_eq!(excluded["status"], "no-declared-overlap");
    assert_eq!(
        excluded["exclusions"][0]["kind"],
        "shared-resource-exclusion"
    );
    assert_eq!(excluded["exclusions"][0]["right_evidence"][0], shared);

    request["scope"] = json!([{"bundle": AVAILABLE_BUNDLE}]);
    request["input"]["resource_kinds"] = json!([left, right]);
    let pair = compare(&request);
    assert_eq!(pair["status"], "unknown");
    assert!(
        pair["unknowns"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("namespace")
    );

    set_availability_record(&fixture, POST, "write_resources", "[outputs/csv]");
    request["input"]["resource_kinds"] = json!([]);
    let exact = compare(&request);
    assert_eq!(exact["status"], "possible-overlap");
    assert_eq!(exact["matches"][0]["kind"], "equal-resource");
}

#[test]
fn structure_rejects_malformed_inputs_and_reports_execution_failure() {
    let fixture = Fixture::new();
    let run = |args: &[&str], input: &[u8]| {
        let mut command = structure_command(&fixture, args);
        command.env("PATH", "");
        with_stdin(command, input)
    };
    for output in [
        run(&["--bundle-id", AVAILABLE_BUNDLE, "--request", "-"], b""),
        run(&["--bundle-id", AVAILABLE_BUNDLE, "--increment", "EXPORT", "--increment", "EXPORT"], b""),
        run(&["--request", "absent.json"], b""),
        run(&["--request", "-"], br#"{"operation":"available-work","scope":[{"bundle":"invoice.planning"}],"input":{}}"#),
        run(&["--request", "-"], br#"{"operation":"plan-structure","scope":[{"bundle":"invoice.planning"},{"bundle":"archive.planning"}],"input":{}}"#),
        run(&["--request", "-"], br#"{"operation":"plan-structure","scope":[{"bundle":"invoice.planning","bundle":"archive.planning"}],"input":{}}"#),
        run(&["--request", "-"], br#"{"operation":"plan-structure","scope":[{"bundle":"invoice.planning"}],"input":{"pairs":[{"left":{"bundle":"invoice.planning","planning_id":"EXPORT-2","id":"/increments/export"},"right":{"bundle":"invoice.planning","planning_id":"EXPORT-1"}}]}}"#),
        run(&["--request", "-"], br#"{"operation":"plan-structure","scope":[{"bundle":"invoice.planning"}],"input":{"resource_kinds":[{"resource":"src","kind":"directory","evidence":" "}]}}"#),
        run(&["--request", "-"], br#"{"operation":"plan-structure","scope":[{"bundle":"invoice.planning"}],"input":{"pairs":[],"pairs":[]}}"#),
        run(&["--request", "-"], br#"{"operation":"plan-structure","scope":[{"bundle":"invoice.planning"}],"input":{"unrecognized":true}}"#),
    ] {
        assert_status(&output, 2);
        assert!(output.stdout.is_empty() && !output.stderr.is_empty());
    }
    let missing_okf = run(&["--bundle-id", AVAILABLE_BUNDLE, "--json"], b"");
    assert_status(&missing_okf, 1);
    assert!(missing_okf.stdout.is_empty() && !missing_okf.stderr.is_empty());
}
