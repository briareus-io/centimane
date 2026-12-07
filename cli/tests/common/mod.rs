//! Helpers shared by the integration test crates.
//!
//! Each test crate compiles this module separately and uses a subset of it, so the declaring
//! `mod common;` carries a narrow `expect(dead_code)`.

use serde_json::Value;
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub const CENTIMANE: &str = env!("CARGO_BIN_EXE_centimane");

/// The Planning ontology that Planning fixtures install into a bundle.
pub const PLANNING_ONTOLOGY: &str =
    include_str!("../../../package/harness-src/resources/distribution/planning-ontology.yaml");

const MISSING_OKF: &str = "native OKF >= 0.7.0 must be on PATH; see AGENTS.md";

/// Locates the native OKF executable that the current `PATH` resolves.
pub fn native_okf() -> PathBuf {
    let found = Command::new("/bin/sh")
        .args(["-c", "command -v okf"])
        .output()
        .expect("`/bin/sh -c 'command -v okf'` must run");
    assert!(found.status.success(), "{MISSING_OKF}");
    let path = String::from_utf8(found.stdout).expect("the native OKF path must be UTF-8");
    Path::new(path.trim()).canonicalize().expect(MISSING_OKF)
}

/// Isolates a command from ambient OKF selection and gives it a private native cache.
pub fn isolate_okf(command: &mut Command, cache: impl AsRef<Path>) -> &mut Command {
    command
        .env("OKF_CACHE_DIR", cache.as_ref())
        .env_remove("OKF_BUNDLE")
        .env_remove("OKF_CATALOG_OVERRIDES")
        .env_remove("OKF_SETTINGS_OVERRIDES")
}

/// Asserts the exit code and shows both output streams on a mismatch.
pub fn assert_status(output: &Output, expected: i32) {
    assert_eq!(
        output.status.code(),
        Some(expected),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

/// Asserts a clean success and returns standard output.
pub fn delivered(output: Output) -> String {
    assert_status(&output, 0);
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    String::from_utf8(output.stdout).expect("standard output must be UTF-8")
}

/// Asserts a clean success and parses standard output as one JSON report.
pub fn report(output: Output) -> Value {
    serde_json::from_str(&delivered(output)).expect("standard output must be one JSON report")
}

/// Runs a command with the given standard input.
pub fn with_stdin(mut command: Command, input: &[u8]) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the command must spawn");
    child
        .stdin
        .take()
        .expect("the child must have piped standard input")
        .write_all(input)
        .expect("standard input must be written");
    child
        .wait_with_output()
        .expect("the command must run to completion")
}

/// Writes an executable script, creating its directory.
pub fn write_executable(path: &Path, contents: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().expect("a script path has a directory"))
        .expect("the script directory must be created");
    fs::write(path, contents).expect("the script must be written");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .expect("the script must become executable");
}

/// The current `PATH` with a directory placed first.
pub fn path_with_first(directory: PathBuf) -> OsString {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::join_paths(std::iter::once(directory).chain(std::env::split_paths(&path)))
        .expect("PATH entries must be joinable")
}
