use super::*;

pub const AVAILABLE_BUNDLE: &str = "invoice.planning";

pub const CONTRACT: &str = "/increments/export/tasks/EXPORT-1-contract";

pub fn availability(fixture: &Fixture, options: &[&str]) -> Command {
    let mut command = fixture.command(CENTIMANE);
    command.args(["plan", "available"]).args(options);
    command
}

pub fn availability_row<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["result"]["work_items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["planning_id"] == id)
        .unwrap_or_else(|| panic!("{id} missing from {report}"))
}

pub fn set_availability_record(fixture: &Fixture, id: &str, field: &str, value: &str) {
    fixture.okf(
        AVAILABLE_BUNDLE,
        &["edit", id, "--set-yaml", &format!("{field}={value}")],
    );
}

pub fn availability_request() -> Value {
    json!({
        "operation": "available-work",
        "scope": [{"bundle":AVAILABLE_BUNDLE}],
        "input": {"increment":{"bundle":AVAILABLE_BUNDLE,"planning_id":"EXPORT"}},
    })
}

pub fn check_availability_parity(fixture: &Fixture, request: &Value) -> (Value, String) {
    let bytes = serde_json::to_vec(request).unwrap();
    fs::write(fixture.cwd.join("available.json"), &bytes).unwrap();
    let flags = ["--bundle-id", AVAILABLE_BUNDLE, "--increment", "EXPORT"];
    let result = report(
        availability(fixture, &flags)
            .arg("--json")
            .output()
            .unwrap(),
    );
    assert_eq!(
        result,
        report(
            availability(fixture, &["--request", "available.json", "--json"])
                .output()
                .unwrap()
        )
    );
    assert_eq!(
        result,
        report(with_stdin(
            availability(fixture, &["--request", "-", "--json"]),
            &bytes,
        ))
    );
    let text = delivered(availability(fixture, &flags).output().unwrap());
    assert_eq!(
        text,
        delivered(
            availability(fixture, &["--request", "available.json"])
                .output()
                .unwrap()
        )
    );
    assert_eq!(
        text,
        delivered(with_stdin(
            availability(fixture, &["--request", "-"]),
            &bytes
        ))
    );
    (result, text)
}
