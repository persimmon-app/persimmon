// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

use std::process::Command;

const PRSM: &str = env!("CARGO_BIN_EXE_prsm");

#[test]
fn prints_its_version() {
    let out = Command::new(PRSM).arg("--version").output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        format!("prsm {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn rejects_unknown_arguments_with_exit_code_2() {
    let out = Command::new(PRSM).arg("--frobnicate").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

/// The workspace is one version (Phase 3.5's D11): `prsm`, the engine and
/// the app are released together.
#[test]
fn every_crate_is_at_the_workspace_version() {
    let root = include_str!("../../../Cargo.toml");
    let cli = include_str!("../Cargo.toml");
    assert!(
        root.contains("\nversion = \"0.6.0\""),
        "the workspace isn't at 0.6.0"
    );
    assert!(
        cli.contains("persimmon-core = { path = \"../persimmon-core\", version = \"0.6.0\""),
        "prsm doesn't ask for persimmon-core 0.6.0"
    );
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.6.0");
}
