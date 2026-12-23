use std::{
    collections::HashMap,
    process::{Command, Stdio},
    time::SystemTime,
};

fn device_inventory_command(now: SystemTime) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_device-inventory"));
    cmd.arg(format!(
        "--inventory={}/for_each_environment-{}",
        env!("CARGO_TARGET_TMPDIR"),
        now.duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    ))
    .arg("--offline")
    .env("RUST_LOG", "debug");
    cmd
}

fn add_device(now: SystemTime, arguments: &[&str]) {
    let status = device_inventory_command(now)
        .arg("add")
        .args(arguments)
        .status()
        .unwrap();
    assert!(status.success());
}


fn for_each_environment(now: SystemTime, alias: &str) -> HashMap<String, String> {
    let output = device_inventory_command(now)
        .env("AXIS_DEVICE_SSH_PORT", "1111")
        .env("AXIS_DEVICE_HTTP_PORT", "2222")
        .env("AXIS_DEVICE_HTTPS_PORT", "3333")
        .args(["for-each", "--alias", alias, "--", "env"])
        .stderr(Stdio::inherit())
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(k, _)| k.starts_with("AXIS_DEVICE_"))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn for_each_does_not_leak_ports_from_parent_environment() {
    let now = SystemTime::now();

    add_device(
        now,
        &["without-ports", "without-ports.local", "root", "pass"],
    );
    add_device(
        now,
        &[
            "with-ports",
            "192.0.2.1",
            "root",
            "pass",
            "--http-port=8080",
            "--https-port=8443",
            "--ssh-port=2022",
        ],
    );

    let env = for_each_environment(now, "without-ports");
    assert_eq!(env["AXIS_DEVICE_ALIAS"], "without-ports");
    assert_eq!(env["AXIS_DEVICE_IP"], "without-ports.local");
    assert_eq!(env.get("AXIS_DEVICE_SSH_PORT"), None);
    assert_eq!(env.get("AXIS_DEVICE_HTTP_PORT"), None);
    assert_eq!(env.get("AXIS_DEVICE_HTTPS_PORT"), None);

    let env = for_each_environment(now, "with-ports");
    assert_eq!(env["AXIS_DEVICE_ALIAS"], "with-ports");
    assert_eq!(env["AXIS_DEVICE_IP"], "192.0.2.1");
    assert_eq!(env["AXIS_DEVICE_SSH_PORT"], "2022");
    assert_eq!(env["AXIS_DEVICE_HTTP_PORT"], "8080");
    assert_eq!(env["AXIS_DEVICE_HTTPS_PORT"], "8443");
}
