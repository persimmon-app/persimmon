// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! rs-vips links `-lvips` without saying where libvips lives. With the
//! `vips` feature, ask pkg-config for the library folder; without
//! pkg-config, fall back to the linker's default search path.

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // The answer changes with these, so a build after setting them asks again.
    for var in [
        "PKG_CONFIG_PATH",
        "PKG_CONFIG_LIBDIR",
        "PKG_CONFIG_SYSROOT_DIR",
    ] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    if std::env::var_os("CARGO_FEATURE_VIPS").is_none() {
        return;
    }
    for dir in vips_lib_dirs() {
        println!("cargo:rustc-link-search=native={dir}");
    }
}

/// The folders libvips links from. `--libs-only-L` fails when one of
/// vips.pc's private requirements can't be found (Homebrew keeps libarchive
/// out of pkg-config's sight), so fall back to each `libdir` of the libraries
/// rs-vips links (vips, glib-2.0, gobject-2.0), which needs none of them.
fn vips_lib_dirs() -> Vec<String> {
    if let Some(out) = pkg_config(&["--libs-only-L", "vips"]) {
        return out
            .split_whitespace()
            .filter_map(|f| f.strip_prefix("-L"))
            .map(str::to_owned)
            .collect();
    }
    let mut dirs: Vec<String> = Vec::new();
    for lib in ["vips", "glib-2.0", "gobject-2.0"] {
        if let Some(dir) = pkg_config(&["--variable=libdir", lib]) {
            let dir = dir.trim().to_owned();
            if !dir.is_empty() && !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    }
    dirs
}

/// pkg-config's output, or None if it isn't installed or fails.
fn pkg_config(args: &[&str]) -> Option<String> {
    let out = Command::new("pkg-config").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}
