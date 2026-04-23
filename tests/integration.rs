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
fn test_air_subcommand_help() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["air", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("air quality"));
}

#[test]
fn test_marine_subcommand_help() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["marine", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("marine"));
}

#[test]
fn test_now_invalid_format() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["now", "london", "--format", "xml"])
        .assert()
        .failure();
}

#[test]
fn test_now_invalid_units() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["now", "london", "--units", "kelvin"])
        .assert()
        .failure();
}

#[test]
fn test_forecast_missing_location() {
    Command::cargo_bin("wx")
        .unwrap()
        .arg("forecast")
        .assert()
        .failure();
}

#[test]
fn test_forecast_invalid_format() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["forecast", "london", "--format", "yaml"])
        .assert()
        .failure();
}

#[test]
fn test_forecast_invalid_units() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["forecast", "london", "--units", "kelvin"])
        .assert()
        .failure();
}

#[test]
fn test_history_missing_location() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["history", "--start", "2026-01-01", "--end", "2026-01-03"])
        .assert()
        .failure();
}

#[test]
fn test_history_missing_start_flag() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["history", "london", "--end", "2026-01-03"])
        .assert()
        .failure();
}

#[test]
fn test_history_missing_end_flag() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["history", "london", "--start", "2026-01-01"])
        .assert()
        .failure();
}

#[test]
fn test_now_missing_location() {
    Command::cargo_bin("wx")
        .unwrap()
        .arg("now")
        .assert()
        .failure();
}

#[test]
fn test_air_missing_location() {
    Command::cargo_bin("wx")
        .unwrap()
        .arg("air")
        .assert()
        .failure();
}

#[test]
fn test_marine_missing_location() {
    Command::cargo_bin("wx")
        .unwrap()
        .arg("marine")
        .assert()
        .failure();
}

#[test]
fn test_air_invalid_format() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["air", "london", "--format", "xml"])
        .assert()
        .failure();
}

#[test]
fn test_marine_invalid_format() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["marine", "london", "--format", "yaml"])
        .assert()
        .failure();
}

#[test]
fn test_marine_invalid_units() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["marine", "london", "--units", "kelvin"])
        .assert()
        .failure();
}

#[test]
fn test_history_invalid_format() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["history", "london", "--start", "2026-01-01", "--end", "2026-01-03", "--format", "xml"])
        .assert()
        .failure();
}

#[test]
fn test_history_invalid_units() {
    Command::cargo_bin("wx")
        .unwrap()
        .args(["history", "london", "--start", "2026-01-01", "--end", "2026-01-03", "--units", "kelvin"])
        .assert()
        .failure();
}
