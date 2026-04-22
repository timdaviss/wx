use assert_cmd::Command;
use predicates::prelude::*;

/// Integration tests use fixtures via the library's MockHttpClient.
/// These CLI-level tests verify arg parsing and error handling.
/// For tests that exercise command logic with fixtures, see unit tests
/// in each command module (e.g., src/commands/now.rs).

#[test]
fn test_no_args_shows_help() {
    Command::cargo_bin("wx")
        .unwrap()
        .assert()
        .failure()
        .stderr(predicate::str::contains("Usage"));
}

#[test]
fn test_help_flag() {
    Command::cargo_bin("wx")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("A friendly weather CLI"));
}

#[test]
fn test_now_subcommand_help() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["now", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("current weather"));
}

#[test]
fn test_forecast_subcommand_help() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["forecast", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("multi-day forecast"));
}

#[test]
fn test_unknown_subcommand() {
    Command::cargo_bin("wx")
        .unwrap()
        .arg("blizzard")
        .assert()
        .failure();
}

#[test]
fn test_history_subcommand_help() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["history", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("historical weather"));
}

#[test]
fn test_now_invalid_format() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["now", "london", "--format", "xml"])
        .assert()
        .failure();
}
