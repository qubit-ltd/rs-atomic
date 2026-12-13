// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

#[path = "src/markdown_fences.rs"]
mod markdown_fences;

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    for path in [
        "README.md",
        "README.zh_CN.md",
        "doc/user_guide.md",
        "doc/user_guide.zh_CN.md",
        "src/markdown_fences.rs",
        "tests/fixtures/readme_doctest_boundaries.md",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo must set OUT_DIR"));
    for (readme, output) in [
        ("README.md", "readme_en.md"),
        ("README.zh_CN.md", "readme_zh_cn.md"),
        ("doc/user_guide.md", "guide_en.md"),
        ("doc/user_guide.zh_CN.md", "guide_zh_cn.md"),
    ] {
        let markdown = fs::read_to_string(readme).unwrap_or_else(|error| panic!("failed to read {readme}: {error}"));
        let doctest = markdown_fences::render_rust_doctests(&markdown);
        assert!(!doctest.is_empty(), "{readme} contains no Rust snippets");
        fs::write(out_dir.join(output), doctest).unwrap_or_else(|error| panic!("failed to write {output}: {error}"));
    }

    let fixture = "tests/fixtures/readme_doctest_boundaries.md";
    let markdown = fs::read_to_string(fixture).unwrap_or_else(|error| panic!("failed to read {fixture}: {error}"));
    let doctest = markdown_fences::render_rust_doctests(&markdown);
    assert!(!doctest.is_empty(), "{fixture} contains no Rust snippets");
    fs::write(out_dir.join("readme_doctest_boundaries.md"), doctest)
        .unwrap_or_else(|error| panic!("failed to write readme_doctest_boundaries.md: {error}"));
}
