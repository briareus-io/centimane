#![cfg(unix)]

#[expect(
    dead_code,
    reason = "each test crate uses a subset of the shared helpers"
)]
mod common;

use common::*;
use serde_json::{Value, json};
use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PLANNING: &str = "planning.shared";
const WORK_ITEM: &str = "/increments/export/tasks/EXPORT-1-csv";
const WORK_ITEM_FILE: &str = "increments/export/tasks/EXPORT-1-csv.md";
const PRODUCT_SPEC: &str = "/specifications/export";
const PRODUCT_DESIGN: &str = "/technical-design/export";

const CATALOG: &str = r#"catalog_version: 2
default_bundle: product.main
bundles:
  product.main:
    location:
      type: directory
      path: ../product
  product.formats:
    location:
      type: directory
      path: ../formats
  planning.shared:
    location:
      type: directory
      path: ../planning
"#;

struct Fixture {
    _scratch: tempfile::TempDir,
    code: PathBuf,
    planning: PathBuf,
    products: [PathBuf; 2],
    cache: PathBuf,
    native: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let scratch = tempfile::tempdir().expect("the fixture scratch directory must be created");
        let root = scratch
            .path()
            .canonicalize()
            .expect("the scratch directory must resolve");
        let fixture = Self {
            _scratch: scratch,
            code: root.join("code"),
            planning: root.join("planning"),
            products: [root.join("product"), root.join("formats")],
            cache: root.join("cache"),
            native: native_okf(),
        };
        for repo in fixture.repos() {
            fs::create_dir(repo).expect("a repository directory must be created");
            checked(git(repo, &["init", "--quiet"]));
        }
        fs::write(fixture.code.join("okf-catalog.yaml"), CATALOG).unwrap();
        fs::write(fixture.planning.join("ontology.yaml"), PLANNING_ONTOLOGY)
            .expect("the Planning ontology must be written");
        for (repo, bundle, body) in [
            (
                &fixture.products[0],
                "product.main",
                "Export one row per order.",
            ),
            (
                &fixture.products[1],
                "product.formats",
                "An empty export still has a header.",
            ),
        ] {
            fs::write(
                repo.join("ontology.yaml"),
                include_str!("../../product/ontology.yaml"),
            )
            .unwrap();
            fixture.okf(
                bundle,
                &[
                    "add",
                    PRODUCT_DESIGN,
                    "--type",
                    "TechnicalDesign",
                    "--title",
                    "Export design",
                ],
            );
            fixture.okf(
                bundle,
                &[
                    "add",
                    PRODUCT_SPEC,
                    "--type",
                    "Specification",
                    "--title",
                    "Export contract",
                    "--ref",
                    "designs=/technical-design/export",
                    "--body",
                    body,
                ],
            );
        }
        fixture.okf(
            PLANNING,
            &[
                "add",
                "/increments/export",
                "--type",
                "Increment",
                "--title",
                "Export",
                "--set",
                "planning_id=EXPORT",
                "--set",
                "state=Active",
                "--set-yaml",
                "checkpoint={outcome: CSV export, integration_check: Run the export tests}",
            ],
        );
        fixture.okf(PLANNING, &[
            "add", WORK_ITEM, "--type", "WorkItem", "--title", "CSV output",
            "--set", "planning_id=EXPORT-1", "--set", "state=Active",
            "--ref", "parent=/increments/export",
            "--set-yaml", "specifications=[okf://product.main/specifications/export, okf://product.formats/specifications/export]",
            "--set-yaml", "reading=[{concept: 'okf://product.formats/specifications/export', purpose: Check the empty output}]",
            "--set-yaml", "write_resources=[src/export]",
        ]);
        fixture.okf(
            PLANNING,
            &[
                "add",
                "/increments/export/tasks/EXPORT-2-format",
                "--type",
                "WorkItem",
                "--title",
                "Format a field",
                "--set",
                "planning_id=EXPORT-2",
                "--set",
                "state=Planned",
                "--ref",
                "parent=/increments/export",
                "--set-yaml",
                "write_resources=[src/export/format.rs]",
            ],
        );
        fs::write(fixture.code.join("outcome.md"), "The CSV check passed.\n").unwrap();
        fs::write(
            fixture.code.join("code-evidence.md"),
            "Test output in the code repository.\n",
        )
        .unwrap();
        symlink(
            "../code/code-evidence.md",
            fixture.planning.join("external-evidence.txt"),
        )
        .unwrap();
        let revision = fixture.commit(&fixture.code);
        fs::write(
            fixture.planning.join("review.txt"),
            format!("The reviewer checked the CSV result in code commit {revision}.\n"),
        )
        .unwrap();
        for repo in std::iter::once(&fixture.planning).chain(fixture.products.iter()) {
            fixture.commit(repo);
        }
        fixture
    }

    fn repos(&self) -> [&Path; 4] {
        [
            &self.code,
            &self.planning,
            &self.products[0],
            &self.products[1],
        ]
    }

    fn commit(&self, repo: &Path) -> String {
        checked(git(repo, &["add", "-A"]));
        checked(git(
            repo,
            &[
                "-c",
                "user.name=Centimane fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--quiet",
                "-m",
                "Fixture baseline",
            ],
        ));
        checked(git(repo, &["rev-parse", "HEAD"])).trim().to_owned()
    }

    fn run(&self, executable: impl AsRef<OsStr>, args: &[&str]) -> Output {
        let mut command = Command::new(executable);
        command.current_dir(&self.code);
        isolate_okf(&mut command, &self.cache)
            .args(args)
            .output()
            .expect("the command must run")
    }

    fn okf(&self, bundle: &str, args: &[&str]) {
        let mut options = vec!["--bundle-id", bundle, "--guidance", "off"];
        options.extend_from_slice(args);
        checked(self.run(&self.native, &options));
    }

    fn plan(&self, command: &str, args: &[&str]) -> Value {
        let mut options = vec!["plan", command, "--bundle-id", PLANNING, "--json"];
        options.extend_from_slice(args);
        serde_json::from_str(&checked(self.run(CENTIMANE, &options))).unwrap()
    }

    fn scope(&self) -> Value {
        self.plan(
            "scope",
            &["--direction", "work-item-to-product", "--root", "EXPORT-1"],
        )
    }

    fn states(&self) -> [String; 4] {
        self.repos().map(|repo| {
            checked(git(
                repo,
                &["status", "--porcelain", "--untracked-files=all"],
            ))
        })
    }
}

fn git(repo: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .current_dir(repo)
        .args(args)
        .output()
        .unwrap()
}

fn checked(output: Output) -> String {
    assert!(
        output.status.success(),
        "status: {}, stdout: {}, stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn coordinates_work_from_the_code_checkout_across_four_git_repositories() {
    let fixture = Fixture::new();
    assert_eq!(fixture.states(), [""; 4]);

    let context = fixture.plan("context", &["--record", "EXPORT-1"]);
    let reading = &context["result"]["context"]["reading"][0];
    assert_eq!(reading["status"], "delivered");
    assert_eq!(reading["source"]["bundle"], "product.formats");
    assert!(
        reading["text"]
            .as_str()
            .unwrap()
            .contains("An empty export still has a header.")
    );
    let restricted = fixture.scope();
    assert_eq!(restricted["scope"]["complete"], false);
    let findings = restricted["result"]["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|finding| finding["code"] == "unverified-relationship"
                && finding["edge"]["to"]["bundle"] == "product.formats"),
        "{restricted}",
    );
    assert_eq!(
        restricted["result"]["paths"][0]["specification"]["bundle"],
        "product.main"
    );

    let ontology = fixture.planning.join("ontology.yaml");
    let previous = fs::read_to_string(&ontology).unwrap();
    fs::write(
        &ontology,
        previous.replace(
            "target: product.main:Specification",
            "target:\n        - product.main:Specification\n        - product.formats:Specification",
        ),
    )
    .unwrap();
    fixture.commit(&fixture.planning);
    let expanded = fixture.scope();
    assert_eq!(expanded["scope"]["complete"], true, "{expanded}");
    for bundle in ["product.main", "product.formats"] {
        assert!(
            expanded["result"]["paths"]
                .as_array()
                .unwrap()
                .iter()
                .any(|path| {
                    path["specification"]["bundle"] == bundle
                        && path["edges"][1]["to"] == json!({"bundle": bundle, "id": PRODUCT_DESIGN})
                }),
            "{expanded}"
        );
    }

    assert_eq!(
        fixture.plan("check", &[])["result"]["comparison_repository"],
        Value::Null
    );
    assert_eq!(
        fixture.plan("parallel", &["--builders", "2"])["result"]["comparison_repository"],
        fixture.planning.to_str().unwrap()
    );
    for (command, base) in [("check", &[][..]), ("parallel", &["--builders", "2"][..])] {
        let mut options = base.to_vec();
        options.extend(["--repository", "."]);
        assert_eq!(
            fixture.plan(command, &options)["result"]["comparison_repository"],
            fixture.code.to_str().unwrap()
        );
    }

    let request = json!({
        "operation": "plan-structure",
        "scope": [{"bundle": PLANNING}, {"repository": "."}],
        "input": {
            "pairs": [{"left": {"bundle": PLANNING, "planning_id": "EXPORT-1"},
                       "right": {"bundle": PLANNING, "planning_id": "EXPORT-2"}}],
            "resource_kinds": [
                {"resource": "src/export", "kind": "directory", "evidence": "assignment"},
                {"resource": "src/export/format.rs", "kind": "file", "evidence": "assignment"}
            ]
        }
    });
    let request_file = fixture._scratch.path().join("check.json");
    fs::write(&request_file, serde_json::to_vec(&request).unwrap()).unwrap();
    let overlap = fixture.run(
        CENTIMANE,
        &[
            "plan",
            "check",
            "--request",
            request_file.to_str().unwrap(),
            "--json",
        ],
    );
    let overlap: Value = serde_json::from_str(&checked(overlap)).unwrap();
    assert_eq!(
        overlap["result"]["comparison_repository"],
        fixture.code.to_str().unwrap()
    );
    assert_eq!(
        overlap["result"]["overlaps"][0]["matches"][0]["kind"],
        "directory-containment"
    );

    let complete = [
        "plan",
        "complete",
        "--bundle-id",
        PLANNING,
        "--record",
        "EXPORT-1",
        "--outcome-file",
        "outcome.md",
        "--json",
    ];
    for (locator, reason) in [
        ("code-evidence.md", "Evidence file is unavailable"),
        ("external-evidence.txt", "inside the owning repository"),
    ] {
        let mut rejected_args = complete.to_vec();
        rejected_args.extend(["--evidence", locator, "--dry-run"]);
        let rejected = fixture.run(CENTIMANE, &rejected_args);
        assert_eq!(rejected.status.code(), Some(2));
        let rejected: Value = serde_json::from_slice(&rejected.stdout).unwrap();
        assert_eq!(rejected["result"]["status"], "rejected");
        assert!(
            rejected["result"]["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|finding| {
                    finding["code"] == "evidence-unavailable"
                        && finding["evidence"] == locator
                        && finding["reason"].as_str().unwrap().contains(reason)
                }),
            "{rejected}"
        );
    }

    let preview = fixture.plan(
        "complete",
        &[
            "--record",
            "EXPORT-1",
            "--outcome-file",
            "outcome.md",
            "--evidence",
            "review.txt",
            "--dry-run",
        ],
    );
    assert_eq!(fixture.states(), [""; 4]);
    let applied = fixture.plan(
        "complete",
        &[
            "--record",
            "EXPORT-1",
            "--outcome-file",
            "outcome.md",
            "--evidence",
            "review.txt",
            "--expect",
            preview["result"]["base"].as_str().unwrap(),
        ],
    );
    assert_eq!(applied["result"]["status"], "committed", "{applied}");
    assert_eq!(
        fixture.states(),
        ["", &format!(" M {WORK_ITEM_FILE}\n"), "", ""]
    );
    let record = fs::read_to_string(fixture.planning.join(WORK_ITEM_FILE)).unwrap();
    for expected in ["state: Done", "The CSV check passed.", "review.txt"] {
        assert!(record.contains(expected), "{record}");
    }
}

#[test]
fn parallel_namespace_ignores_an_inherited_git_repository_environment() {
    let fixture = Fixture::new();
    // A Git hook exports GIT_DIR and GIT_WORK_TREE for the repository that runs it.
    let output = Command::new(CENTIMANE)
        .current_dir(&fixture.code)
        .env("OKF_CACHE_DIR", &fixture.cache)
        .env_remove("OKF_BUNDLE")
        .env_remove("OKF_CATALOG_OVERRIDES")
        .env_remove("OKF_SETTINGS_OVERRIDES")
        .env("GIT_DIR", fixture.code.join(".git"))
        .env("GIT_WORK_TREE", &fixture.code)
        .args([
            "plan",
            "parallel",
            "--bundle-id",
            PLANNING,
            "--json",
            "--builders",
            "2",
        ])
        .output()
        .unwrap();
    let report: Value = serde_json::from_str(&checked(output)).unwrap();
    assert_eq!(
        report["result"]["comparison_repository"],
        fixture.planning.to_str().unwrap()
    );
}

#[test]
fn completion_resolves_evidence_in_the_planning_repository_from_a_code_git_hook() {
    let fixture = Fixture::new();
    let run = |evidence: &str, options: &[&str]| {
        let mut command = Command::new(CENTIMANE);
        isolate_okf(&mut command, &fixture.cache)
            .current_dir(&fixture.code)
            .env("GIT_DIR", fixture.code.join(".git"))
            .env("GIT_WORK_TREE", &fixture.code)
            .args([
                "plan",
                "complete",
                "--bundle-id",
                PLANNING,
                "--record",
                "EXPORT-1",
                "--outcome-file",
                "outcome.md",
                "--evidence",
                evidence,
                "--json",
            ])
            .args(options)
            .output()
            .unwrap()
    };
    let rejected = run("code-evidence.md", &["--dry-run"]);
    assert_status(&rejected, 2);
    let rejected: Value = serde_json::from_slice(&rejected.stdout).unwrap();
    assert_eq!(
        rejected["result"]["findings"][0]["code"],
        "evidence-unavailable"
    );
    assert_eq!(fixture.states(), [""; 4]);

    let preview = report(run("review.txt", &["--dry-run"]));
    let result = report(run(
        "review.txt",
        &["--expect", preview["result"]["base"].as_str().unwrap()],
    ));
    assert_eq!(result["result"]["status"], "committed");
    let record = fs::read_to_string(fixture.planning.join(WORK_ITEM_FILE)).unwrap();
    assert!(
        record.contains("state: Done") && record.contains("review.txt"),
        "{record}"
    );
}
