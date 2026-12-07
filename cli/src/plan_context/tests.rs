use super::TextPresentation::{Bounded, Full};
use super::{PASSAGE_LIMIT, REPORT_TARGET, compile_context, format_context};
use serde_json::{Value, json};

const BODY: &str = "# Export invoice CSV\n\nUpdate `write_invoice_csv` in `src/export/csv.rs`.\nUse `tests/export_csv.rs` to expect `Invoice\\r\\n` with zero rows.\n";
const EMPTY_EXPORTS: &str = "## Empty exports\n\nEmit the header even when there are no invoices.\nSee the [CSV reference](csv.md).\n";
const LINE_ENDINGS: &str = "## Line endings\n\nWrite CRLF after every record.\n";
const REVISION: &str = "b12a34b12a34b12a34b12a34b12a34b12a34b12a";

fn invoice() -> Value {
    json!({
        "scope": {
            "requested": [
                {"bundle": "invoice.planning"},
                {"bundle": "invoice.product"},
                {"bundle": "shared.formats", "revision": REVISION}
            ],
            "examined": [
                {"bundle": "invoice.planning", "working_tree": true},
                {"bundle": "invoice.product", "working_tree": true},
                {"bundle": "shared.formats", "revision": REVISION}
            ],
            "unavailable": [],
            "complete": true
        },
        "selection": {
            "selector": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"},
            "status": "resolved",
            "record": {"bundle": "invoice.planning", "id": "/increments/export/tasks/EXPORT-2-write-csv"},
            "planning_id": "EXPORT-2"
        },
        "brief": {
            "body": BODY,
            "specifications": [{"bundle": "invoice.product", "id": "/specifications/invoice-export"}],
            "prerequisites": [{
                "record": {"bundle": "invoice.planning", "id": "/increments/export/tasks/EXPORT-1-csv-columns"},
                "planning_id": "EXPORT-1",
                "disposition": "unmet",
                "reason": "The column list is still planned."
            }],
            "write_resources": ["src/export/csv.rs"]
        },
        "reading": [
            {
                "declared": {
                    "concept": "okf://invoice.product/contracts/csv",
                    "heading": ["Invoice CSV", "Empty exports"],
                    "purpose": "Identify the bytes to emit for an export with no rows."
                },
                "passage": {
                    "status": "delivered",
                    "source": {"bundle": "invoice.product", "id": "/contracts/csv", "working_tree": true},
                    "text": EMPTY_EXPORTS
                }
            },
            {
                "declared": {
                    "concept": "okf://shared.formats/reference/csv",
                    "heading": ["CSV conventions", "Line endings"],
                    "purpose": "Match the test fixture's record terminator."
                },
                "passage": {
                    "status": "delivered",
                    "source": {"bundle": "shared.formats", "id": "/reference/csv", "revision": REVISION},
                    "text": LINE_ENDINGS
                }
            }
        ]
    })
}

#[test]
fn renders_the_same_brief_and_ordered_passages_in_both_formats() {
    let acquired = invoice();
    let report = compile_context(acquired.clone()).unwrap();
    assert_eq!(report["operation"], "context");
    assert_eq!(report["scope"], acquired["scope"]);
    assert_eq!(report["result"]["selection"], acquired["selection"]);
    let context = &report["result"]["context"];
    assert_eq!(context["brief"], acquired["brief"]);
    assert_eq!(context["reading_status"], "complete");
    assert_eq!(
        context["reading"],
        json!([
            {
                "concept": "okf://invoice.product/contracts/csv",
                "heading": ["Invoice CSV", "Empty exports"],
                "purpose": "Identify the bytes to emit for an export with no rows.",
                "status": "delivered",
                "source": {"bundle": "invoice.product", "id": "/contracts/csv", "working_tree": true},
                "text": EMPTY_EXPORTS
            },
            {
                "concept": "okf://shared.formats/reference/csv",
                "heading": ["CSV conventions", "Line endings"],
                "purpose": "Match the test fixture's record terminator.",
                "status": "delivered",
                "source": {"bundle": "shared.formats", "id": "/reference/csv", "revision": REVISION},
                "text": LINE_ENDINGS
            }
        ])
    );
    let text = format_context(&report, Bounded).unwrap();
    for expected in [
        "Scope complete",
        "Examined invoice.planning · working tree",
        "okf://invoice.planning/increments/export/tasks/EXPORT-2-write-csv · EXPORT-2",
        BODY,
        "okf://invoice.product/specifications/invoice-export",
        "okf://invoice.planning/increments/export/tasks/EXPORT-1-csv-columns · EXPORT-1 · unmet · The column list is still planned.",
        "src/export/csv.rs",
        "Reading complete for EXPORT-2",
        "okf://invoice.product/contracts/csv · Invoice CSV / Empty exports",
        "invoice.product:/contracts/csv · working tree",
        "Identify the bytes to emit for an export with no rows.",
        EMPTY_EXPORTS,
        "okf://shared.formats/reference/csv · CSV conventions / Line endings",
        &format!("shared.formats:/reference/csv · {REVISION}"),
        "Match the test fixture's record terminator.",
        LINE_ENDINGS,
    ] {
        assert!(text.contains(expected), "expected {expected:?} in {text}");
    }
    assert!(text.find(EMPTY_EXPORTS).unwrap() < text.find(LINE_ENDINGS).unwrap());
}

#[test]
fn reports_unavailable_heading_and_keeps_verified_markdown() {
    let mut acquired = invoice();
    acquired["reading"][1]["passage"] = json!({
        "status": "unavailable",
        "code": "heading-unavailable",
        "reason": "The declared heading was renamed."
    });
    let report = compile_context(acquired).unwrap();
    let context = &report["result"]["context"];
    assert_eq!(report["scope"]["complete"], false);
    assert_eq!(context["reading_status"], "incomplete");
    assert_eq!(context["reading"][0]["text"], EMPTY_EXPORTS);
    assert_eq!(
        context["reading"][1],
        json!({
            "concept": "okf://shared.formats/reference/csv",
            "heading": ["CSV conventions", "Line endings"],
            "purpose": "Match the test fixture's record terminator.",
            "status": "unavailable",
            "code": "heading-unavailable",
            "reason": "The declared heading was renamed."
        })
    );
    let text = format_context(&report, Bounded).unwrap();
    for expected in [
        BODY,
        EMPTY_EXPORTS,
        "Identify the bytes to emit for an export with no rows.",
        "okf://shared.formats/reference/csv · CSV conventions / Line endings",
        "Match the test fixture's record terminator.",
        "Unavailable · heading-unavailable · The declared heading was renamed.",
        "Scope incomplete",
        "Reading incomplete for EXPORT-2",
    ] {
        assert!(text.contains(expected), "expected {expected:?} in {text}");
    }
    assert!(!text.contains(LINE_ENDINGS));
}

#[test]
fn keeps_a_verified_bundle_when_another_bundle_changes() {
    let mut acquired = invoice();
    acquired["scope"]["examined"]
        .as_array_mut()
        .unwrap()
        .remove(1);
    let reason = "The source digest changed during acquisition.";
    acquired["scope"]["unavailable"] = json!([{"bundle": "invoice.product", "reason": reason}]);
    acquired["scope"]["complete"] = json!(false);
    acquired["reading"][0]["passage"] = json!({
        "status": "unavailable",
        "code": "incoherent-source",
        "reason": reason
    });
    let report = compile_context(acquired.clone()).unwrap();
    assert_eq!(report["scope"], acquired["scope"]);
    let context = &report["result"]["context"];
    assert_eq!(context["reading_status"], "incomplete");
    assert_eq!(context["reading"][0]["code"], "incoherent-source");
    assert!(context["reading"][0].get("text").is_none());
    assert_eq!(context["reading"][1]["text"], LINE_ENDINGS);
    let text = format_context(&report, Bounded).unwrap();
    assert!(text.contains("Unavailable invoice.product"));
    assert!(text.contains(reason));
    assert!(text.contains(LINE_ENDINGS));
    assert!(!text.contains(EMPTY_EXPORTS));
}

#[test]
fn keeps_each_declaration_and_projects_malformed_rows() {
    let mut acquired = invoice();
    let mut duplicate = acquired["reading"][0].clone();
    duplicate["declared"]["purpose"] = json!("Check the empty-export regression.");
    acquired["reading"].as_array_mut().unwrap().extend([
        duplicate,
        json!({
            "declared": {"concept": "okf://shared.formats/reference/csv", "heading": []},
            "malformed": true
        }),
    ]);

    let report = compile_context(acquired).unwrap();
    let rows = report["result"]["context"]["reading"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["concept"], rows[2]["concept"]);
    assert_eq!(rows[0]["text"], rows[2]["text"]);
    assert_ne!(rows[0]["purpose"], rows[2]["purpose"]);
    assert_eq!(rows[3]["concept"], "okf://shared.formats/reference/csv");
    assert_eq!(rows[3]["heading"], json!([]));
    assert_eq!(rows[3]["status"], "unavailable");
    assert_eq!(rows[3]["code"], "malformed-reading");
    assert!(rows[3].get("text").is_none());
    assert!(rows[3].get("source").is_none());
    assert!(rows[3].get("malformed").is_none());
    let text = format_context(&report, Bounded).unwrap();
    // The repeated selection shows its text once and keeps both purposes.
    assert_eq!(text.matches(EMPTY_EXPORTS).count(), 1);
    assert!(text.contains("Identify the bytes to emit for an export with no rows."));
    assert!(text.contains(
        "[3] okf://invoice.product/contracts/csv · Invoice CSV / Empty exports · invoice.product:/contracts/csv · working tree\n\
         Check the empty-export regression.\n\
         Text shown at [1]\n"
    ));
    assert!(text.contains(
        "[4] unavailable · malformed-reading · okf://shared.formats/reference/csv · []\n"
    ));
    assert!(text.contains(
        "\n[4] okf://shared.formats/reference/csv · []\nUnavailable · malformed-reading"
    ));
    assert!(text.contains(
        "End of WorkItem context for EXPORT-2 · 3 inline · 0 deferred · 1 unavailable\n"
    ));
}

#[test]
fn distinguishes_a_malformed_list_from_a_missing_internal_outcome() {
    let mut acquired = invoice();
    let declared = acquired["reading"][0]["declared"].clone();
    acquired["scope"]["complete"] = json!(false);
    acquired["reading"] = json!([{"declared": declared, "malformed": true}]);

    let report = compile_context(acquired.clone()).unwrap();
    let context = &report["result"]["context"];
    assert_eq!(context["reading_status"], "incomplete");
    assert_eq!(context["reading"][0]["concept"], declared["concept"]);
    assert_eq!(context["reading"][0]["purpose"], declared["purpose"]);
    assert_eq!(context["reading"][0]["heading"], declared["heading"]);
    assert_eq!(context["reading"][0]["code"], "malformed-reading");
    assert!(context["reading"][0].get("malformed").is_none());
    let text = format_context(&report, Bounded).unwrap();
    assert!(text.contains("Unavailable · malformed-reading"));
    assert!(!text.contains(EMPTY_EXPORTS));

    acquired["reading"][0]
        .as_object_mut()
        .unwrap()
        .remove("malformed");
    assert!(compile_context(acquired).is_err());
}

#[test]
fn distinguishes_undeclared_and_empty_reading_and_preserves_acquisition_findings() {
    let mut acquired = invoice();
    acquired["brief"]
        .as_object_mut()
        .unwrap()
        .remove("write_resources");
    acquired.as_object_mut().unwrap().remove("reading");
    let undeclared = compile_context(acquired.clone()).unwrap();
    let context = &undeclared["result"]["context"];
    assert_eq!(context["reading_status"], "undeclared");
    assert_eq!(context["reading"], json!([]));
    assert!(context["brief"].get("write_resources").is_none());
    assert_eq!(undeclared["scope"]["complete"], true);
    let text = format_context(&undeclared, Bounded).unwrap();
    assert!(text.contains(
        "\nReading undeclared for EXPORT-2 · 0 declared · 0 resolved · 0 unavailable\n\
         Text shows 0 readings inline (0 bytes) and defers 0 · passage limit 8192 bytes · report target 24000 characters\n\n"
    ));
    assert!(text.contains("Expected write resources\nUnassessed"));
    assert!(!text.contains("Readings"));
    assert!(text.ends_with(
        "\nEnd of WorkItem context for EXPORT-2 · 0 inline · 0 deferred · 0 unavailable\n"
    ));

    acquired["brief"]["prerequisites"][0]["disposition"] = json!("unknown");
    acquired["brief"]["findings"] = json!([{
        "code": "required-outcome-unconfirmed",
        "reason": "The cancelled item does not establish delivery.",
        "record": {"bundle": "invoice.planning", "id": "/increments/export/tasks/EXPORT-1-csv-columns"}
    }]);
    acquired["scope"]["complete"] = json!(false);
    acquired["brief"]["write_resources"] = json!([]);
    acquired["reading"] = json!([]);
    let empty = compile_context(acquired.clone()).unwrap();
    let context = &empty["result"]["context"];
    assert_eq!(context["reading_status"], "complete");
    assert_eq!(context["reading"], json!([]));
    assert_eq!(context["brief"], acquired["brief"]);
    assert_eq!(empty["scope"]["complete"], false);
    let text = format_context(&empty, Bounded).unwrap();
    assert!(
        text.contains("Reading complete for EXPORT-2 · 0 declared · 0 resolved · 0 unavailable")
    );
    assert!(text.ends_with(
        "\nEnd of WorkItem context for EXPORT-2 · 0 inline · 0 deferred · 0 unavailable\n"
    ));
    assert!(text.contains("Expected write resources\nNone (explicit read-only scope)"));
    assert!(text.contains("The cancelled item does not establish delivery."));
}

#[test]
fn withholds_context_for_unverified_planning_selection() {
    let mut acquired = invoice();
    acquired["scope"] = json!({
        "requested": [{"bundle": "invoice.planning"}],
        "examined": [],
        "unavailable": [{
            "bundle": "invoice.planning",
            "reason": "The Planning digest changed."
        }],
        "complete": false
    });
    acquired["selection"] = json!({
        "selector": acquired["selection"]["selector"],
        "status": "unresolved",
        "reason": "Could not verify the Planning baseline."
    });
    let report = compile_context(acquired.clone()).unwrap();
    assert_eq!(
        report["result"],
        json!({"selection": acquired["selection"]})
    );
    let text = format_context(&report, Bounded).unwrap();
    assert!(text.contains("Scope incomplete"));
    assert!(text.contains("Unavailable invoice.planning · The Planning digest changed."));
    assert!(text.contains("Selection unresolved · Could not verify the Planning baseline."));
    assert!(text.ends_with("\n\nEnd of WorkItem context for EXPORT-2 · selection unresolved\n"));
    for withheld in [
        BODY,
        EMPTY_EXPORTS,
        LINE_ENDINGS,
        "Match the test fixture",
        "invoice.product",
        "shared.formats",
    ] {
        assert!(
            !text.contains(withheld),
            "unexpected {withheld:?} in {text}"
        );
    }
}

#[test]
fn rejects_invalid_internal_payloads() {
    assert!(compile_context(json!(["wrong shape"])).is_err());
    let mut acquired = invoice();
    acquired["reading"][0]["passage"]["source"]
        .as_object_mut()
        .unwrap()
        .remove("working_tree");
    assert!(compile_context(acquired).is_err());
    let mut acquired = invoice();
    acquired["reading"][0] = json!({"passage": {"status": "delivered"}});
    assert!(compile_context(acquired).is_err());
    let mut acquired = invoice();
    acquired["reading"][0]["passage"]["source"]["id"] = json!("/contracts/other");
    assert!(compile_context(acquired).is_err());
    for marker in [json!(true), json!(false), json!(null), json!("true")] {
        let mut acquired = invoice();
        acquired["reading"][0]["malformed"] = marker;
        assert!(compile_context(acquired).is_err());
    }
}

const EXAMPLE_EMPTY: &str =
    "## Empty exports\n\nEmit the header row even when there are no invoices.\n";
const EXAMPLE_LINE_ENDINGS: &str = "## Line endings\n\nWrite CRLF after every record.\n";

/// Markdown of exactly `bytes` UTF-8 bytes and `lines` newline-terminated lines.
fn sized(header: &str, bytes: usize, lines: usize) -> String {
    let mut text = format!("{header}\n");
    let filler = lines - 1;
    let per_line = (bytes - text.len()) / filler;
    for line in 0..filler {
        let length = if line + 1 == filler {
            bytes - text.len()
        } else {
            per_line
        };
        text.push_str(&"x".repeat(length - 1));
        text.push('\n');
    }
    assert_eq!((text.len(), text.lines().count()), (bytes, lines));
    text
}

fn declared(concept: &str, heading: Option<&[&str]>, purpose: &str) -> Value {
    let mut declared = json!({"concept": concept, "purpose": purpose});
    if let Some(heading) = heading {
        declared["heading"] = json!(heading);
    }
    declared
}

fn delivered(concept: &str, heading: Option<&[&str]>, purpose: &str, text: &str) -> Value {
    let (bundle, id) = concept
        .strip_prefix("okf://")
        .and_then(|rest| rest.split_once('/'))
        .unwrap();
    json!({
        "declared": declared(concept, heading, purpose),
        "passage": {
            "status": "delivered",
            "source": {"bundle": bundle, "id": format!("/{id}"), "working_tree": true},
            "text": text
        }
    })
}

/// The acquired invoice context with the given reading entries.
fn invoice_with(reading: Vec<Value>) -> Value {
    let mut acquired = invoice();
    acquired["scope"] = json!({
        "requested": [
            {"bundle": "invoice.planning"},
            {"bundle": "invoice.product"},
            {"bundle": "shared.formats"}
        ],
        "examined": [
            {"bundle": "invoice.planning", "working_tree": true},
            {"bundle": "invoice.product", "working_tree": true},
            {"bundle": "shared.formats", "working_tree": true}
        ],
        "unavailable": [],
        "complete": true
    });
    acquired["brief"] = json!({
        "body": "Add a regression for an empty export in tests/export_csv.rs and fix write_invoice_csv.",
        "specifications": [{"bundle": "invoice.product", "id": "/contracts/csv"}],
        "prerequisites": [],
        "write_resources": ["src/export/csv.rs", "tests/export_csv.rs"]
    });
    acquired["reading"] = json!(reading);
    acquired
}

fn design_example() -> (Value, String) {
    let guide = sized("# Export guide", 40213, 512);
    let empty = Some(&["Invoice CSV", "Empty exports"][..]);
    let acquired = invoice_with(vec![
        delivered(
            "okf://invoice.product/contracts/csv",
            empty,
            "Identify the bytes to emit for an export with no rows.",
            EXAMPLE_EMPTY,
        ),
        delivered(
            "okf://invoice.product/guides/export",
            None,
            "Follow the guide's column naming conventions.",
            &guide,
        ),
        delivered(
            "okf://shared.formats/reference/csv",
            Some(&["CSV conventions", "Line endings"]),
            "Match the test fixture's record terminator.",
            EXAMPLE_LINE_ENDINGS,
        ),
        delivered(
            "okf://invoice.product/contracts/csv",
            empty,
            "Confirm that the regression expects only the header row.",
            EXAMPLE_EMPTY,
        ),
        json!({
            "declared": declared(
                "okf://shared.formats/reference/csv",
                Some(&["CSV conventions", "Quoting"]),
                "Quote header cells consistently."
            ),
            "passage": {
                "status": "unavailable",
                "code": "heading-unavailable",
                "reason": "The heading path is absent from /reference/csv."
            }
        }),
    ]);
    (acquired, guide)
}

/// The default text report from the technical design's invoice example.
const DESIGN_REPORT: &str = "\
WorkItem context for invoice.planning · EXPORT-2
Scope incomplete
Requested invoice.planning
Requested invoice.product
Requested shared.formats
Examined invoice.planning · working tree
Examined invoice.product · working tree
Examined shared.formats · working tree

WorkItem okf://invoice.planning/increments/export/tasks/EXPORT-2-write-csv · EXPORT-2

Reading incomplete for EXPORT-2 · 5 declared · 4 resolved · 1 unavailable
Text shows 3 readings inline (119 bytes) and defers 1 · passage limit 8192 bytes · report target 24000 characters
Deferred text is read from its source when retrieved; use --full or --json for the examined text.
A Read command with --outline in place of --body or --section and its path lists the concept's headings.
[1] inline · 71 bytes · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports
[2] deferred · 40213 bytes · okf://invoice.product/guides/export · whole body
[3] inline · 48 bytes · okf://shared.formats/reference/csv · CSV conventions / Line endings
[4] inline · repeats [1] · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports
[5] unavailable · heading-unavailable · okf://shared.formats/reference/csv · CSV conventions / Quoting

Add a regression for an empty export in tests/export_csv.rs and fix write_invoice_csv.

Specifications
- okf://invoice.product/contracts/csv

Prerequisites
None

Expected write resources
- src/export/csv.rs
- tests/export_csv.rs

Readings

[1] okf://invoice.product/contracts/csv · Invoice CSV / Empty exports · invoice.product:/contracts/csv · working tree
Identify the bytes to emit for an export with no rows.

## Empty exports

Emit the header row even when there are no invoices.

[2] okf://invoice.product/guides/export · whole body · working tree
Follow the guide's column naming conventions.
Deferred · 40213 bytes · passage limit · Read: okf --bundle-id invoice.product show /guides/export --body

[3] okf://shared.formats/reference/csv · CSV conventions / Line endings · shared.formats:/reference/csv · working tree
Match the test fixture's record terminator.

## Line endings

Write CRLF after every record.

[4] okf://invoice.product/contracts/csv · Invoice CSV / Empty exports · invoice.product:/contracts/csv · working tree
Confirm that the regression expects only the header row.
Text shown at [1]

[5] okf://shared.formats/reference/csv · CSV conventions / Quoting
Quote header cells consistently.
Unavailable · heading-unavailable · The heading path is absent from /reference/csv.

End of WorkItem context for EXPORT-2 · 3 inline · 1 deferred · 1 unavailable
";

#[test]
fn renders_the_design_invoice_report_with_every_index_line_and_row() {
    let (acquired, guide) = design_example();
    let report = compile_context(acquired).unwrap();
    // Deferral is presentation only: JSON carries the whole guide and the deferred row is
    // delivered. Only the missing heading makes the reading incomplete.
    let context = &report["result"]["context"];
    assert_eq!(context["reading_status"], "incomplete");
    assert_eq!(context["reading"][1]["status"], "delivered");
    assert_eq!(context["reading"][1]["text"], guide.as_str());
    assert_eq!(context["reading"][3]["text"], EXAMPLE_EMPTY);
    assert_eq!(format_context(&report, Bounded).unwrap(), DESIGN_REPORT);
    assert!(DESIGN_REPORT.chars().count() <= REPORT_TARGET);
}

#[test]
fn full_presentation_shows_every_delivered_passage_inline() {
    let (acquired, guide) = design_example();
    let report = compile_context(acquired).unwrap();
    let text = format_context(&report, Full).unwrap();
    // The repeat of [1] counts as an inline row, so four rows are inline and none deferred.
    let summary = "\
Reading incomplete for EXPORT-2 · 5 declared · 4 resolved · 1 unavailable
Text shows 4 readings inline (40332 bytes) and defers 0 · passage limits off (--full)
";
    let index = "\
[1] inline · 71 bytes · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports
[2] inline · 40213 bytes · okf://invoice.product/guides/export · whole body
[3] inline · 48 bytes · okf://shared.formats/reference/csv · CSV conventions / Line endings
[4] inline · repeats [1] · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports
[5] unavailable · heading-unavailable · okf://shared.formats/reference/csv · CSV conventions / Quoting

";
    assert!(text.contains(&format!("{summary}{index}")), "{text}");
    assert!(!text.contains("Deferred"));
    assert!(!text.contains("Read:"));
    assert!(text.contains(&format!(
        "[2] okf://invoice.product/guides/export · whole body · invoice.product:/guides/export · working tree\n\
         Follow the guide's column naming conventions.\n\n{guide}\n[3] "
    )));
    assert_eq!(text.matches(EXAMPLE_EMPTY).count(), 1);
    assert!(text.ends_with(
        "\nEnd of WorkItem context for EXPORT-2 · 4 inline · 0 deferred · 1 unavailable\n"
    ));
}

#[test]
fn a_deferred_whole_body_keeps_the_reading_complete() {
    let guide = sized("# Export guide", 40213, 512);
    let acquired = invoice_with(vec![delivered(
        "okf://invoice.product/guides/export",
        None,
        "Follow the guide's column naming conventions.",
        &guide,
    )]);
    let report = compile_context(acquired).unwrap();
    assert_eq!(report["scope"]["complete"], true);
    assert_eq!(report["result"]["context"]["reading_status"], "complete");
    assert_eq!(
        report["result"]["context"]["reading"][0]["text"],
        guide.as_str()
    );
    let text = format_context(&report, Bounded).unwrap();
    assert!(text.contains(
        "Reading complete for EXPORT-2 · 1 declared · 1 resolved · 0 unavailable\n\
         Text shows 0 readings inline (0 bytes) and defers 1 · passage limit 8192 bytes · report target 24000 characters\n\
         Deferred text is read from its source when retrieved; use --full or --json for the examined text.\n\
         A Read command with --outline in place of --body or --section and its path lists the concept's headings.\n\
         [1] deferred · 40213 bytes · okf://invoice.product/guides/export · whole body\n\n"
    ));
    assert!(!text.contains("Unavailable"));
    assert!(text.ends_with(
        "\nEnd of WorkItem context for EXPORT-2 · 0 inline · 1 deferred · 0 unavailable\n"
    ));
}

#[test]
fn a_repeat_of_a_deferred_passage_is_deferred_and_counts_once() {
    let guide = sized("# Export guide", 40213, 512);
    let entry = || {
        delivered(
            "okf://invoice.product/guides/export",
            None,
            "Follow the guide's column naming conventions.",
            &guide,
        )
    };
    let report = compile_context(invoice_with(vec![entry(), entry()])).unwrap();
    let text = format_context(&report, Bounded).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    // The repeat counts as a deferred row, so both rows are counted; its text is fetched once.
    assert_eq!(text.matches("Read: ").count(), 1);
    for expected in [
        "[1] deferred · 40213 bytes · okf://invoice.product/guides/export · whole body",
        "[2] deferred · repeats [1] · okf://invoice.product/guides/export · whole body",
        "Deferred at [1]",
        "Text shows 0 readings inline (0 bytes) and defers 2 · passage limit 8192 bytes · report target 24000 characters",
        "End of WorkItem context for EXPORT-2 · 0 inline · 2 deferred · 0 unavailable",
    ] {
        assert!(lines.contains(&expected), "{expected}\n{text}");
    }
}

/// Render whole-body readings of the given sizes from distinct concepts.
fn sized_report(sizes: &[usize]) -> String {
    let texts: Vec<String> = sizes
        .iter()
        .enumerate()
        .map(|(index, size)| sized(&format!("# Part {}", index + 1), *size, 4))
        .collect();
    let reading = texts
        .iter()
        .enumerate()
        .map(|(index, text)| {
            delivered(
                &format!("okf://invoice.product/parts/p{}", index + 1),
                None,
                &format!("Read part {}.", index + 1),
                text,
            )
        })
        .collect();
    let report = compile_context(invoice_with(reading)).unwrap();
    let text = format_context(&report, Bounded).unwrap();
    for (index, passage) in texts.iter().enumerate() {
        let shown = text.contains(passage.as_str());
        let deferred = text.contains(&format!(
            "Read: okf --bundle-id invoice.product show /parts/p{} --body\n",
            index + 1
        ));
        // Each passage is either whole and inline or deferred with its command, never cut.
        assert!(shown != deferred, "row {} in {text}", index + 1);
    }
    text
}

#[test]
fn keeps_the_per_passage_limit_at_8192_bytes() {
    assert_eq!(PASSAGE_LIMIT, 8192);
    let text = sized_report(&[8192, 8193]);
    assert!(text.contains(
        "Text shows 1 reading inline (8192 bytes) and defers 1 · passage limit 8192 bytes · report target 24000 characters\n\
         Deferred text is read from its source when retrieved; use --full or --json for the examined text.\n\
         A Read command with --outline in place of --body or --section and its path lists the concept's headings.\n\
         [1] inline · 8192 bytes · okf://invoice.product/parts/p1 · whole body\n\
         [2] deferred · 8193 bytes · okf://invoice.product/parts/p2 · whole body\n\n"
    ));
    assert!(text.contains(
        "Read part 2.\nDeferred · 8193 bytes · passage limit · Read: okf --bundle-id invoice.product show /parts/p2 --body\n"
    ));
    assert!(text.ends_with("· 1 inline · 1 deferred · 0 unavailable\n"));
}

#[test]
fn adds_passages_in_authored_order_while_the_whole_report_fits_the_limit() {
    assert_eq!(REPORT_TARGET, 24000);
    let text = sized_report(&[8000, 8000, 8000, 700, 500]);
    let characters = text.chars().count();
    assert!(characters <= REPORT_TARGET, "{characters}");
    // Showing the third passage would have added its 8000 characters less its deferred entry.
    let deferred_entry = text
        .split("\n[3] okf://")
        .nth(1)
        .unwrap()
        .split("\n\n")
        .next()
        .unwrap();
    assert!(characters + 8000 - deferred_entry.len() > REPORT_TARGET);
    assert!(text.contains(
        "Reading complete for EXPORT-2 · 5 declared · 5 resolved · 0 unavailable\n\
         Text shows 4 readings inline (17200 bytes) and defers 1 · passage limit 8192 bytes · report target 24000 characters\n\
         Deferred text is read from its source when retrieved; use --full or --json for the examined text.\n\
         A Read command with --outline in place of --body or --section and its path lists the concept's headings.\n\
         [1] inline · 8000 bytes · okf://invoice.product/parts/p1 · whole body\n\
         [2] inline · 8000 bytes · okf://invoice.product/parts/p2 · whole body\n\
         [3] deferred · 8000 bytes · okf://invoice.product/parts/p3 · whole body\n\
         [4] inline · 700 bytes · okf://invoice.product/parts/p4 · whole body\n\
         [5] inline · 500 bytes · okf://invoice.product/parts/p5 · whole body\n\n"
    ));
    assert!(text.contains(
        "Read part 3.\nDeferred · 8000 bytes · report limit · Read: okf --bundle-id invoice.product show /parts/p3 --body\n"
    ));
    // Authored order holds in the passages; sorting by size would move [4] and [5] first.
    let positions: Vec<usize> = (1..=5)
        .map(|row| text.find(&format!("\n[{row}] okf://")).unwrap())
        .collect();
    assert!(positions.is_sorted());
    assert!(text.ends_with("· 4 inline · 1 deferred · 0 unavailable\n"));
}

#[test]
fn counts_report_characters_as_unicode_scalar_values() {
    // Each passage is 2000 characters outside the Basic Multilingual Plane: about 8 KB of UTF-8
    // and 4000 UTF-16 units. All six fit by characters, though bytes and UTF-16 units would not.
    let passages: Vec<String> = (1..=6)
        .map(|part| format!("# P{part}\n\n{}\n", "\u{1d11e}".repeat(2000)))
        .collect();
    let reading = passages
        .iter()
        .enumerate()
        .map(|(index, text)| {
            delivered(
                &format!("okf://invoice.product/parts/p{}", index + 1),
                None,
                "Read the score.",
                text,
            )
        })
        .collect();
    let report = compile_context(invoice_with(reading)).unwrap();
    let text = format_context(&report, Bounded).unwrap();
    assert!(
        passages
            .iter()
            .all(|passage| passage.len() <= PASSAGE_LIMIT)
    );
    assert!(text.chars().count() <= REPORT_TARGET);
    assert!(text.len() > REPORT_TARGET);
    assert!(text.encode_utf16().count() > REPORT_TARGET);
    for (index, passage) in passages.iter().enumerate() {
        assert!(text.contains(&format!(
            "[{}] inline · {} bytes · okf://invoice.product/parts/p{} · whole body\n",
            index + 1,
            passage.len(),
            index + 1
        )));
        assert_eq!(text.matches(passage.as_str()).count(), 1);
    }
    assert!(text.ends_with("· 6 inline · 0 deferred · 0 unavailable\n"));
}

#[test]
fn shows_every_non_passage_part_when_they_alone_exceed_the_report_target() {
    let guide = sized("# Export guide", 40213, 512);
    let mut acquired = invoice_with(vec![
        delivered(
            "okf://invoice.product/contracts/csv",
            Some(&["Invoice CSV", "Empty exports"]),
            "Identify the bytes to emit for an export with no rows.",
            EXAMPLE_EMPTY,
        ),
        delivered(
            "okf://invoice.product/guides/export",
            None,
            "Follow the guide's column naming conventions.",
            &guide,
        ),
        delivered(
            "okf://shared.formats/reference/csv",
            Some(&["CSV conventions", "Line endings"]),
            "Match the test fixture's record terminator.",
            EXAMPLE_LINE_ENDINGS,
        ),
    ]);
    let body = sized("# Long brief", 30000, 300);
    acquired["brief"]["body"] = json!(body);
    let report = compile_context(acquired).unwrap();
    let text = format_context(&report, Bounded).unwrap();
    assert!(text.chars().count() > REPORT_TARGET);
    assert!(text.contains(&body));
    assert!(text.contains(
        "Reading complete for EXPORT-2 · 3 declared · 3 resolved · 0 unavailable\n\
         Text shows 0 readings inline (0 bytes) and defers 3 · passage limit 8192 bytes · report target 24000 characters\n\
         The report reaches the 24000-character target without passages, so no passage is shown.\n\
         Deferred text is read from its source when retrieved; use --full or --json for the examined text.\n\
         A Read command with --outline in place of --body or --section and its path lists the concept's headings.\n\
         [1] deferred · 71 bytes · okf://invoice.product/contracts/csv · Invoice CSV / Empty exports\n\
         [2] deferred · 40213 bytes · okf://invoice.product/guides/export · whole body\n\
         [3] deferred · 48 bytes · okf://shared.formats/reference/csv · CSV conventions / Line endings\n\n"
    ));
    assert!(!text.contains(EXAMPLE_EMPTY) && !text.contains(EXAMPLE_LINE_ENDINGS));
    // A passage over the passage limit keeps that reason, so the report measured without
    // passages is the report delivered.
    for (row, bytes, reason) in [
        (1, 71, "report limit"),
        (2, 40213, "passage limit"),
        (3, 48, "report limit"),
    ] {
        let entry = text.split(&format!("\n[{row}] okf://")).nth(1).unwrap();
        assert!(
            entry.contains(&format!(
                " · working tree\n{purpose}\nDeferred · {bytes} bytes · {reason} · Read: okf ",
                purpose = [
                    "Identify the bytes to emit for an export with no rows.",
                    "Follow the guide's column naming conventions.",
                    "Match the test fixture's record terminator."
                ][row - 1]
            )),
            "{entry}"
        );
    }
    assert!(text.ends_with(
        "\nEnd of WorkItem context for EXPORT-2 · 0 inline · 3 deferred · 0 unavailable\n"
    ));
    // --full still shows every passage.
    let full = format_context(&report, Full).unwrap();
    assert!(full.contains(EXAMPLE_EMPTY) && full.contains(&guide));
}

/// Split a rendered command into its arguments with a POSIX shell.
fn shell_arguments(command: &str) -> Vec<String> {
    let output = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(format!("printf '%s\\0' {command}"))
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout)
        .unwrap()
        .split_terminator('\0')
        .map(str::to_owned)
        .collect()
}

#[test]
fn defers_a_large_heading_with_its_exact_quoted_section() {
    let heading = ["Export guide", "Bob's column names"];
    let section = sized("## Bob's column names", 9000, 120);
    let report = compile_context(invoice_with(vec![delivered(
        "okf://invoice.product/guides/export",
        Some(&heading),
        "Name the columns.",
        &section,
    )]))
    .unwrap();
    let text = format_context(&report, Bounded).unwrap();
    let read = r#"okf --bundle-id invoice.product show /guides/export --section '["Export guide","Bob'\''s column names"]'"#;
    assert!(text.contains(
        "[1] deferred · 9000 bytes · okf://invoice.product/guides/export · Export guide / Bob's column names\n"
    ));
    assert!(text.contains(&format!(
        "[1] okf://invoice.product/guides/export · Export guide / Bob's column names · working tree\n\
         Name the columns.\n\
         Deferred · 9000 bytes · passage limit · Read: {read}\n"
    )));
    assert!(!text.contains("/guides/export --body"));
    let command = read.strip_prefix("okf ").unwrap();
    assert_eq!(
        shell_arguments(command),
        [
            "--bundle-id",
            "invoice.product",
            "show",
            "/guides/export",
            "--section",
            r#"["Export guide","Bob's column names"]"#,
        ]
    );
}

#[test]
fn pins_revision_sources_and_attaches_hyphen_leading_bundle_ids() {
    let large = sized("## Line endings", 9000, 10);
    let mut acquired = invoice();
    acquired["reading"][1]["passage"]["text"] = json!(large);
    acquired["reading"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "declared": {"concept": "okf://-x.formats/reference/csv", "purpose": "Read the hyphenated source."},
            "passage": {
                "status": "delivered",
                "source": {"bundle": "-x.formats", "id": "/reference/csv", "revision": REVISION},
                "text": large
            }
        }));
    let report = compile_context(acquired).unwrap();
    let text = format_context(&report, Bounded).unwrap();
    let pinned = format!(
        "[2] okf://shared.formats/reference/csv · CSV conventions / Line endings · {REVISION}\n\
         Match the test fixture's record terminator.\n\
         Deferred · 9000 bytes · passage limit · \
         Read: okf --bundle-id shared.formats show /reference/csv --section '[\"CSV conventions\",\"Line endings\"]' --bundle-revision shared.formats={REVISION}\n"
    );
    assert!(text.contains(&pinned), "{text}");
    let hyphen = format!(
        "okf --bundle-id=-x.formats show /reference/csv --body --bundle-revision=-x.formats={REVISION}"
    );
    assert!(
        text.contains(&format!(
            "[3] okf://-x.formats/reference/csv · whole body · {REVISION}\n\
         Read the hyphenated source.\n\
         Deferred · 9000 bytes · passage limit · Read: {hyphen}\n"
        )),
        "{text}"
    );
    // A working-tree source names no revision.
    assert_eq!(text.matches("--bundle-revision").count(), 2);
    assert_eq!(
        shell_arguments(hyphen.strip_prefix("okf ").unwrap()),
        [
            "--bundle-id=-x.formats",
            "show",
            "/reference/csv",
            "--body",
            &format!("--bundle-revision=-x.formats={REVISION}"),
        ]
    );
}

#[test]
fn quotes_only_arguments_outside_the_plain_word_set() {
    use super::shell_word;
    assert_eq!(shell_word("Az09_./:=@%+,-"), "Az09_./:=@%+,-");
    assert_eq!(shell_word(""), "''");
    assert_eq!(shell_word("a b"), "'a b'");
    assert_eq!(shell_word("it's"), r"'it'\''s'");
    assert_eq!(shell_word("$HOME"), "'$HOME'");
    assert_eq!(shell_word("é"), "'é'");
}
