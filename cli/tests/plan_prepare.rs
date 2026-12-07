#![cfg(unix)]

mod common;
#[expect(
    dead_code,
    reason = "each test crate uses a subset of the plan fixtures"
)]
mod plan_support;

use common::*;
use plan_support::available::*;
use plan_support::parallel::*;
use plan_support::prepare::*;
use plan_support::structure::*;
use plan_support::*;
use serde_json::{Value, json};
use std::fs;

#[test]
fn planning_commands_compare_qualified_concept_writes_by_exact_value() {
    let (fixture, preparation) = prepare_fixture();
    let concept = "okf://invoice.product/contracts/csv";
    let nested_concept = "okf://invoice.product/contracts/csv/format";
    let records = &preparation["input"]["records"];
    let mut structure = structure_request("EXPORT");
    structure["input"]["pairs"] = json!([{"left": records[0], "right": records[1]}]);
    let mut parallel = json!({
        "operation": "parallel-work",
        "scope": preparation["scope"],
        "input": {
            "builders": 2,
            "increment": selector("EXPORT"),
            "execution": preparation["input"]["execution"],
        },
    });

    for (right, overlaps) in [(concept, true), (nested_concept, false)] {
        set_availability_record(
            &fixture,
            INVOICE,
            "write_resources",
            &format!("[{concept}]"),
        );
        set_availability_record(
            &fixture,
            PREPARE_NAMING,
            "write_resources",
            &format!("[{right}]"),
        );
        let checked = structure_request_report(&fixture, &structure);
        let pair = &checked["result"]["overlaps"][0];
        assert_eq!(pair["left"]["write_scope"]["resources"], json!([concept]));
        assert_eq!(pair["right"]["write_scope"]["resources"], json!([right]));
        assert_eq!(pair["unknowns"], json!([]));

        let listed = parallel_report(&fixture, &parallel);
        let other = candidate(&listed, "EXPORT-3");
        assert_eq!(other["status"], "ready");
        assert_eq!(other["write_resources"], json!([right]));

        let prepared = report(prepared_flags(&fixture, true).output().unwrap());
        let batch = &prepared["result"]["batch"];
        assert!(prepared["result"]["base"].is_string());
        assert_eq!(prepared["result"]["items"][0]["status"], "ready");
        assert_eq!(prepared["result"]["items"][1]["status"], "ready");
        if overlaps {
            assert_eq!(pair["status"], "possible-overlap");
            assert_eq!(pair["matches"][0]["kind"], "equal-resource");
            assert_eq!(pair["matches"][0]["left"], concept);
            assert_eq!(pair["matches"][0]["right"], concept);
            assert_eq!(listed["result"]["batch"], parallel_batch(&[INVOICE]));
            assert_eq!(other["primary_omission"]["kind"], "conflict");
            assert_eq!(batch["status"], "blocked");
            assert_eq!(batch["findings"][0]["code"], "write-overlap");
            assert_eq!(batch["findings"][0]["overlap"]["matches"], pair["matches"]);
        } else {
            assert_eq!(pair["status"], "no-declared-overlap");
            assert_eq!(
                listed["result"]["batch"],
                parallel_batch(&[INVOICE, PREPARE_NAMING])
            );
            assert_eq!(batch["status"], "ready");
            assert_eq!(batch["findings"], json!([]));
        }
    }

    parallel["input"]["execution"]["active_writers"] = json!([
        {"identity": "reservation:product", "write_resources": [concept]}
    ]);
    let listed = parallel_report(&fixture, &parallel);
    let writer = finding(candidate(&listed, "EXPORT-2"), "active-writer");
    assert_eq!(writer["status"], "blocked");
    assert_eq!(
        writer["detail"]["overlap"]["matches"][0]["kind"],
        "equal-resource"
    );
    assert_eq!(candidate(&listed, "EXPORT-3")["status"], "ready");

    structure["scope"]
        .as_array_mut()
        .unwrap()
        .push(json!({"repository": "."}));
    structure["input"]["resource_kinds"] = json!([
        {"resource": concept, "kind": "directory", "evidence": "fixture invalid classification"},
        {"resource": nested_concept, "kind": "file", "evidence": "fixture invalid classification"},
    ]);
    let checked = structure_request_report(&fixture, &structure);
    let pair = &checked["result"]["overlaps"][0];
    assert_eq!(pair["status"], "unknown");
    assert_eq!(pair["matches"], json!([]));
    assert!(pair["unknowns"].as_array().unwrap().iter().any(|finding| {
        finding["code"] == "invalid-repository-path" && finding["resource"] == concept
    }));
}

#[test]
fn preparation_explains_how_to_supply_missing_execution_observations() {
    let (fixture, mut request) = prepare_fixture();
    request["input"]
        .as_object_mut()
        .unwrap()
        .remove("execution");
    let args = [
        "--bundle-id",
        AVAILABLE_BUNDLE,
        "--record",
        "EXPORT-2",
        "--record",
        "EXPORT-3",
    ];
    let prepared = report(prepare(&fixture, &args).arg("--json").output().unwrap());
    assert_eq!(
        prepared,
        report(with_stdin(
            prepare(&fixture, &["--request", "-", "--json"]),
            &serde_json::to_vec(&request).unwrap(),
        ))
    );
    assert_eq!(prepared["result"]["batch"]["status"], "unknown");
    assert!(prepared["result"].get("base").is_none());
    let item = &prepared["result"]["items"][0];
    for (code, fields) in [
        (
            "assignment",
            &["candidates", "assignment", "unassigned"][..],
        ),
        ("hold", &["candidates", "hold", "clear"][..]),
        ("scope", &["candidates", "scope", "settled"][..]),
        (
            "current-writers",
            &["active_writers", "active_writers_complete", "evidence"][..],
        ),
    ] {
        let observation = finding(item, code);
        assert_eq!(observation["status"], "unknown");
        let reason = observation["reason"].as_str().unwrap();
        for part in fields
            .iter()
            .copied()
            .chain(["--execution-file", "input.execution"])
        {
            assert!(reason.contains(part), "missing {part} in {reason}");
        }
    }
    let text = delivered(prepare(&fixture, &args).output().unwrap());
    assert!(text.contains("--execution-file"));
    assert!(text.contains("input.execution"));
}

#[test]
fn context_and_dispatch_require_the_minimum_okf_version_and_exact_read_contract() {
    let (fixture, _) = prepare_fixture();
    let native_version = fixture
        .command(&fixture.native)
        .args(["version", "--json"])
        .output()
        .unwrap();
    assert_status(&native_version, 0);
    let native_version: Value = serde_json::from_slice(&native_version.stdout).unwrap();
    let intercept = r#"
case " $* " in
    " version --json ")
        cat version.json
        exit 0
        ;;
    *" read --from - "*|*" show /contracts/csv --section "*|*" show /reference/csv --section "*)
        printf 'passage\n' >> passage-calls
        ;;
esac
"#;

    // Rejections assert the facts a reader needs (the observed and required versions or the
    // missing contract), not the wording around them.
    let accepted: Option<&[&str]> = None;
    for (version, stream_versions, expected_error) in [
        ("0.7.0", json!([1, 2]), accepted),
        ("2.0.0", json!([1, 2]), accepted),
        ("0.6.12", json!([1, 2]), Some(&["0.6.12", "0.7.0"][..])),
        ("0.7.0-rc.1", json!([1, 2]), Some(&["0.7.0-rc.1"][..])),
        ("invalid", json!([1, 2]), Some(&[][..])),
        ("2.0.0", json!([1]), Some(&["exact-read"][..])),
    ] {
        let mut capabilities = native_version.clone();
        capabilities["tool_version"] = json!(version);
        capabilities["operation_stream_versions"] = stream_versions;
        fs::write(
            fixture.cwd.join("version.json"),
            serde_json::to_vec(&capabilities).unwrap(),
        )
        .unwrap();
        let passage_calls = fixture.cwd.join("passage-calls");
        fs::write(&passage_calls, "").unwrap();
        let context = report(fixture.interpose(
            &mut fixture.flags("invoice.planning", "EXPORT-2", true),
            intercept,
        ));
        let dispatch = report(fixture.interpose(&mut prepared_flags(&fixture, true), intercept));
        assert_eq!(
            dispatch["result"]["items"][0]["context"],
            context["result"]["context"]
        );
        let readings = context["result"]["context"]["reading"].as_array().unwrap();
        if let Some(expected_error) = expected_error {
            assert_eq!(context["scope"]["complete"], false);
            assert_eq!(dispatch["scope"]["complete"], false);
            assert!(dispatch["result"]["base"].is_null());
            for reading in readings {
                assert_eq!(reading["code"], "incomplete-content");
                let reason = reading["reason"].as_str().unwrap();
                assert!(!reason.is_empty(), "{reading}");
                for fact in expected_error {
                    assert!(reason.contains(fact), "{reading}");
                }
            }
            assert_eq!(fs::read_to_string(passage_calls).unwrap(), "");
        } else {
            assert_eq!(context["scope"]["complete"], true);
            assert_eq!(dispatch["scope"]["complete"], true);
            assert!(dispatch["result"]["base"].is_string());
            assert!(
                readings
                    .iter()
                    .all(|reading| reading["status"] == "delivered")
            );
            assert!(!fs::read_to_string(passage_calls).unwrap().is_empty());
        }
    }
}

#[test]
fn preparation_reuses_parallel_and_context_and_delivers_equivalent_forms() {
    let (fixture, request) = prepare_fixture();
    let index = fs::read(fixture.cwd.join(".git/index")).unwrap();
    let compatible = report(fixture.interpose(
        &mut prepared_flags(&fixture, true),
        r#"
case " $* " in
    *" --bundle-id shared.formats "*" read --from - "*)
        printf 'read\n' >> "$PWD/shared-reads"
        ;;
esac
"#,
    ));
    assert_eq!(
        fs::read(fixture.cwd.join("shared-reads")).unwrap(),
        b"read\n"
    );
    assert_eq!(compatible["result"]["batch"]["status"], "ready");
    let baseline: Value =
        serde_json::from_str(compatible["result"]["base"].as_str().unwrap()).unwrap();
    assert_eq!(
        baseline["validation_bundles"],
        json!(["invoice.product", "unused.product"])
    );
    let examined = compatible["scope"]["examined"].as_array().unwrap();
    assert_eq!(examined.len(), 4);
    for bundle in [
        "invoice.planning",
        "invoice.product",
        "shared.formats",
        "unused.product",
    ] {
        assert!(
            examined.contains(&json!({"bundle": bundle, "working_tree": true})),
            "Missing native source provenance for {bundle} in {examined:?}"
        );
    }
    let native = fixture.ndjson(
        "invoice.planning",
        &[
            "changeset",
            "digest",
            "--scope-bundle",
            "invoice.product",
            "--scope-bundle",
            "unused.product",
            "--json",
        ],
    );
    assert_eq!(baseline["native_guard"], native[1]["base_digest"]);
    let parallel_report = report(
        parallel(
            &fixture,
            &[
                "--bundle-id",
                "invoice.planning",
                "--increment",
                "EXPORT",
                "--builders",
                "2",
                "--execution-file",
                "execution.json",
                "--json",
            ],
        )
        .output()
        .unwrap(),
    );
    let items = compatible["result"]["items"].as_array().unwrap();
    for item in items {
        let id = item["planning_id"].as_str().unwrap();
        let direct = fixture.json_report("invoice.planning", id);
        let parallel_row = candidate(&parallel_report, id);
        assert_eq!(item["record"], parallel_row["work_item"]);
        assert_eq!(item["status"], parallel_row["status"]);
        assert_eq!(item["findings"], parallel_row["findings"]);
        assert_eq!(item["context"], direct["result"]["context"]);
        assert_eq!(item["scope"], direct["scope"]);
    }
    assert_ne!(
        items[0]["context"]["reading"][3]["purpose"],
        items[1]["context"]["reading"][0]["purpose"]
    );

    let missing_source = report(fixture.interpose(
        &mut prepared_flags(&fixture, true),
        r#"
case " $* " in
    *' --bundle-id unused.product bundle select '*)
        exec "$CENTIMANE_TEST_NATIVE_OKF" --json --bundle-id offline.product bundle select
        ;;
esac
"#,
    ));
    assert!(missing_source["result"]["base"].is_null());
    assert_eq!(
        missing_source["result"]["items"],
        compatible["result"]["items"]
    );
    assert_eq!(missing_source["scope"]["complete"], false);
    assert!(
        missing_source["scope"]["unavailable"]
            .as_array()
            .unwrap()
            .iter()
            .any(|source| source["bundle"] == "unused.product")
    );

    let bytes = serde_json::to_vec(&request).unwrap();
    for missing_heading in [false, true] {
        if missing_heading {
            let csv = fixture.cwd.join("product/contracts/csv.md");
            fs::write(
                &csv,
                fs::read_to_string(&csv)
                    .unwrap()
                    .replace("## Empty exports", "## Revised exports"),
            )
            .unwrap();
        }
        let flags = report(prepared_flags(&fixture, true).output().unwrap());
        assert_eq!(
            flags,
            report(
                prepare(&fixture, &["--request", "prepare.json", "--json"])
                    .output()
                    .unwrap()
            )
        );
        assert_eq!(
            flags,
            report(with_stdin(
                prepare(&fixture, &["--request", "-", "--json"]),
                &bytes
            ))
        );
        let text = delivered(prepared_flags(&fixture, false).output().unwrap());
        assert_eq!(
            text,
            delivered(
                prepare(&fixture, &["--request", "prepare.json"])
                    .output()
                    .unwrap()
            )
        );
        assert_eq!(
            text,
            delivered(with_stdin(prepare(&fixture, &["--request", "-"]), &bytes))
        );
        assert!(text.contains("Use invoices.csv"));
        assert!(text.contains(r#"examined {"bundle":"unused.product","working_tree":true}"#));
        if missing_heading {
            assert!(text.contains("Batch unknown"));
            assert!(text.contains("heading-unavailable"));
            assert_eq!(flags["result"]["items"][0]["status"], "unknown");
            assert_eq!(
                flags["result"]["items"][0]["context"]["reading_status"],
                "incomplete"
            );
            assert_eq!(flags["result"]["items"][1]["status"], "ready");
            assert_eq!(flags["result"]["items"][1]["scope"]["complete"], true);
            assert!(flags["result"]["base"].is_string());
        } else {
            assert!(text.contains("Batch ready"));
            assert!(text.contains("Emit the header row"));
            assert!(fixture.git(&["diff", "--name-only"]).is_empty());
        }
    }
    assert_eq!(fs::read(fixture.cwd.join(".git/index")).unwrap(), index);
    assert_eq!(
        fixture.git(&["diff", "--name-only"]),
        b"product/contracts/csv.md\n"
    );
}

#[test]
fn preparation_distinguishes_pair_limits_and_preserves_independent_findings() {
    let (fixture, _) = prepare_fixture();
    for (left, right, batch_status, code) in [
        (
            "src/export/csv.rs",
            "src/export/csv.rs",
            "blocked",
            "write-overlap",
        ),
        (
            "src/export/pending",
            "src/export/pending/output.rs",
            "unknown",
            "write-compatibility-unknown",
        ),
    ] {
        for (record, resource) in [(INVOICE, left), (PREPARE_NAMING, right)] {
            fixture.okf(
                "invoice.planning",
                &[
                    "edit",
                    record,
                    "--set-yaml",
                    &format!("write_resources=[{resource}]"),
                ],
            );
        }
        let report = report(prepared_flags(&fixture, true).output().unwrap());
        for item in report["result"]["items"].as_array().unwrap() {
            assert_eq!(item["status"], "ready");
            assert_eq!(item["context"]["reading_status"], "complete");
        }
        assert_eq!(report["result"]["batch"]["status"], batch_status);
        assert_eq!(report["result"]["batch"]["findings"][0]["code"], code);
        assert!(report["result"]["base"].is_string());
    }

    let execution_file = fixture.cwd.join("execution.json");
    let mut execution: Value = serde_json::from_slice(&fs::read(&execution_file).unwrap()).unwrap();
    execution["candidates"][1]["hold"] = json!("held");
    fs::write(execution_file, serde_json::to_vec(&execution).unwrap()).unwrap();
    let product = fixture.cwd.join("unused");
    fs::rename(&product, fixture.cwd.join("temporarily-unavailable")).unwrap();
    let missing_scope = report(prepared_flags(&fixture, true).output().unwrap());
    assert_eq!(missing_scope["result"]["items"][0]["status"], "ready");
    assert_eq!(missing_scope["result"]["items"][1]["status"], "blocked");
    assert_eq!(missing_scope["result"]["batch"]["status"], "blocked");
    assert!(missing_scope["result"].get("base").is_none());
    assert_eq!(missing_scope["scope"]["complete"], false);
    assert!(
        missing_scope["scope"]["unavailable"]
            .as_array()
            .unwrap()
            .iter()
            .any(|source| source["bundle"] == "unused.product")
    );

    let incoherent = report(fixture.interpose(
        &mut prepared_flags(&fixture, true),
        &format!(
            r#"
case " $* " in
    *" show {INVOICE} --body "*)
        printf '\nInjected outside edit.\n' >> {PREPARE_CSV_FILE}
        ;;
esac
"#,
        ),
    ));
    assert_eq!(incoherent["scope"]["complete"], false);
    assert!(incoherent["result"].get("base").is_none());
    assert_eq!(incoherent["result"]["items"][0]["status"], "unknown");
    let held = &incoherent["result"]["items"][1];
    assert_eq!(held["status"], "blocked");
    assert_eq!(
        finding(held, "hold")["evidence"],
        json!(["evidence/naming.txt"])
    );
    assert!(
        incoherent["result"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item.get("context").is_none())
    );
}

#[test]
fn preparation_rejects_duplicate_and_conflicting_inputs_before_effects() {
    let (fixture, _) = prepare_fixture();
    let index = fs::read(fixture.cwd.join(".git/index")).unwrap();
    for args in [
        vec!["--bundle-id", "invoice.planning"],
        vec!["--request", "prepare.json", "--record", "EXPORT-2"],
        vec![
            "--bundle-id",
            "invoice.planning",
            "--record",
            "EXPORT-2",
            "--record",
            "EXPORT-2",
        ],
        vec![
            "--bundle-id",
            "invoice.planning",
            "--record",
            "EXPORT-2",
            "--record",
            INVOICE,
        ],
        vec![
            "--bundle-id",
            "invoice.planning",
            "--record",
            "EXPORT-2",
            "--dry-run",
        ],
    ] {
        let rejected = prepare(&fixture, &args).output().unwrap();
        assert_status(&rejected, 2);
        assert!(rejected.stdout.is_empty());
    }
    assert_eq!(fs::read(fixture.cwd.join(".git/index")).unwrap(), index);
    assert!(fixture.git(&["diff", "--name-only"]).is_empty());
}

#[test]
fn preparation_bounds_each_item_context_separately_and_applies_full_to_each() {
    let (fixture, request) = prepare_fixture();
    // Two 8000-byte passages fill most of one item's 24000-character report target, so the third
    // is deferred. A shared target would also defer the second item's passage; a separate target
    // shows it inline.
    let mut reading = String::new();
    for name in ["alpha", "beta", "gamma", "delta", "guide"] {
        let size = if name == "guide" { 40000 } else { 8000 };
        let heading = format!("# {name}\n\n");
        let body = "x".repeat(size - heading.len() - 1);
        fixture.okf(
            "invoice.product",
            &[
                "add",
                &format!("/parts/{name}"),
                "--type",
                "Specification",
                "--title",
                name,
                "--body",
                &format!("{heading}{body}\n"),
            ],
        );
        if name != "delta" {
            reading.push_str(&format!(
                "- concept: okf://invoice.product/parts/{name}\n  purpose: Read {name}.\n"
            ));
        }
    }
    fixture.okf(
        "invoice.planning",
        &["edit", INVOICE, "--set-yaml", &format!("reading={reading}")],
    );
    fixture.okf(
        "invoice.planning",
        &[
            "edit",
            PREPARE_NAMING,
            "--set-yaml",
            "reading=[{concept: 'okf://invoice.product/parts/delta', purpose: 'Read delta.'}]",
        ],
    );
    fixture.git(&["add", "-A"]);

    let json = report(prepared_flags(&fixture, true).output().unwrap());
    let items = json["result"]["items"].as_array().unwrap();
    assert_eq!(json["result"]["batch"]["status"], "ready");
    for item in items {
        // A deferred text row leaves readiness and the delivered JSON passages unchanged.
        assert_eq!(item["status"], "ready");
        assert_eq!(item["context"]["reading_status"], "complete");
        for row in item["context"]["reading"].as_array().unwrap() {
            assert_eq!(row["status"], "delivered");
        }
    }
    assert_eq!(
        items[0]["context"]["reading"][3]["text"]
            .as_str()
            .unwrap()
            .len(),
        40000
    );

    let text = delivered(prepared_flags(&fixture, false).output().unwrap());
    let first = text.find("End of WorkItem context for EXPORT-2").unwrap();
    let (export, naming) = text.split_at(first);
    for line in [
        "Text shows 2 readings inline (16000 bytes) and defers 2 · passage limit 8192 bytes · report target 24000 characters\n",
        "[1] inline · 8000 bytes · okf://invoice.product/parts/alpha · whole body\n",
        "[2] inline · 8000 bytes · okf://invoice.product/parts/beta · whole body\n",
        "[3] deferred · 8000 bytes · okf://invoice.product/parts/gamma · whole body\n",
        "[4] deferred · 40000 bytes · okf://invoice.product/parts/guide · whole body\n",
        "[3] okf://invoice.product/parts/gamma · whole body · working tree\nRead gamma.\n\
         Deferred · 8000 bytes · report limit · Read: okf --bundle-id invoice.product show /parts/gamma --body\n",
        "[4] okf://invoice.product/parts/guide · whole body · working tree\nRead guide.\n\
         Deferred · 40000 bytes · passage limit · Read: okf --bundle-id invoice.product show /parts/guide --body\n",
    ] {
        assert!(export.contains(line), "missing {line:?} in {export}");
    }
    for line in [
        "End of WorkItem context for EXPORT-2 · 2 inline · 2 deferred · 0 unavailable\n",
        "Text shows 1 reading inline (8000 bytes) and defers 0 · passage limit 8192 bytes · report target 24000 characters\n",
        "[1] inline · 8000 bytes · okf://invoice.product/parts/delta · whole body\n",
        "End of WorkItem context for EXPORT-3 · 1 inline · 0 deferred · 0 unavailable\n",
    ] {
        assert!(naming.contains(line), "missing {line:?} in {naming}");
    }
    assert!(text.ends_with("\nEnd of dispatch preparation · 2 items\n"));
    // The target bounds each item's context, so each part stays within it.
    let item_start = text
        .find("WorkItem context for invoice.planning · ")
        .unwrap();
    let first_end = first + text[first..].find('\n').unwrap() + 1;
    assert!(text[item_start..first_end].chars().count() <= 24000);

    let bytes = serde_json::to_vec(&request).unwrap();
    let full = delivered(
        prepared_flags(&fixture, false)
            .arg("--full")
            .output()
            .unwrap(),
    );
    assert_eq!(
        full,
        delivered(
            prepare(&fixture, &["--request", "prepare.json", "--full"])
                .output()
                .unwrap()
        )
    );
    assert_eq!(
        full,
        delivered(with_stdin(
            prepare(&fixture, &["--request", "-", "--full"]),
            &bytes
        ))
    );
    for line in [
        "Text shows 4 readings inline (64000 bytes) and defers 0 · passage limits off (--full)\n",
        "End of WorkItem context for EXPORT-2 · 4 inline · 0 deferred · 0 unavailable\n",
        "Text shows 1 reading inline (8000 bytes) and defers 0 · passage limits off (--full)\n",
        "End of WorkItem context for EXPORT-3 · 1 inline · 0 deferred · 0 unavailable\n",
    ] {
        assert!(full.contains(line), "missing {line:?} in {full}");
    }
    assert!(!full.contains("Read: "));
    assert!(full.ends_with("\nEnd of dispatch preparation · 2 items\n"));
    assert_eq!(
        report(prepared_flags(&fixture, true).output().unwrap()),
        json
    );

    for output in [
        prepared_flags(&fixture, true)
            .arg("--full")
            .output()
            .unwrap(),
        prepare(&fixture, &["--request", "prepare.json", "--full", "--json"])
            .output()
            .unwrap(),
        with_stdin(
            prepare(&fixture, &["--request", "-", "--json", "--full"]),
            &bytes,
        ),
    ] {
        assert_status(&output, 2);
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--full"));
    }
}
