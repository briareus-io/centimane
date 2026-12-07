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
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::Stdio;

#[test]
fn context_delivers_equivalent_requests_and_reads_the_selected_plan() {
    let fixture = Fixture::new();
    fixture.git(&["init", "--quiet"]);
    fixture.git(&[
        "add",
        "okf-catalog.yaml",
        "invoice",
        "archive",
        "product",
        "shared",
        "unused",
    ]);
    let index = fs::read(fixture.cwd.join(".git/index")).unwrap();
    let before = fixture.git(&["status", "--porcelain", "--untracked-files=all"]);
    let invoice = report(fixture.interpose(
        &mut fixture.flags("invoice.planning", "EXPORT-2", true),
        r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        printf '%s\n' "$*" >> ../section-reads
        tee ../passage-request.json | "$CENTIMANE_TEST_NATIVE_OKF" "$@"
        exit $?
        ;;
    *" show /contracts/csv "*|*" show /contracts/columns --body "*)
        printf '%s\n' "$*" >> ../legacy-passage-reads ;;
    *" unused.product "*|*" archive.planning "*) printf '%s\n' "$*" >> ../unrelated-reads ;;
esac
"#,
    ));
    assert_eq!(
        fixture.git(&["status", "--porcelain", "--untracked-files=all"]),
        before
    );
    assert_eq!(fs::read(fixture.cwd.join(".git/index")).unwrap(), index);
    assert_eq!(
        fs::read_to_string(fixture.root.path().join("section-reads"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    let batch: Value = serde_json::from_slice(
        &fs::read(fixture.root.path().join("passage-request.json")).unwrap(),
    )
    .unwrap();
    let reads = batch["reads"].as_array().unwrap();
    assert_eq!(reads.len(), 2);
    assert_eq!(reads[0]["id"], "/contracts/columns");
    assert_eq!(reads[1]["id"], "/contracts/csv");
    assert_eq!(reads[1]["section"], json!(["Invoice CSV", "Empty exports"]));
    assert!(!fixture.root.path().join("legacy-passage-reads").exists());
    assert!(!fixture.root.path().join("unrelated-reads").exists());

    let selection = &invoice["result"]["selection"];
    assert_eq!(
        selection["record"],
        json!({"bundle": "invoice.planning", "id": INVOICE})
    );
    assert_eq!(selection["status"], "resolved");
    assert_eq!(invoice["scope"]["complete"], true);
    assert_eq!(
        invoice["scope"]["requested"],
        json!([
            {"bundle": "invoice.planning"}, {"bundle": "invoice.product"}, {"bundle": "shared.formats"},
        ])
    );
    assert_eq!(
        invoice["scope"]["examined"],
        json!([
            {"bundle": "invoice.planning", "working_tree": true},
            {"bundle": "invoice.product", "working_tree": true},
            {"bundle": "shared.formats", "working_tree": true},
        ])
    );
    let context = &invoice["result"]["context"];
    assert!(
        context["brief"]["body"]
            .as_str()
            .unwrap()
            .contains("write_invoice_csv")
    );
    assert_eq!(
        context["brief"]["specifications"],
        json!([{"bundle":"invoice.product", "id":"/contracts/columns"}])
    );
    assert_eq!(context["brief"]["prerequisites"][0]["disposition"], "unmet");
    assert_eq!(context["brief"]["write_resources"], json!([]));
    assert_eq!(context["reading_status"], "complete");
    let rows = context["reading"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    let native_section = fixture.ndjson(
        "invoice.product",
        &[
            "show",
            "/contracts/csv",
            "--section",
            r#"["Invoice CSV","Empty exports"]"#,
            "--json",
        ],
    );
    let native_section = native_section
        .iter()
        .find(|row| row["kind"] == "section")
        .unwrap();
    assert_eq!(rows[0]["heading"], native_section["path"]);
    assert_eq!(rows[0]["text"], native_section["text"]);
    assert!(
        rows[0]["text"]
            .as_str()
            .unwrap()
            .contains("Emit the header row")
    );
    assert_eq!(rows[1]["text"], rows[0]["text"]);
    assert_eq!(rows[0]["purpose"], "Determine the zero-invoice output.");
    assert_eq!(rows[1]["purpose"], "Reject empty output in the regression.");
    assert_eq!(
        rows[0]["source"],
        json!({"bundle":"invoice.product","id":"/contracts/csv","working_tree":true})
    );

    let exact = fixture.json_report("invoice.planning", INVOICE);
    assert_eq!(&exact["result"]["context"], context);
    assert_eq!(exact["result"]["selection"]["record"], selection["record"]);
    let request = serde_json::to_vec(&json!({
        "operation":"context",
        "scope":[{"bundle":"invoice.planning"}],
        "input":{"record":{"bundle":"invoice.planning","planning_id":"EXPORT-2"}},
    }))
    .unwrap();
    fs::write(fixture.cwd.join("request.json"), &request).unwrap();
    assert_eq!(
        report(
            fixture
                .context(&["--request", "request.json", "--json"])
                .output()
                .unwrap()
        ),
        invoice
    );
    assert_eq!(
        report(with_stdin(
            fixture.context(&["--request", "-", "--json"]),
            &request
        )),
        invoice
    );

    let text = fixture.text_report("invoice.planning", "EXPORT-2");
    assert_eq!(
        delivered(
            fixture
                .context(&["--request", "request.json"])
                .output()
                .unwrap()
        ),
        text
    );
    assert_eq!(
        delivered(with_stdin(fixture.context(&["--request", "-"]), &request)),
        text
    );
    for marker in [
        "Scope complete",
        "Reading complete",
        INVOICE,
        "write_invoice_csv",
        "unmet",
        "None (explicit read-only scope)",
        "Invoice CSV / Empty exports",
        "invoice.product:/contracts/csv · working tree",
        "Determine the zero-invoice output.",
        "Reject empty output in the regression.",
        "Emit the header row",
        "Write CRLF",
    ] {
        assert!(text.contains(marker), "Missing {marker:?} in {text}");
    }
    for marker in ["unused.product", "archive.planning", "Historical writer"] {
        assert!(!text.contains(marker), "Unexpected {marker:?} in {text}");
    }

    let archive = fixture.json_report("archive.planning", "EXPORT-2");
    assert_eq!(
        archive["result"]["selection"]["record"],
        json!({"bundle": "archive.planning", "id": ARCHIVE})
    );
    let context = &archive["result"]["context"];
    assert!(
        context["brief"]["body"]
            .as_str()
            .unwrap()
            .contains("archive.csv")
    );
    assert!(context["brief"].get("write_resources").is_none());
    let body = fixture.ndjson(
        "shared.formats",
        &["show", "/reference/csv", "--body", "--json"],
    );
    assert_eq!(
        context["reading"][0]["text"],
        body.iter().find(|row| row["kind"] == "body").unwrap()["body"]
    );
    assert_eq!(context["reading"][0]["text"], SHARED_CSV);
}

#[test]
fn context_reports_reading_gaps_and_preserves_surviving_findings() {
    let fixture = Fixture::new();
    fixture.okf(
        "invoice.product",
        &[
            "edit",
            "/contracts/csv",
            "--replace",
            "## Empty exports\n\nEmit",
            "## Header only\n\nEmit",
        ],
    );
    let reading = format!(
        "{INVOICE_READING}\n- concept: okf://offline.product/contract\n  purpose: Try the offline source.\n"
    );
    fixture.okf(
        "invoice.planning",
        &["edit", INVOICE, "--set-yaml", &format!("reading={reading}")],
    );
    let json = fixture.json_report("invoice.planning", "EXPORT-2");
    let text = fixture.text_report("invoice.planning", "EXPORT-2");
    assert_eq!(json["scope"]["complete"], false);
    assert_eq!(json["scope"]["unavailable"][0]["bundle"], "offline.product");
    let context = &json["result"]["context"];
    assert_eq!(context["reading_status"], "incomplete");
    assert!(text.contains("Scope incomplete"));
    assert!(text.contains("Reading incomplete"));
    assert!(text.contains("Write CRLF"));
    for (index, code) in [
        (0, "heading-unavailable"),
        (1, "heading-unavailable"),
        (4, "bundle-unavailable"),
    ] {
        let row = &context["reading"][index];
        assert_eq!(row["code"], code);
        assert!(row.get("text").is_none());
        for field in ["concept", "purpose", "code", "reason"] {
            assert!(text.contains(row[field].as_str().unwrap()), "{row}");
        }
    }
    assert_eq!(context["reading"][3]["status"], "delivered");
    assert!(!text.contains("Historical writer"));
    for line in [
        "[1] unavailable · heading-unavailable · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports\n",
        "[2] unavailable · heading-unavailable · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports\n",
        "[3] inline · 39 bytes · okf://invoice.product/contracts/columns · whole body\n",
        "[4] inline · 48 bytes · okf://shared.formats/reference/csv · CSV conventions / Line endings\n",
        "[5] unavailable · bundle-unavailable · okf://offline.product/contract · whole body\n",
        "\nEnd of WorkItem context for EXPORT-2 · 2 inline · 0 deferred · 3 unavailable\n",
    ] {
        assert!(text.contains(line), "missing {line:?} in {text}");
    }
    assert!(!text.contains("Read: ") && !text.contains("--outline"));

    fixture.okf("archive.planning", &["edit", ARCHIVE, "--unset", "reading"]);
    let unset = fixture.json_report("archive.planning", "EXPORT-2");
    fixture.okf(
        "archive.planning",
        &["edit", ARCHIVE, "--set-yaml", "reading=[]"],
    );
    let empty = fixture.json_report("archive.planning", "EXPORT-2");
    for (result, status) in [(unset, "undeclared"), (empty, "complete")] {
        assert_eq!(result["result"]["context"]["reading_status"], status);
        assert_eq!(result["result"]["context"]["reading"], json!([]));
        assert_eq!(result["scope"]["complete"], true);
    }
}

fn context_budget_fixture(fixture: &Fixture, first_size: usize) {
    let mut reading =
        "- concept: okf://shared.formats/reference/csv\n  purpose: Preserve an independent peer.\n"
            .to_owned();
    for (name, size) in [("alpha", first_size), ("beta", 3), ("gamma", 3)] {
        let path = fixture.cwd.join(format!("product/contracts/{name}.md"));
        let body = name
            .chars()
            .next()
            .unwrap()
            .to_string()
            .repeat(size * 1024 * 1024);
        fs::write(
            path,
            format!("---\ntype: Specification\n---\n# {name}\n\n{body}\n"),
        )
        .unwrap();
        reading.push_str(&format!(
            "- concept: okf://invoice.product/contracts/{name}\n  purpose: Read {name}.\n"
        ));
    }
    fixture.okf(
        "invoice.planning",
        &["edit", INVOICE, "--set-yaml", &format!("reading={reading}")],
    );
}

#[test]
fn context_splits_a_real_aggregate_limit_and_preserves_verified_passages() {
    let fixture = Fixture::new();
    context_budget_fixture(&fixture, 3);
    let output = report(fixture.interpose(
        &mut fixture.flags("invoice.planning", "EXPORT-2", true),
        r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        # Log only requested keys, separately from digest and graph work.
        /usr/bin/tee -a ../budget-requests | "$CENTIMANE_TEST_NATIVE_OKF" "$@" --passage-bytes 8388608
        exit $?
        ;;
    *" show /contracts/alpha --body "*|*" show /contracts/beta --body "*|*" show /contracts/gamma --body "*)
        printf '%s\n' "$*" >> ../unexpected-legacy
        ;;
esac
"#,
    ));
    assert!(output["scope"]["complete"].as_bool().unwrap());
    let rows = output["result"]["context"]["reading"].as_array().unwrap();
    assert!(rows[0]["text"].as_str().unwrap().contains("Write CRLF"));
    for (row, name) in rows[1..].iter().zip(["alpha", "beta", "gamma"]) {
        let text = row["text"].as_str().unwrap();
        assert!(text.starts_with(&format!("# {name}\n")));
        assert_eq!(text.len(), 3 * 1024 * 1024 + name.len() + 5);
    }
    let requests = fs::read_to_string(fixture.root.path().join("budget-requests")).unwrap();
    let mut requests = serde_json::Deserializer::from_str(&requests).into_iter::<Value>();
    let first = requests.next().unwrap().unwrap();
    let retry = requests.next().unwrap().unwrap();
    assert!(requests.next().is_none());
    assert_eq!(first["reads"].as_array().unwrap().len(), 3);
    assert_eq!(retry["reads"].as_array().unwrap().len(), 1);
    assert_eq!(retry["reads"][0], first["reads"][2]);
    assert!(!fixture.root.path().join("unexpected-legacy").exists());
}

#[test]
fn context_uses_preselected_legacy_route_for_oversized_documents() {
    let fixture = Fixture::new();
    context_budget_fixture(&fixture, 9);
    let output = report(fixture.interpose(
        &mut fixture.flags("invoice.planning", "EXPORT-2", true),
        r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        /usr/bin/tee -a ../budget-requests | "$CENTIMANE_TEST_NATIVE_OKF" "$@"
        exit $?
        ;;
    *" show /contracts/alpha --body "*)
        printf '%s\n' "$*" >> ../compatible-legacy
        ;;
esac
"#,
    ));
    assert_eq!(output["scope"]["complete"], true);
    let rows = output["result"]["context"]["reading"].as_array().unwrap();
    assert_eq!(
        rows[1]["text"].as_str().unwrap().len(),
        9 * 1024 * 1024 + 10
    );
    let requests = fs::read(fixture.root.path().join("budget-requests")).unwrap();
    let request: Value = serde_json::from_slice(&requests).unwrap();
    assert_eq!(request["reads"].as_array().unwrap().len(), 2);
    assert_eq!(request["reads"][0]["id"], "/contracts/beta");
    assert_eq!(request["reads"][1]["id"], "/contracts/gamma");
    let legacy = fs::read_to_string(fixture.root.path().join("compatible-legacy")).unwrap();
    assert_eq!(legacy.lines().count(), 1);
    assert!(legacy.contains("--selection"));
}

#[test]
fn context_withholds_a_source_that_changes_between_native_partitions() {
    let fixture = Fixture::new();
    context_budget_fixture(&fixture, 3);
    let output = report(fixture.interpose(
        &mut fixture.flags("invoice.planning", "EXPORT-2", true),
        r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        printf 'read\n' >> ../budget-calls
        status=0
        "$CENTIMANE_TEST_NATIVE_OKF" "$@" --passage-bytes 8388608 || status=$?
        printf '\nIntervening edit.\n' >> product/contracts/alpha.md
        exit "$status"
        ;;
esac
"#,
    ));
    assert_eq!(output["scope"]["complete"], false);
    let rows = output["result"]["context"]["reading"].as_array().unwrap();
    assert_eq!(rows[0]["status"], "delivered");
    for row in &rows[1..] {
        assert_eq!(row["code"], "incoherent-source");
        assert!(row.get("text").is_none());
    }
    assert_eq!(
        fs::read_to_string(fixture.root.path().join("budget-calls")).unwrap(),
        "read\n"
    );
}

#[test]
fn context_does_not_switch_readers_when_a_native_singleton_reports_a_limit() {
    let fixture = Fixture::new();
    let output = report(fixture.interpose(
        &mut fixture.flags("invoice.planning", "EXPORT-2", true),
        r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        /usr/bin/tee -a ../limited-requests | "$CENTIMANE_TEST_NATIVE_OKF" "$@" --passage-bytes 1
        exit $?
        ;;
    *" show /contracts/csv "*|*" show /contracts/columns --body "*)
        printf '%s\n' "$*" >> ../unexpected-legacy
        ;;
esac
"#,
    ));
    assert_eq!(output["scope"]["complete"], false);
    let rows = output["result"]["context"]["reading"].as_array().unwrap();
    for row in &rows[..3] {
        assert_eq!(row["code"], "incomplete-content");
        // The native limit diagnostic is kept; surrounding framing may vary.
        assert!(
            row["reason"]
                .as_str()
                .unwrap()
                .contains("passage_bytes limit reached"),
            "{row}"
        );
        assert!(row.get("text").is_none());
    }
    assert_eq!(rows[3]["status"], "delivered");
    let requests = fs::read_to_string(fixture.root.path().join("limited-requests")).unwrap();
    let payloads: Vec<Value> = serde_json::Deserializer::from_str(&requests)
        .into_iter()
        .map(Result::unwrap)
        .collect();
    assert_eq!(payloads.len(), 3);
    assert_eq!(payloads[0]["reads"].as_array().unwrap().len(), 2);
    for (index, payload) in payloads[1..].iter().enumerate() {
        assert_eq!(payload["reads"], json!([payloads[0]["reads"][index]]));
    }
    assert!(!fixture.root.path().join("unexpected-legacy").exists());
}

#[test]
fn context_preserves_sections_from_documents_beyond_exact_source_and_encoded_limits() {
    let fixture = Fixture::new();
    let source = fixture.cwd.join("product/contracts/csv.md");
    let mut source_text = fs::read_to_string(&source).unwrap();
    source_text.push_str(&"x".repeat(33 * 1024 * 1024));
    fs::write(source, source_text).unwrap();
    let encoded = fixture.cwd.join("product/contracts/columns.md");
    let mut encoded_text = fs::read_to_string(&encoded).unwrap();
    encoded_text.push_str(&"\u{1}".repeat(6 * 1024 * 1024));
    fs::write(encoded, encoded_text).unwrap();
    let output = report(fixture.interpose(
        &mut fixture.flags("invoice.planning", "EXPORT-2", true),
        r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        printf 'read\n' >> ../unexpected-batch
        ;;
    *" show /contracts/csv --section "*|*" show /contracts/columns --body "*)
        printf 'show\n' >> ../compatible-passage-calls
        ;;
esac
"#,
    ));
    assert_eq!(output["scope"]["complete"], true);
    let rows = output["result"]["context"]["reading"].as_array().unwrap();
    assert_eq!(
        rows[0]["text"],
        "## Empty exports\n\nEmit the header row even when there are no invoices.\n\n"
    );
    assert_eq!(rows[1]["text"], rows[0]["text"]);
    assert!(
        rows[2]["text"]
            .as_str()
            .unwrap()
            .ends_with(&"\u{1}".repeat(6 * 1024 * 1024))
    );
    assert_eq!(
        fs::read_to_string(fixture.root.path().join("compatible-passage-calls")).unwrap(),
        "show\nshow\n",
    );
    assert!(!fixture.root.path().join("unexpected-batch").exists());
}

#[test]
fn context_follows_record_moves_and_reassesses_nested_reading_locators() {
    let fixture = Fixture::new();
    let moved = "/increments/export/tasks/EXPORT-2-current";
    fixture.okf("invoice.planning", &["mv", INVOICE, moved]);
    let invoice = || fixture.json_report("invoice.planning", "EXPORT-2");
    let original = invoice();
    assert_eq!(original["result"]["selection"]["record"]["id"], moved);
    let exact = fixture.json_report("invoice.planning", moved);
    assert_eq!(exact["result"]["context"], original["result"]["context"]);
    let old = fixture.json_report("invoice.planning", INVOICE);
    assert_eq!(old["result"]["selection"]["status"], "not-found");

    let backlinks = fixture.ndjson(
        "invoice.product",
        &[
            "backlinks",
            "/contracts/csv",
            "--scope-bundle",
            "invoice.planning",
            "--full-scan",
            "--json",
        ],
    );
    assert_eq!(
        backlinks
            .iter()
            .find(|row| row["kind"] == "relationship-query-summary")
            .unwrap()["total_matches"],
        0
    );
    fixture.okf(
        "invoice.product",
        &[
            "mv",
            "/contracts/csv",
            "/contracts/invoice-csv",
            "--scope-bundle",
            "invoice.planning",
        ],
    );
    let impact = |locator: &str| {
        let result = fixture.ndjson(
            "invoice.planning",
            &[
                "search",
                "--facet-filter",
                &format!("reading[].concept = \"{locator}\""),
                "--full-scan",
                "--json",
            ],
        );
        let summary = result
            .iter()
            .find(|row| row["kind"] == "query-summary")
            .unwrap();
        assert_eq!(summary["scan_complete"], true);
        assert_eq!(summary["total_matches"], 1);
        assert!(result.iter().any(|row| row["id"] == moved));
    };
    impact("okf://invoice.product/contracts/csv");
    let stale = invoice();
    assert_eq!(
        stale["result"]["context"]["reading"][0]["code"],
        "concept-unavailable"
    );
    let updated = INVOICE_READING.replace(
        "okf://invoice.product/contracts/csv",
        "okf://invoice.product/contracts/invoice-csv",
    );
    fixture.okf(
        "invoice.planning",
        &["edit", moved, "--set-yaml", &format!("reading={updated}")],
    );
    let current = invoice();
    for index in 0..4 {
        for field in ["text", "purpose", "heading"] {
            assert_eq!(
                current["result"]["context"]["reading"][index][field],
                original["result"]["context"]["reading"][index][field]
            );
        }
    }
    assert_eq!(
        current["result"]["context"]["reading"][0]["source"]["id"],
        "/contracts/invoice-csv"
    );
    fixture.okf(
        "invoice.product",
        &[
            "rm",
            "/contracts/invoice-csv",
            "--scope-bundle",
            "invoice.planning",
        ],
    );
    impact("okf://invoice.product/contracts/invoice-csv");
    let removed = invoice();
    assert_eq!(
        removed["result"]["context"]["reading"][0]["code"],
        "concept-unavailable"
    );
    assert_eq!(
        removed["result"]["context"]["reading"][3]["status"],
        "delivered"
    );
}

#[test]
fn context_withholds_changed_native_baselines_in_both_formats() {
    for (trigger, mutation) in [
        ("read --from -", "product/contracts/csv.md"),
        (
            "search",
            "invoice/increments/export/tasks/EXPORT-2-write-csv.md",
        ),
    ] {
        for json in [false, true] {
            let fixture = Fixture::new();
            let output = fixture.interpose(
                &mut fixture.flags("invoice.planning", "EXPORT-2", json),
                &format!(
                    r#"
case " $* " in
    *" {trigger} "*)
        "$CENTIMANE_TEST_NATIVE_OKF" "$@"
        printf '\nInterposed mutation.\n' >> {mutation}
        exit 0
        ;;
esac
"#
                ),
            );
            assert!(
                fs::read_to_string(fixture.cwd.join(mutation))
                    .unwrap()
                    .contains("Interposed mutation.")
            );
            if json {
                let result = report(output);
                assert_eq!(result["scope"]["complete"], false);
                let selection = &result["result"]["selection"];
                if trigger == "search" {
                    assert_eq!(selection["status"], "unresolved");
                    assert!(result["result"].get("context").is_none());
                } else {
                    assert_eq!(selection["status"], "resolved");
                    let rows = result["result"]["context"]["reading"].as_array().unwrap();
                    for row in &rows[..3] {
                        assert_eq!(row["code"], "incoherent-source");
                        assert!(row.get("text").is_none());
                    }
                    assert_eq!(rows[3]["status"], "delivered");
                }
            } else {
                let text = delivered(output);
                assert!(
                    text.contains("Scope incomplete") && text.contains("baseline changed"),
                    "{text}"
                );
                assert!(!text.contains("Emit the header row"));
                if trigger == "search" {
                    assert!(text.contains("Selection unresolved"));
                    assert!(!text.contains("write_invoice_csv"));
                    assert!(!text.contains("Write CRLF"));
                } else {
                    assert!(text.contains("incoherent-source"));
                    assert!(text.contains("Write CRLF"));
                }
            }
        }
    }
}

#[test]
fn context_rejects_invalid_requests_and_reports_stdout_failure() {
    let fixture = Fixture::new();
    for output in [
        fixture
            .context(&[
                "--bundle-id",
                "invoice.planning",
                "--request",
                "-",
                "--json",
            ])
            .output()
            .unwrap(),
        with_stdin(fixture.context(&["--request", "-", "--json"]), b"{}"),
    ] {
        assert_status(&output, 2);
        assert!(output.stdout.is_empty());
        assert!(output.stderr.starts_with(b"centimane: "));
    }
    // Close the peer so that the child observes a real EPIPE on stdout.
    let (socket, peer) = UnixStream::pair().unwrap();
    drop(peer);
    let output = fixture
        .flags("invoice.planning", "EXPORT-2", true)
        .stdout(Stdio::from(OwnedFd::from(socket)))
        .output()
        .unwrap();
    assert_status(&output, 1);
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot write standard output"));
}

const GUIDE: &str = "/guides/export";
const NAMING: &str = "/guides/naming";
const NAMING_HEADING: [&str; 2] = ["Naming guide", "Bob's column names"];

/// Declare a short heading, a large whole body and a large heading whose path needs quoting.
fn presentation_fixture() -> Fixture {
    let fixture = Fixture::new();
    let guide: String = (1..=600)
        .map(|line| format!("Column {line} keeps its exported name.\n"))
        .collect();
    let naming: String = (1..=300)
        .map(|line| format!("Name column {line} after its source field.\n"))
        .collect();
    for (id, title, body) in [
        (GUIDE, "Export guide", format!("# Export guide\n\n{guide}")),
        (
            NAMING,
            "Naming guide",
            format!("# Naming guide\n\n## Bob's column names\n\n{naming}\n## Other\n\nShort.\n"),
        ),
    ] {
        fixture.okf(
            "invoice.product",
            &[
                "add",
                id,
                "--type",
                "Specification",
                "--title",
                title,
                "--body",
                &body,
            ],
        );
    }
    let reading = r#"
- concept: okf://invoice.product/contracts/csv
  heading:
  - Invoice CSV
  - Empty exports
  purpose: Determine the zero-invoice output.
- concept: okf://invoice.product/guides/export
  purpose: Follow the column conventions.
- concept: okf://invoice.product/guides/naming
  heading:
  - Naming guide
  - Bob's column names
  purpose: Name the columns.
- concept: okf://invoice.product/contracts/csv
  heading:
  - Invoice CSV
  - Empty exports
  purpose: Reject empty output in the regression.
"#;
    fixture.okf(
        "invoice.planning",
        &["edit", INVOICE, "--set-yaml", &format!("reading={reading}")],
    );
    fixture
}

/// Run a rendered command line with a POSIX shell in the invocation directory.
fn run_rendered(fixture: &Fixture, line: &str) -> String {
    delivered(
        fixture
            .command("/bin/sh")
            .args(["-c", line])
            .output()
            .unwrap(),
    )
}

/// The command on a deferred row's entry line.
fn read_command(text: &str, row: usize) -> &str {
    let start = text.find(&format!("\n[{row}] okf://")).unwrap();
    text[start..]
        .lines()
        .find_map(|line| line.split_once(" · Read: ").map(|(_, command)| command))
        .unwrap()
}

#[test]
fn context_text_defers_large_passages_with_commands_that_return_the_json_text() {
    let fixture = presentation_fixture();
    let json = fixture.json_report("invoice.planning", "EXPORT-2");
    assert_eq!(json["scope"]["complete"], true);
    let context = &json["result"]["context"];
    assert_eq!(context["reading_status"], "complete");
    let rows = context["reading"].as_array().unwrap();
    let text_of = |row: usize| rows[row]["text"].as_str().unwrap();
    for (index, row) in rows.iter().enumerate() {
        // The JSON report keeps its fields and carries every passage whole.
        let mut keys: Vec<&str> = row
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        let expected: &[&str] = if index == 1 {
            &["concept", "purpose", "source", "status", "text"]
        } else {
            &["concept", "heading", "purpose", "source", "status", "text"]
        };
        assert_eq!(keys, expected);
        assert_eq!(row["status"], "delivered");
    }
    let (short, guide, naming) = (text_of(0), text_of(1), text_of(2));
    assert!(short.len() <= 8192 && guide.len() > 8192 && naming.len() > 8192);
    assert!(naming.starts_with("## Bob's column names\n") && !naming.contains("## Other"));

    let text = fixture.text_report("invoice.planning", "EXPORT-2");
    let index = format!(
        "Reading complete for EXPORT-2 · 4 declared · 4 resolved · 0 unavailable\n\
         Text shows 2 readings inline ({} bytes) and defers 2 · passage limit 8192 bytes · report target 24000 characters\n\
         Deferred text is read from its source when retrieved; use --full or --json for the examined text.\n\
         A Read command with --outline in place of --body or --section and its path lists the concept's headings.\n\
         [1] inline · {} bytes · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports\n\
         [2] deferred · {} bytes · okf://invoice.product/guides/export · whole body\n\
         [3] deferred · {} bytes · okf://invoice.product/guides/naming · Naming guide / Bob's column names\n\
         [4] inline · repeats [1] · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports\n\n",
        short.len(),
        short.len(),
        guide.len(),
        naming.len(),
    );
    assert!(text.contains(&index), "{text}");
    assert!(text.find(&index).unwrap() < text.find("Use write_invoice_csv").unwrap());
    for (row, purpose, body, selection, read) in [
        (
            2,
            "Follow the column conventions.",
            guide,
            "whole body",
            format!("okf --bundle-id invoice.product show {GUIDE} --body"),
        ),
        (
            3,
            "Name the columns.",
            naming,
            "Naming guide / Bob's column names",
            format!(
                r#"okf --bundle-id invoice.product show {NAMING} --section '["Naming guide","Bob'\''s column names"]'"#
            ),
        ),
    ] {
        let id = if row == 2 { GUIDE } else { NAMING };
        assert!(text.contains(&format!(
            "\n[{row}] okf://invoice.product{id} · {selection} · working tree\n\
             {purpose}\n\
             Deferred · {} bytes · passage limit · Read: {read}\n\n",
            body.len(),
        )));
        assert!(!text.contains(body));
        let command = read_command(&text, row);
        assert_eq!(command, read);
        assert_eq!(run_rendered(&fixture, command), body);
        // The summary's instruction: --outline in place of --body or --section and its path.
        let selector = command
            .split_once(" --body")
            .or_else(|| command.split_once(" --section "))
            .unwrap()
            .0;
        let outline = run_rendered(&fixture, &format!("{selector} --outline"));
        assert!(outline.contains(if row == 2 {
            "# Export guide"
        } else {
            "## Bob's column names"
        }));
    }
    assert!(text.contains(
        "\n[4] okf://invoice.product/contracts/csv · Invoice CSV / Empty exports · invoice.product:/contracts/csv · working tree\n\
         Reject empty output in the regression.\n\
         Text shown at [1]\n"
    ));
    assert_eq!(text.matches(short).count(), 1);
    assert!(text.ends_with(
        "\nEnd of WorkItem context for EXPORT-2 · 2 inline · 2 deferred · 0 unavailable\n"
    ));
    assert!(text.chars().count() <= 24000);

    // --full shows every passage inline from either input form and leaves JSON unchanged.
    let request = serde_json::to_vec(&json!({
        "operation": "context",
        "scope": [{"bundle": "invoice.planning"}],
        "input": {"record": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"}},
    }))
    .unwrap();
    fs::write(fixture.cwd.join("request.json"), &request).unwrap();
    let full = delivered(
        fixture
            .flags("invoice.planning", "EXPORT-2", false)
            .arg("--full")
            .output()
            .unwrap(),
    );
    assert_eq!(
        delivered(
            fixture
                .context(&["--request", "request.json", "--full"])
                .output()
                .unwrap()
        ),
        full
    );
    assert_eq!(
        delivered(with_stdin(
            fixture.context(&["--request", "-", "--full"]),
            &request
        )),
        full
    );
    assert!(full.contains(&format!(
        "Text shows 4 readings inline ({} bytes) and defers 0 · passage limits off (--full)\n",
        short.len() + guide.len() + naming.len()
    )));
    for body in [short, guide, naming] {
        assert_eq!(full.matches(body).count(), 1);
    }
    assert!(!full.contains("Deferred") && !full.contains("Read: "));
    assert!(full.ends_with("· 4 inline · 0 deferred · 0 unavailable\n"));
    assert_eq!(fixture.json_report("invoice.planning", "EXPORT-2"), json);

    for output in [
        fixture
            .flags("invoice.planning", "EXPORT-2", true)
            .arg("--full")
            .output()
            .unwrap(),
        fixture
            .context(&["--request", "request.json", "--full", "--json"])
            .output()
            .unwrap(),
        with_stdin(
            fixture.context(&["--request", "-", "--json", "--full"]),
            &request,
        ),
    ] {
        assert_status(&output, 2);
        assert!(output.stdout.is_empty());
        let diagnostic = String::from_utf8(output.stderr).unwrap();
        assert!(diagnostic.starts_with("centimane: ") && diagnostic.contains("--full"));
    }
}

#[test]
fn native_bundle_revision_reads_the_examined_text_after_a_working_tree_edit() {
    // OKF accepts Git registrations only from https:// or ssh:// URLs, so a fixture cannot make
    // Centimane examine a pinned source. Check the rendered revision form against native OKF.
    let fixture = presentation_fixture();
    let examined = fixture.json_report("invoice.planning", "EXPORT-2");
    let examined = examined["result"]["context"]["reading"][2]["text"]
        .as_str()
        .unwrap()
        .to_owned();
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "-A"]);
    fixture.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "Examined sources",
    ]);
    let revision = String::from_utf8(fixture.git(&["rev-parse", "HEAD"])).unwrap();
    let revision = revision.trim();
    assert_eq!(revision.len(), 40);
    let source = fixture.cwd.join("product/guides/naming.md");
    let edited = fs::read_to_string(&source)
        .unwrap()
        .replace("Name column 1 after", "Rename column 1 after");
    fs::write(&source, edited).unwrap();
    let heading = serde_json::to_string(&NAMING_HEADING).unwrap();
    assert_eq!(heading, r#"["Naming guide","Bob's column names"]"#);
    let quoted = r#"'["Naming guide","Bob'\''s column names"]'"#;
    let current = run_rendered(
        &fixture,
        &format!("okf --bundle-id invoice.product show {NAMING} --section {quoted}"),
    );
    assert_ne!(current, examined);
    let pinned = run_rendered(
        &fixture,
        &format!(
            "okf --bundle-id invoice.product show {NAMING} --section {quoted} --bundle-revision invoice.product={revision}"
        ),
    );
    assert_eq!(pinned, examined);
    let outline = run_rendered(
        &fixture,
        &format!(
            "okf --bundle-id invoice.product show {NAMING} --outline --bundle-revision invoice.product={revision}"
        ),
    );
    assert!(outline.contains("## Bob's column names"));
}
