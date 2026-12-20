use assert_cmd::Command;
use predicates::prelude::*;

fn fileflow() -> Command {
    Command::cargo_bin("fileflow").unwrap()
}

#[test]
fn help_lists_all_subcommands() {
    let assert = fileflow().arg("--help").assert().success();
    let output = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    for sub in ["scan", "organize", "undo", "duplicates", "watch", "stats"] {
        assert!(output.contains(sub), "missing `{sub}` in --help");
    }
}

#[test]
fn version_flag_prints_version() {
    fileflow()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn no_subcommand_fails() {
    fileflow().assert().failure();
}

#[test]
fn scan_requires_a_path() {
    fileflow()
        .arg("scan")
        .assert()
        .failure()
        .stderr(predicate::str::contains("<PATH>"));
}

#[test]
fn stub_subcommand_reports_not_implemented() {
    fileflow()
        .args(["organize", "some-dir", "--dry-run"])
        .assert()
        .success()
        .stderr(predicate::str::contains("not implemented"));
}
