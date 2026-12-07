use crate::git::git;
use crate::plan_exchange::{RetirementBaseline, RetirementRequest};
use crate::plan_read::read_retirement_references;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const REFERENCE_LIMIT: &str = "Native backlinks cover the selected Planning bundle. Check authored indexes, other bundles, and reliance expressed in prose separately.";

fn push_scope_entry(scope: &mut Value, key: &str, entry: Value) -> Result<()> {
    scope[key]
        .as_array_mut()
        .with_context(|| format!("retirement scope {key} sources"))?
        .push(entry);
    Ok(())
}

pub(crate) fn assess(cwd: &Path, request: &RetirementRequest) -> Result<Value> {
    let repository = request.repository.as_str();
    let record = serde_json::to_value(&request.record)
        .context("cannot encode the retirement record selector")?;
    let references = read_retirement_references(cwd, &request.bundle, &record)?;
    let mut scope = references.scope;
    push_scope_entry(&mut scope, "requested", json!({"repository": repository}))?;
    let mut recovery = json!({"repository": repository, "final_file": request.final_file});
    if let Some(baseline) = &request.baseline {
        recovery["baseline"] =
            serde_json::to_value(baseline).context("cannot encode the recovery baseline")?;
    }
    let (status, reason) = match open_repository(cwd, repository, references.bundle_root.as_deref())
    {
        Ok(root) => {
            push_scope_entry(&mut scope, "examined", json!({"repository": root}))?;
            compare_recovery(&root, &request.final_file, request.baseline.as_ref())?
        }
        Err(error) => {
            let reason = format!("{error:#}");
            push_scope_entry(
                &mut scope,
                "unavailable",
                json!({"repository": repository, "reason": reason}),
            )?;
            scope["complete"] = json!(false);
            ("repository-unavailable", reason)
        }
    };
    recovery["status"] = json!(status);
    recovery["reason"] = json!(reason);
    Ok(json!({
        "operation": "retirement-preflight",
        "scope": scope,
        "result": {
            "selection": references.selection,
            "incoming": references.incoming,
            "reference_limit": REFERENCE_LIMIT,
            "recovery": recovery,
        },
    }))
}

fn open_repository(cwd: &Path, repository: &str, bundle_root: Option<&str>) -> Result<PathBuf> {
    let root = cwd
        .join(repository)
        .canonicalize()
        .context("cannot locate selected repository")?;
    let git_root = |dir: &Path| -> Result<PathBuf> {
        let output = git(dir, &["rev-parse", "--show-toplevel"]).context("cannot invoke Git")?;
        ensure!(
            output.status.success(),
            "Git cannot resolve a worktree at {}",
            dir.display()
        );
        let path = std::str::from_utf8(&output.stdout)
            .context("Git printed a non-UTF-8 worktree root")?
            .trim_end_matches('\n');
        Path::new(path)
            .canonicalize()
            .context("cannot locate Git worktree root")
    };
    ensure!(
        git_root(&root)? == root,
        "selected repository must be its Git worktree root"
    );
    if let Some(bundle_root) = bundle_root {
        ensure!(
            git_root(Path::new(bundle_root))? == root,
            "selected repository does not own the Planning bundle"
        );
    }
    Ok(root)
}

fn compare_recovery(
    root: &Path,
    final_path: &str,
    baseline: Option<&RetirementBaseline>,
) -> Result<(&'static str, String)> {
    let Some(RetirementBaseline { revision, path }) = baseline else {
        return Ok((
            "baseline-unavailable",
            "No recovery revision and path were supplied.".to_owned(),
        ));
    };
    let (revision, path) = (revision.as_str(), path.as_str());
    let resolved = git(
        root,
        &["rev-parse", "--verify", &format!("{revision}^{{commit}}")],
    )
    .context("cannot invoke git rev-parse to verify the recovery revision")?;
    if !resolved.status.success()
        || !String::from_utf8_lossy(&resolved.stdout)
            .trim_end_matches('\n')
            .eq_ignore_ascii_case(revision)
    {
        return Ok((
            "revision-unavailable",
            "Git could not resolve the requested exact local commit.".to_owned(),
        ));
    }
    let tree = git(root, &["ls-tree", "-z", revision, "--", path])
        .context("cannot invoke git ls-tree to read the baseline path")?;
    if !tree.status.success() {
        return Ok((
            "baseline-unavailable",
            "Git could not read the selected commit tree.".to_owned(),
        ));
    }
    if tree.stdout.is_empty() {
        return Ok((
            "path-absent",
            "The supplied baseline path is absent from the commit.".to_owned(),
        ));
    }
    let line = std::str::from_utf8(&tree.stdout)
        .context("git ls-tree printed a non-UTF-8 baseline entry")?;
    let (entry, entry_path) = line.split_once('\t').context("invalid Git tree entry")?;
    ensure!(
        entry_path.strip_suffix('\0') == Some(path),
        "Git did not return the exact baseline path"
    );
    let parts: Vec<_> = entry.split_ascii_whitespace().collect();
    let [mode, kind, object] = parts.as_slice() else {
        anyhow::bail!("invalid Git tree metadata");
    };
    if !matches!(*mode, "100644" | "100755") || *kind != "blob" {
        return Ok((
            "incompatible-path-type",
            format!("The baseline path is not a regular Git file (mode {mode})."),
        ));
    }
    let blob = git(root, &["cat-file", "blob", object])
        .context("cannot invoke git cat-file to read the baseline blob")?;
    if !blob.status.success() {
        return Ok((
            "baseline-unavailable",
            "Git could not read the selected regular file blob.".to_owned(),
        ));
    }
    let expected_len = u64::try_from(blob.stdout.len()).unwrap_or(u64::MAX);
    let current = match read_final_file(root, final_path, expected_len) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Ok(different_bytes()),
        Err(error) => {
            let status = if error.kind() == io::ErrorKind::InvalidData {
                "incompatible-path-type"
            } else {
                "final-file-unavailable"
            };
            return Ok((
                status,
                format!("Cannot read the designated final file: {error}"),
            ));
        }
    };
    Ok(if blob.stdout == current {
        (
            "exact-match",
            "The recovered bytes match the designated final file byte for byte.".to_owned(),
        )
    } else {
        different_bytes()
    })
}

fn different_bytes() -> (&'static str, String) {
    (
        "different-bytes",
        "The recovered bytes differ from the designated final file.".to_owned(),
    )
}

/// Read the final file's bytes, or return `None` without reading them when its length is not
/// `expected_len`. A file that grows meanwhile is read only one byte past `expected_len`.
#[cfg(unix)]
fn read_final_file(root: &Path, path: &str, expected_len: u64) -> io::Result<Option<Vec<u8>>> {
    use rustix::fs::{AtFlags, FileType, Mode, OFlags, open, openat, statat};
    let mut directory = open(
        root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    let mut parts = path.split('/').peekable();
    while let Some(part) = parts.next() {
        let expected = if parts.peek().is_some() {
            FileType::Directory
        } else {
            FileType::RegularFile
        };
        let metadata = statat(&directory, part, AtFlags::SYMLINK_NOFOLLOW)?;
        if FileType::from_raw_mode(metadata.st_mode) != expected {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{part:?} is not the required regular file or directory"),
            ));
        }
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        if expected == FileType::Directory {
            directory = openat(&directory, part, flags | OFlags::DIRECTORY, Mode::empty())?;
        } else {
            let mut file = fs::File::from(openat(&directory, part, flags, Mode::empty())?);
            let metadata = file.metadata()?;
            if !metadata.is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "The final path changed to a nonregular file",
                ));
            }
            if metadata.len() != expected_len {
                return Ok(None);
            }
            let mut bytes = Vec::new();
            (&mut file)
                .take(expected_len.saturating_add(1))
                .read_to_end(&mut bytes)?;
            return Ok(Some(bytes));
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "The final file path is empty",
    ))
}

pub(crate) fn format_retirement(report: &Value) -> Result<String> {
    let mut text = String::from("Planning retirement preflight\n");
    writeln!(
        text,
        "Scope {}",
        if report["scope"]["complete"] == true {
            "complete"
        } else {
            "incomplete"
        }
    )?;
    for key in ["requested", "examined", "unavailable"] {
        for source in report["scope"][key].as_array().into_iter().flatten() {
            if let Some(bundle) = source["bundle"].as_str() {
                write!(text, "  {key} Planning bundle {bundle}")?;
            } else {
                write!(text, "  {key} repository {}", source["repository"])?;
            }
            if source["working_tree"] == true {
                write!(text, " (working tree)")?;
            }
            for field in ["revision", "reason"] {
                if let Some(value) = source[field].as_str() {
                    write!(text, " · {value}")?;
                }
            }
            writeln!(text)?;
        }
    }
    let result = &report["result"];
    let selection = &result["selection"];
    let selector = &selection["selector"];
    let record = selector["planning_id"]
        .as_str()
        .or_else(|| selector["id"].as_str())
        .context("missing record selector")?;
    writeln!(
        text,
        "Selection {}:{record} · {}",
        as_text(selector, "bundle")?,
        as_text(selection, "status")?
    )?;
    if let Some(record) = selection.get("record") {
        write!(text, "  {}", endpoint(record)?)?;
        if let Some(id) = selection["planning_id"].as_str() {
            write!(text, " ({id})")?;
        }
        writeln!(text)?;
    }
    if let Some(reason) = selection["reason"].as_str() {
        writeln!(text, "  {reason}")?;
    }
    for matched in selection["matches"].as_array().into_iter().flatten() {
        writeln!(text, "  Match {}", endpoint(matched)?)?;
    }
    let incoming = result["incoming"]
        .as_array()
        .context("missing incoming references")?;
    writeln!(text, "Incoming references reported {}", incoming.len())?;
    writeln!(text, "{}", REFERENCE_LIMIT)?;
    for occurrence in incoming {
        let edge = &occurrence["edge"];
        let relationship = &edge["relationship"];
        let kind = relationship["authored_kind"]
            .as_str()
            .unwrap_or("reference");
        writeln!(
            text,
            "  {} {kind} {} · {}",
            endpoint(&edge["source"])?,
            endpoint(&edge["target"])?,
            as_text(edge, "location")?
        )?;
        writeln!(
            text,
            "    Resource {} · {} · {}",
            edge["resource"],
            as_text(edge, "status")?,
            as_text(edge, "evidence")?
        )?;
        if let Some(raw) = relationship["raw_reference"].as_str() {
            writeln!(text, "    Authored reference {raw:?}")?;
        }
        if let Some(rule) = relationship["rule"].as_str() {
            writeln!(text, "    Ontology rule {rule}")?;
        }
        for (label, value) in [
            ("Reference rule", &edge["reference_rule"]),
            ("Snapshot", &edge["snapshot"]),
            ("Fingerprint status", &edge["fingerprint_status"]),
        ] {
            if !value.is_null() {
                writeln!(text, "    {label} {value}")?;
            }
        }
        if let Some(dependent) = occurrence.get("dependent") {
            write!(text, "    Dependent")?;
            for field in ["type", "planning_id", "state", "reason"] {
                if let Some(value) = dependent[field].as_str() {
                    write!(text, " · {value}")?;
                }
            }
            writeln!(text)?;
        }
    }
    let recovery = &result["recovery"];
    writeln!(
        text,
        "Recovery {} · {}",
        as_text(recovery, "status")?,
        as_text(recovery, "reason")?
    )?;
    writeln!(text, "  Repository {}", recovery["repository"])?;
    writeln!(text, "  Designated final file {}", recovery["final_file"])?;
    if let Some(baseline) = recovery.get("baseline") {
        writeln!(
            text,
            "  Baseline {} at {}",
            baseline["path"],
            as_text(baseline, "revision")?
        )?;
    }
    Ok(text)
}

fn as_text<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .with_context(|| format!("missing {key}"))
}

fn endpoint(record: &Value) -> Result<String> {
    let mut label = format!("{}:{}", as_text(record, "bundle")?, as_text(record, "id")?);
    if let Some(version) = record["version"].as_str() {
        write!(label, " ({version})")?;
    }
    Ok(label)
}

#[cfg(not(unix))]
fn read_final_file(_root: &Path, _path: &str, _expected_len: u64) -> io::Result<Option<Vec<u8>>> {
    // The comparison relies on descriptor-relative, no-follow traversal, which is only
    // implemented for Unix hosts; elsewhere report the final file as unavailable.
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "a symlink-safe final-file read is only supported on Unix hosts",
    ))
}
