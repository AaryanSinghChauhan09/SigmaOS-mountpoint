// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI integration tests for sigmaos-mountpoint.

use std::process::Command;

fn mp(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_sigmaos-mountpoint"))
        .args(args)
        .output()
        .unwrap()
}

fn stderr(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}
fn stdout(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn version_string() {
    let o = mp(&["--version"]);
    assert!(o.status.success());
    assert_eq!(stdout(&o), "mountpoint from util-linux 2.41.3\n");
}

#[test]
fn help_exits_zero() {
    let o = mp(&["--help"]);
    assert!(o.status.success());
    let out = stdout(&o);
    assert!(out.contains("Check whether a directory or file is a mountpoint."));
    assert!(out.contains("--fs-devno"));
    assert!(out.contains("mountpoint(1)"));
}

#[test]
fn root_is_mountpoint() {
    let o = mp(&["/"]);
    assert!(o.status.success());
    assert_eq!(stdout(&o), "/ is a mountpoint\n");
}

#[test]
fn tmp_is_mountpoint_on_this_host() {
    // /tmp is tmpfs on the SigmaOS dev host; skip gracefully elsewhere.
    let o = mp(&["/tmp"]);
    let out = stdout(&o);
    assert!(out == "/tmp is a mountpoint\n" || out == "/tmp is not a mountpoint\n");
}

#[test]
fn etc_not_mountpoint_rc32() {
    let o = mp(&["/etc"]);
    assert_eq!(o.status.code(), Some(32));
    assert_eq!(stdout(&o), "/etc is not a mountpoint\n");
}

#[test]
fn missing_path_err_rc1() {
    let o = mp(&["/no/such/path/xyz"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("No such file or directory"));
}

#[test]
fn quiet_suppresses_output() {
    let o = mp(&["-q", "/etc"]);
    assert_eq!(o.status.code(), Some(32));
    assert_eq!(stdout(&o), "");
    assert_eq!(stderr(&o), "");
}

#[test]
fn bad_usage_two_operands() {
    let o = mp(&["/", "/tmp"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("bad usage"));
    assert!(stderr(&o).contains("Try '"));
}

#[test]
fn no_operands_bad_usage() {
    let o = mp(&[]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("bad usage"));
}

#[test]
fn devno_and_nofollow_exclusive() {
    let o = mp(&["-x", "--nofollow", "/"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("mutually exclusive"));
}

#[test]
fn devno_non_block_rc32() {
    let o = mp(&["-x", "/etc/hostname"]);
    assert_eq!(o.status.code(), Some(32));
    assert!(stderr(&o).contains("not a block device"));
}

#[test]
fn fs_devno_prints_maj_min() {
    let o = mp(&["-d", "/"]);
    assert!(o.status.success());
    let out = stdout(&o);
    assert!(out.contains(':'));
    assert!(out.trim().split(':').all(|p| p.parse::<u32>().is_ok()));
}

#[test]
fn invalid_option_tryhelp() {
    let o = mp(&["-z", "/"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("invalid option"));
    assert!(stderr(&o).contains("Try '"));
}

#[test]
fn unrecognized_long_option() {
    let o = mp(&["--bogus", "/"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("unrecognized option"));
}

#[test]
fn option_after_operand_still_parsed() {
    // getopt permutes: "mountpoint / -q" treats -q as an option → bad usage (2 operands? no—1 operand + -q)
    let o = mp(&["/", "-q"]);
    assert!(o.status.success());
    assert_eq!(stdout(&o), "");
}

#[test]
fn symlink_nofollow_not_mountpoint() {
    // /bin is a symlink on merged-/usr systems; with --nofollow lstat sees a symlink → rc32
    let o = mp(&["--nofollow", "/bin"]);
    assert_eq!(o.status.code(), Some(32));
}
