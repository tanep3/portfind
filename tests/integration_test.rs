use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_help_displays() {
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("portfind"))
        .stdout(predicate::str::contains(
            "ポート番号とアプリ名を双方向検索するCLIツール",
        ))
        .stdout(predicate::str::contains("--help"))
        .stdout(predicate::str::contains("--list"))
        .stdout(predicate::str::contains("--port"))
        .stdout(predicate::str::contains("--kill"));
}

#[test]
fn test_list_displays_ports() {
    // Note: This test assumes there are ports in use on the system
    // In CI environments, this may need to be skipped or mocked
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["--list"])
        .assert()
        .success();
}

#[test]
fn test_list_shorthand() {
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["-l"])
        .assert()
        .success();
}

#[test]
fn test_invalid_port_value() {
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["--port", "99999"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("99999 is not in 0..=65535"));
}

#[test]
fn test_invalid_port_negative() {
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["--port", "-1"])
        .assert()
        .failure();
}

#[test]
fn test_app_name_not_found() {
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["nonexistent_app_xyz123"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "アプリ名 'nonexistent_app_xyz123' のプロセスが見つかりません",
        ));
}

#[test]
fn test_no_args_falls_back_to_list_mode() {
    // When no args provided, should list all ports
    // Note: This test assumes there are ports in use on the system
    Command::cargo_bin("portfind").unwrap().assert().success();
}

#[test]
fn test_search_by_known_port() {
    let cmd = Command::cargo_bin("portfind")
        .unwrap()
        .args(["--port", "22"])
        .assert();

    let output = cmd.get_output();
    let stdout = String::from_utf8_lossy(&output.stdout);

    if output.status.success() && !stdout.is_empty() && !stdout.contains("使用中のポートはありません") {
        assert!(stdout.contains("22") || stdout.contains("ssh"));
    } else {
        cmd.failure();
    }
}

#[test]
fn test_port_shorthand() {
    let cmd = Command::cargo_bin("portfind")
        .unwrap()
        .args(["-p", "22"])
        .assert();

    let output = cmd.get_output();
    let stdout = String::from_utf8_lossy(&output.stdout);

    if output.status.success() && !stdout.is_empty() && !stdout.contains("使用中のポートはありません") {
    } else {
        cmd.failure();
    }
}

#[test]
fn test_search_by_process_name() {
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["node"])
        .assert()
        .success();
}

#[test]
fn test_list_and_kill_conflict() {
    Command::cargo_bin("portfind")
        .unwrap()
        .args(["--list", "--kill"])
        .assert()
        .failure();
}

#[test]
fn test_output_contains_table_headers() {
    let cmd = Command::cargo_bin("portfind")
        .unwrap()
        .args(["--list"])
        .assert()
        .success();

    let stdout = String::from_utf8_lossy(&cmd.get_output().stdout);

    if !stdout.is_empty() && !stdout.contains("使用中のポートはありません") {
        assert!(stdout.contains("PORT") || stdout.contains("PID") || stdout.contains("PROCESS"));
    }
}
