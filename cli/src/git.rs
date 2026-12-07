use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Runs Git in `root` without inheriting repository-selecting environment variables.
///
/// A caller such as a Git hook can export `GIT_DIR` or `GIT_WORK_TREE` for another repository;
/// clearing them keeps the lookup bound to `root`.
pub(crate) fn git(root: &Path, args: &[&str]) -> io::Result<Output> {
    Command::new("git")
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .env_remove("GIT_ALTERNATE_OBJECT_DIRECTORIES")
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(["--no-replace-objects", "--literal-pathspecs"])
        .args(args)
        .output()
}
