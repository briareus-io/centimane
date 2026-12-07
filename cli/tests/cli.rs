use std::fs;
use std::process::Command;

const CENTIMANE: &str = env!("CARGO_BIN_EXE_centimane");

#[test]
fn help_version_and_usage_work_without_configuration_or_okf() {
    let scratch = tempfile::tempdir().unwrap();
    for (args, expected, marker) in [
        (vec!["--help"], 0, "Usage: centimane [--help | --version]"),
        (
            vec!["--version"],
            0,
            concat!("centimane ", env!("CARGO_PKG_VERSION"), "\n"),
        ),
        (vec!["guidance", "--help"], 0, "Usage: centimane guidance"),
        (
            vec!["guidance", "check", "--help"],
            0,
            "Usage: centimane guidance check",
        ),
        (vec!["plan", "--help"], 0, "Usage: centimane plan"),
        (
            vec!["plan", "context", "--help"],
            0,
            "Usage: centimane plan context",
        ),
        (
            vec!["plan", "available", "--help"],
            0,
            "Usage: centimane plan available",
        ),
        (
            vec!["plan", "check", "--help"],
            0,
            "Usage: centimane plan check",
        ),
        (
            vec!["plan", "parallel", "--help"],
            0,
            "Usage: centimane plan parallel",
        ),
        (
            vec!["plan", "prepare-dispatch", "--help"],
            0,
            "Usage: centimane plan prepare-dispatch",
        ),
        (
            vec!["plan", "depend", "--help"],
            0,
            "Usage: centimane plan depend",
        ),
        (vec![], 2, "missing command"),
        (vec!["plan"], 2, "missing plan subcommand"),
        (vec!["plan", "available"], 2, "requires --bundle-id"),
        (vec!["plan", "check"], 2, "requires --bundle-id"),
        (vec!["plan", "parallel"], 2, "requires --bundle-id"),
        (vec!["plan", "prepare-dispatch"], 2, "requires --bundle-id"),
        (vec!["plan", "depend"], 2, "requires --bundle-id"),
        (
            vec![
                "plan",
                "context",
                "--bundle-id",
                "invoice.planning",
                "--record",
                "EXPORT-2",
                "--full",
                "--json",
            ],
            2,
            "--full",
        ),
        (
            vec![
                "plan",
                "prepare-dispatch",
                "--request",
                "-",
                "--json",
                "--full",
            ],
            2,
            "--full",
        ),
        (
            vec!["render", "--help"],
            2,
            "unknown command or global option \"render\"",
        ),
    ] {
        let output = Command::new(CENTIMANE)
            .current_dir(scratch.path())
            .args(&args)
            .env("PATH", "")
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(expected),
            "args: {args:?}, stdout: {}, stderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
        if expected == 0 {
            assert!(output.stderr.is_empty());
            let text = String::from_utf8(output.stdout).unwrap();
            assert!(text.contains(marker), "args: {args:?}, stdout: {text}");
            if args == ["--help"] {
                let commands: Vec<_> = text
                    .split_once("Commands:\n")
                    .unwrap()
                    .1
                    .split_once("\n\n")
                    .unwrap()
                    .0
                    .lines()
                    .map(|line| line.split_whitespace().next().unwrap())
                    .collect();
                assert_eq!(commands, ["guidance", "plan"]);
            }
            if matches!(
                args.as_slice(),
                ["plan", "context" | "prepare-dispatch", "--help"]
            ) {
                assert!(text.contains("[--json | --full]"), "{text}");
                assert!(
                    text.lines()
                        .any(|line| line.trim_start().starts_with("--full ")
                            && line.contains("every resolved passage")),
                    "{text}"
                );
            }
            if args == ["plan", "--help"] {
                for operation in [
                    "context",
                    "available",
                    "parallel",
                    "prepare-dispatch",
                    "depend",
                ] {
                    assert!(
                        text.lines()
                            .any(|line| line.starts_with(&format!("  {operation} ")))
                    );
                }
            }
        } else {
            assert!(output.stdout.is_empty());
            assert!(output.stderr.starts_with(b"centimane: "));
            assert!(String::from_utf8_lossy(&output.stderr).contains(marker));
        }
    }
    assert_eq!(fs::read_dir(scratch.path()).unwrap().count(), 0);
}
