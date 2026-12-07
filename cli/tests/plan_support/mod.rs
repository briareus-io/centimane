//! The shared Planning fixture for the `plan_*` test crates: a consumer checkout with two
//! Planning bundles, three Product bundles and one offline Product bundle.

// The lifecycle helper modules below reach these through `use super::*`.
use crate::common::*;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub mod available;
pub mod complete;
pub mod parallel;
pub mod prepare;
pub mod start;
pub mod structure;

pub const INVOICE: &str = "/increments/export/tasks/EXPORT-2-write-csv";
pub const ARCHIVE: &str = "/increments/export/tasks/EXPORT-2-archive";
pub const INVOICE_READING: &str = r#"
- concept: okf://invoice.product/contracts/csv
  heading:
  - Invoice CSV
  - Empty exports
  purpose: Determine the zero-invoice output.
- concept: okf://invoice.product/contracts/csv
  heading:
  - Invoice CSV
  - Empty exports
  purpose: Reject empty output in the regression.
- concept: okf://invoice.product/contracts/columns
  purpose: Read the column name.
- concept: okf://shared.formats/reference/csv
  heading:
  - CSV conventions
  - Line endings
  purpose: Read the record terminator.
"#;
pub const ARCHIVE_READING: &str = r#"
- concept: okf://shared.formats/reference/csv
  purpose: Read the whole format convention.
"#;
pub const CSV: &str = "# Invoice CSV\n\n## Empty exports\n\nEmit the header row even when there are no invoices.\n\n# Legacy CSV\n\n## Empty exports\n\nHistorical writer emitted no bytes.\n";
pub const SHARED_CSV: &str =
    "# CSV conventions\n\n## Line endings\n\nWrite CRLF after every record.\n";

pub struct Fixture {
    pub root: tempfile::TempDir,
    pub cwd: PathBuf,
    pub native: PathBuf,
}

impl Fixture {
    pub fn new() -> Self {
        let root = tempfile::tempdir().expect("the fixture root must be created");
        let cwd = root.path().join("consumer");
        fs::create_dir(&cwd).expect("the consumer directory must be created");
        let fixture = Self {
            root,
            cwd,
            native: native_okf(),
        };

        let mut catalog =
            String::from("catalog_version: 2\ndefault_bundle: archive.planning\nbundles:\n");
        for (id, path) in [
            ("invoice.planning", "invoice"),
            ("archive.planning", "archive"),
            ("invoice.product", "product"),
            ("shared.formats", "shared"),
            ("unused.product", "unused"),
            ("offline.product", "offline"),
        ] {
            catalog.push_str(&format!(
                "  {id}:\n    location:\n      type: directory\n      path: {path}\n"
            ));
            if id != "offline.product" {
                fs::create_dir(fixture.cwd.join(path))
                    .expect("a catalog bundle directory must be created");
            }
        }
        fs::write(fixture.cwd.join("okf-catalog.yaml"), catalog)
            .expect("the catalog must be written");
        for (bundle, dir) in [
            ("invoice.planning", "invoice"),
            ("archive.planning", "archive"),
        ] {
            fs::write(
                fixture.cwd.join(dir).join("ontology.yaml"),
                PLANNING_ONTOLOGY,
            )
            .expect("a Planning ontology must be written");
            fixture.okf(
                bundle,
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
                ],
            );
        }
        let prerequisite = "/increments/export/tasks/EXPORT-1-contract";
        fixture.okf(
            "invoice.planning",
            &[
                "add",
                prerequisite,
                "--type",
                "WorkItem",
                "--title",
                "Contract",
                "--set",
                "planning_id=EXPORT-1",
                "--set",
                "state=Active",
                "--set",
                "parent=/increments/export",
                "--body",
                "# Contract\n\nContract work is pending.",
            ],
        );
        fixture.okf(
            "invoice.planning",
            &[
                "add",
                INVOICE,
                "--type",
                "WorkItem",
                "--title",
                "Invoice export",
                "--set",
                "planning_id=EXPORT-2",
                "--set",
                "state=Planned",
                "--set",
                "parent=/increments/export",
                "--set-yaml",
                &format!("depends_on=[{prerequisite}]"),
                "--set-yaml",
                "specifications=[okf://invoice.product/contracts/columns]",
                "--set-yaml",
                "write_resources=[]",
                "--set-yaml",
                &format!("reading={INVOICE_READING}"),
                "--body",
                "# Invoice export\n\nUse write_invoice_csv in src/export/csv.rs.",
            ],
        );
        fixture.okf(
            "archive.planning",
            &[
                "add",
                ARCHIVE,
                "--type",
                "WorkItem",
                "--title",
                "Archive export",
                "--set",
                "planning_id=EXPORT-2",
                "--set",
                "state=Active",
                "--set",
                "parent=/increments/export",
                "--set-yaml",
                &format!("reading={ARCHIVE_READING}"),
                "--body",
                "# Archive export\n\nArchive invoices in archive.csv.",
            ],
        );
        for (bundle, id, title, body) in [
            ("invoice.product", "/contracts/csv", "Invoice CSV", CSV),
            (
                "invoice.product",
                "/contracts/columns",
                "Columns",
                "# Columns\n\nThe sole column is Invoice.\n",
            ),
            (
                "shared.formats",
                "/reference/csv",
                "CSV conventions",
                SHARED_CSV,
            ),
            (
                "unused.product",
                "/unused",
                "Unused",
                "# Unused\n\nUnrelated content.\n",
            ),
        ] {
            fixture.okf(
                bundle,
                &[
                    "add",
                    id,
                    "--type",
                    "Specification",
                    "--title",
                    title,
                    "--body",
                    body,
                ],
            );
        }
        fixture
    }

    pub fn command(&self, executable: impl AsRef<Path>) -> Command {
        let mut command = Command::new(executable.as_ref());
        command.current_dir(&self.cwd);
        isolate_okf(
            &mut command,
            self.root
                .path()
                .canonicalize()
                .expect("the fixture root must resolve")
                .join("cache"),
        );
        command
    }

    pub fn context(&self, options: &[&str]) -> Command {
        let mut command = self.command(CENTIMANE);
        command.args(["plan", "context"]).args(options);
        command
    }

    pub fn flags(&self, bundle: &str, selector: &str, json: bool) -> Command {
        let mut command = self.context(&["--bundle-id", bundle, "--record", selector]);
        if json {
            command.arg("--json");
        }
        command
    }

    pub fn json_report(&self, bundle: &str, selector: &str) -> Value {
        report(self.flags(bundle, selector, true).output().unwrap())
    }

    pub fn text_report(&self, bundle: &str, selector: &str) -> String {
        delivered(self.flags(bundle, selector, false).output().unwrap())
    }

    pub fn okf(&self, bundle: &str, args: &[&str]) -> Output {
        let output = self
            .command(&self.native)
            .args(["--bundle-id", bundle, "--guidance", "off"])
            .args(args)
            .output()
            .expect("native OKF must run");
        assert_status(&output, 0);
        output
    }

    pub fn ndjson(&self, bundle: &str, args: &[&str]) -> Vec<Value> {
        let output = self.okf(bundle, args);
        String::from_utf8(output.stdout)
            .expect("native OKF output must be UTF-8")
            .lines()
            .map(|line| serde_json::from_str(line).expect("native OKF must print NDJSON"))
            .collect()
    }

    pub fn git(&self, args: &[&str]) -> Vec<u8> {
        let output = self
            .command("git")
            .args(args)
            .output()
            .expect("git must run");
        assert_status(&output, 0);
        output.stdout
    }

    pub fn interpose(&self, command: &mut Command, interception: &str) -> Output {
        let bin = self.root.path().join("bin");
        write_executable(
            &bin.join("okf"),
            format!(
                "#!/bin/sh\nset -eu\n{interception}\nexec \"$CENTIMANE_TEST_NATIVE_OKF\" \"$@\"\n",
            ),
        );
        let path = path_with_first(bin);
        command
            .env("PATH", path)
            .env("CENTIMANE_TEST_NATIVE_OKF", &self.native)
            .output()
            .expect("the interposed command must run")
    }
}
