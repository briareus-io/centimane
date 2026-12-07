use anyhow::{Context, Result, bail, ensure};
use std::path::{Path, PathBuf};
use yaml_serde::Mapping;

pub(super) fn safe_path(path: &str) -> Result<()> {
    let windows_drive =
        path.as_bytes().get(1) == Some(&b':') && path.as_bytes()[0].is_ascii_alphabetic();
    ensure!(
        !path.trim().is_empty()
            && !windows_drive
            && !path.contains('\\')
            && !path.chars().any(char::is_control)
            && path.split('/').all(|part| !matches!(part, "" | "." | "..")),
        "unsafe relative path {path:?}"
    );
    Ok(())
}

pub(super) fn contained_file(root: &Path, relative: &str) -> Result<PathBuf> {
    safe_path(relative)?;
    let path = root.join(relative);
    let canonical = path
        .canonicalize()
        .with_context(|| format!("resolve source file {}", path.display()))?;
    ensure!(
        canonical.starts_with(root) && canonical.is_file(),
        "source {} must be a regular file within {}",
        path.display(),
        root.display()
    );
    Ok(canonical)
}

pub(super) fn parse_frontmatter(raw: &str) -> Result<Mapping> {
    let normalized = raw.replace("\r\n", "\n");
    let Some(content) = normalized.strip_prefix("---\n") else {
        bail!("expected YAML frontmatter delimited by ---");
    };
    let mut yaml_end = 0;
    for line in content.split_inclusive('\n') {
        if line.strip_suffix('\n').unwrap_or(line) == "---" {
            return yaml_serde::from_str(&content[..yaml_end]).context("invalid YAML frontmatter");
        }
        yaml_end += line.len();
    }
    bail!("missing closing YAML frontmatter delimiter");
}

pub(super) fn valid_slug(value: &str) -> bool {
    value.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && value.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}
