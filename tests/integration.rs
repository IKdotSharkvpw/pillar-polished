use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("pillar_polished")
        .unwrap()
        .assert()
        .success();
}