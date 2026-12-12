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
    for path in ["README.md", "README.zh_CN.md", "src/markdown_fences.rs"] {
        println!("cargo:rerun-if-changed={path}");
    }

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo must set OUT_DIR"));
    for (readme, output) in [("README.md", "readme_en.md"), ("README.zh_CN.md", "readme_zh_cn.md")] {
        let markdown = fs::read_to_string(readme).unwrap_or_else(|error| panic!("failed to read {readme}: {error}"));
        let snippets = markdown_fences::extract_rust_snippets(&markdown);
        assert!(!snippets.is_empty(), "{readme} contains no Rust snippets");

        let mut doctest = String::new();
        for snippet in snippets {
            doctest.push_str("```rust\n");
            doctest.push_str(&snippet);
            doctest.push_str("\n```\n\n");
        }
        fs::write(out_dir.join(output), doctest).unwrap_or_else(|error| panic!("failed to write {output}: {error}"));
    }
}
