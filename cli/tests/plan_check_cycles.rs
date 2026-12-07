#![cfg(unix)]
//! `plan check` reports every step that lies on a cycle, including cycles that pass through
//! records of another cycle, whichever way the record IDs sort.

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
use std::collections::BTreeMap;

const LOOP: &str = "/increments/loop";

/// A plan with Increment LOOP and one WorkItem per role, numbered in `order`, with the given
/// prerequisites written natively. Returns the path of each role.
fn role_fixture(
    order: &[&'static str],
    dependencies: &[(&str, &[&str])],
) -> (Fixture, BTreeMap<&'static str, String>) {
    let fixture = Fixture::new();
    structure_add(&fixture, LOOP, "Increment", "LOOP", &[]);
    let mut paths = BTreeMap::new();
    for (number, role) in (1..).zip(order) {
        let path = format!("{LOOP}/tasks/LOOP-{number}-{}", role.to_lowercase());
        structure_add(
            &fixture,
            &path,
            "WorkItem",
            &format!("LOOP-{number}"),
            &["--set", &format!("parent={LOOP}")],
        );
        paths.insert(*role, path);
    }
    for (role, targets) in dependencies {
        let targets: Vec<_> = targets
            .iter()
            .map(|target| paths[target].as_str())
            .collect();
        set_availability_record(
            &fixture,
            &paths[role],
            "depends_on",
            &format!("[{}]", targets.join(", ")),
        );
    }
    (fixture, paths)
}

fn check_output(fixture: &Fixture, args: &[&str]) -> (Value, String) {
    let mut options = vec!["--bundle-id", AVAILABLE_BUNDLE];
    options.extend_from_slice(args);
    let json = delivered(
        structure_command(fixture, &options)
            .arg("--json")
            .output()
            .unwrap(),
    );
    let text = delivered(structure_command(fixture, &options).output().unwrap());
    // Repeated runs give the same bytes in both output modes.
    let again = delivered(
        structure_command(fixture, &options)
            .arg("--json")
            .output()
            .unwrap(),
    );
    assert_eq!(json, again);
    assert_eq!(
        text,
        delivered(structure_command(fixture, &options).output().unwrap())
    );
    (serde_json::from_str(&json).unwrap(), text)
}

fn execution_paths(report: &Value) -> Vec<Value> {
    report["result"]["cycles"]
        .as_array()
        .unwrap()
        .iter()
        .inspect(|cycle| assert_eq!(cycle["kind"], "execution", "{cycle}"))
        .map(|cycle| cycle["path"].clone())
        .collect()
}

/// The witnesses written with role names, each starting at its least edge and sorted, so plans
/// that differ only in their record names compare equal.
fn by_role(paths: &[Value], roles: &BTreeMap<&'static str, String>) -> Vec<Vec<String>> {
    let role = |identity: &Value| {
        let id = identity["id"].as_str().unwrap();
        roles
            .iter()
            .find(|(_, path)| path.as_str() == id)
            .map_or_else(|| id.to_owned(), |(role, _)| (*role).to_owned())
    };
    let mut witnesses: Vec<Vec<String>> = paths
        .iter()
        .map(|path| {
            let mut edges: Vec<String> = path
                .as_array()
                .unwrap()
                .iter()
                .map(|edge| {
                    format!(
                        "{} {} {}",
                        role(&edge["from"]),
                        edge["kind"].as_str().unwrap(),
                        role(&edge["to"])
                    )
                })
                .collect();
            let least = (0..edges.len()).min_by_key(|&i| &edges[i]).unwrap();
            edges.rotate_left(least);
            edges
        })
        .collect();
    witnesses.sort();
    witnesses
}

fn role_cycles(order: &[&'static str], dependencies: &[(&str, &[&str])]) -> Vec<Vec<String>> {
    let (fixture, roles) = role_fixture(order, dependencies);
    let (report, _) = check_output(&fixture, &[]);
    by_role(&execution_paths(&report), &roles)
}

fn roles(witnesses: &[&[&str]]) -> Vec<Vec<String>> {
    let mut witnesses: Vec<Vec<String>> = witnesses
        .iter()
        .map(|witness| witness.iter().map(|edge| (*edge).to_owned()).collect())
        .collect();
    witnesses.sort();
    witnesses
}

#[test]
fn check_reports_a_cycle_through_records_of_an_earlier_cycle() {
    // D1 and D2 wait on each other; D1 also waits on E1, which waits on D2.
    let dependencies: &[(&str, &[&str])] =
        &[("D1", &["D2", "E1"]), ("D2", &["D1"]), ("E1", &["D2"])];
    let expected = roles(&[
        &["D1 depends-on D2", "D2 depends-on D1"],
        &["D1 depends-on E1", "E1 depends-on D2", "D2 depends-on D1"],
    ]);
    for order in [["D1", "D2", "E1"], ["E1", "D2", "D1"], ["D2", "E1", "D1"]] {
        assert_eq!(role_cycles(&order, dependencies), expected, "{order:?}");
    }

    let (fixture, paths) = role_fixture(&["D1", "D2", "E1"], dependencies);
    let (d1, d2, e1) = (&paths["D1"], &paths["D2"], &paths["E1"]);
    let (report, text) = check_output(&fixture, &["--increment", "LOOP"]);
    assert_eq!(
        execution_paths(&report),
        [
            json!([
                structure_edge(d1, "depends-on", d2),
                structure_edge(d2, "depends-on", d1),
            ]),
            json!([
                structure_edge(d1, "depends-on", e1),
                structure_edge(e1, "depends-on", d2),
                structure_edge(d2, "depends-on", d1),
            ]),
        ]
    );
    let edge = |from: &str, to: &str| {
        format!("  okf://invoice.planning{from} depends-on okf://invoice.planning{to}\n")
    };
    let second = [edge(d1, e1), edge(e1, d2), edge(d2, d1)].concat();
    assert!(text.contains(&second), "{second} missing from {text}");
}

#[test]
fn check_reports_a_chord_and_the_cycle_it_shortens_whichever_way_ids_sort() {
    // A → B → C → A with the chord A → C, which closes the shorter cycle A → C → A.
    let dependencies: &[(&str, &[&str])] = &[("A", &["B", "C"]), ("B", &["C"]), ("C", &["A"])];
    let expected = roles(&[
        &["A depends-on B", "B depends-on C", "C depends-on A"],
        &["A depends-on C", "C depends-on A"],
    ]);
    for order in [["A", "B", "C"], ["A", "C", "B"], ["C", "B", "A"]] {
        assert_eq!(role_cycles(&order, dependencies), expected, "{order:?}");
    }

    let (fixture, paths) = role_fixture(&["A", "B", "C"], dependencies);
    let (a, b, c) = (&paths["A"], &paths["B"], &paths["C"]);
    let (report, _) = check_output(&fixture, &[]);
    assert_eq!(
        execution_paths(&report),
        [
            json!([
                structure_edge(a, "depends-on", b),
                structure_edge(b, "depends-on", c),
                structure_edge(c, "depends-on", a),
            ]),
            json!([
                structure_edge(a, "depends-on", c),
                structure_edge(c, "depends-on", a),
            ]),
        ]
    );
}

#[test]
fn check_reports_each_of_two_disjoint_cycles_once() {
    let dependencies: &[(&str, &[&str])] =
        &[("A", &["B"]), ("B", &["A"]), ("C", &["D"]), ("D", &["C"])];
    let (fixture, paths) = role_fixture(&["A", "B", "C", "D"], dependencies);
    let (a, b, c, d) = (&paths["A"], &paths["B"], &paths["C"], &paths["D"]);
    let (report, text) = check_output(&fixture, &[]);
    assert_eq!(
        execution_paths(&report),
        [
            json!([
                structure_edge(a, "depends-on", b),
                structure_edge(b, "depends-on", a),
            ]),
            json!([
                structure_edge(c, "depends-on", d),
                structure_edge(d, "depends-on", c),
            ]),
        ]
    );
    assert!(text.contains("Cycles 2"), "{text}");
    assert_eq!(
        role_cycles(&["D", "C", "B", "A"], dependencies),
        roles(&[
            &["A depends-on B", "B depends-on A"],
            &["C depends-on D", "D depends-on C"],
        ])
    );
}

const AUDIT: &str = "/increments/audit";
const REVIEW: &str = "/increments/audit/review";
const SIGN: &str = "/increments/audit/review/tasks/AUDIT-REVIEW-1-sign";
const BILLING: &str = "/increments/billing";
const RATES: &str = "/increments/billing/tasks/BILLING-1-rates";

#[test]
fn check_reports_overlapping_cycles_through_membership_and_inherited_prerequisites() {
    // AUDIT and BILLING-1 wait on each other. The nested Increment AUDIT-REVIEW and its member
    // AUDIT-REVIEW-1 inherit AUDIT's prerequisite, and AUDIT needs both outcomes, so each closes
    // a further cycle through the records of the first.
    let fixture = Fixture::new();
    structure_add(&fixture, AUDIT, "Increment", "AUDIT", &[]);
    structure_add(
        &fixture,
        REVIEW,
        "Increment",
        "AUDIT-REVIEW",
        &["--set", &format!("parent={AUDIT}")],
    );
    structure_add(
        &fixture,
        SIGN,
        "WorkItem",
        "AUDIT-REVIEW-1",
        &["--set", &format!("parent={REVIEW}")],
    );
    structure_add(&fixture, BILLING, "Increment", "BILLING", &[]);
    structure_add(
        &fixture,
        RATES,
        "WorkItem",
        "BILLING-1",
        &[
            "--set",
            &format!("parent={BILLING}"),
            "--set-yaml",
            &format!("depends_on=[{AUDIT}]"),
        ],
    );
    set_availability_record(&fixture, AUDIT, "depends_on", &format!("[{RATES}]"));

    let expected = [
        json!([
            structure_edge(AUDIT, "depends-on", RATES),
            structure_edge(RATES, "depends-on", AUDIT),
        ]),
        json!([
            structure_edge(REVIEW, "part-of", AUDIT),
            structure_edge(AUDIT, "depends-on", RATES),
            structure_edge(RATES, "depends-on", AUDIT),
            structure_edge(AUDIT, "needs-member-outcome", REVIEW),
        ]),
        json!([
            structure_edge(SIGN, "part-of", REVIEW),
            structure_edge(REVIEW, "part-of", AUDIT),
            structure_edge(AUDIT, "depends-on", RATES),
            structure_edge(RATES, "depends-on", AUDIT),
            structure_edge(AUDIT, "needs-member-outcome", REVIEW),
            structure_edge(REVIEW, "needs-member-outcome", SIGN),
        ]),
    ];
    for scope in [
        &[][..],
        &["--increment", "AUDIT"],
        &["--increment", "BILLING"],
    ] {
        let (report, text) = check_output(&fixture, scope);
        assert_eq!(execution_paths(&report), expected, "{scope:?}");
        let inherited = format!(
            "  okf://invoice.planning{SIGN} part-of okf://invoice.planning{REVIEW}\n  okf://invoice.planning{REVIEW} part-of okf://invoice.planning{AUDIT}\n"
        );
        assert!(text.contains(&inherited), "{inherited} missing from {text}");
    }
}
