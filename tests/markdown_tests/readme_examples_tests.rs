// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn test_readme_rust_examples_compile() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output_dir = markdown_doctest_output_dir(&manifest_dir, std::process::id());
    recreate_dir(&output_dir);

    let documents = [
        ("readme_en", manifest_dir.join("README.md")),
        ("readme_zh_cn", manifest_dir.join("README.zh_CN.md")),
        ("guide_en", manifest_dir.join("doc/user_guide.md")),
        ("guide_zh_cn", manifest_dir.join("doc/user_guide.zh_CN.md")),
    ];

    for (name, path) in documents {
        let snippets = extract_rust_snippets(&path);
        assert!(!snippets.is_empty(), "{} should contain Rust snippets", path.display());
        compile_snippets(&manifest_dir, &output_dir, name, &snippets);
    }
}

#[test]
fn test_extract() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output_dir = markdown_doctest_output_dir(&manifest_dir, std::process::id());
    fs::create_dir_all(&output_dir).expect("failed to create markdown doctest directory");
    let path = output_dir.join("extract-fixture.md");
    fs::write(
        &path,
        "```rust\nfn first() {}\n```\n\n```toml\nname = 'not rust'\n```\n\n```rs\nfn second() {}\n```\n\n```text\nnot rust\n```\n\n```rust,compile_fail\nthis is intentionally invalid\n```\n",
    )
    .expect("failed to write markdown extraction fixture");

    assert_eq!(extract_rust_snippets(&path).len(), 2);
}

#[test]
fn test_normalize_self_contained_rust_snippets_with_and_without_main() {
    let with_main = normalize_snippet("fn main() { let _value = 1; }");
    let without_main = normalize_snippet("let _value = 1;");

    assert!(with_main.contains("fn main() { let _value = 1; }"));
    assert!(without_main.contains("fn main() {\nlet _value = 1;\n}"));
}

/// Verifies that each test process uses an isolated markdown doctest directory.
#[test]
fn test_markdown_doctest_output_dir_is_process_scoped() {
    let manifest_dir = Path::new("project-root");

    assert_eq!(
        markdown_doctest_output_dir(manifest_dir, 42),
        manifest_dir.join("target/markdown-doctest-42"),
    );
}

/// Builds a temporary markdown doctest directory unique to a test process.
fn markdown_doctest_output_dir(manifest_dir: &Path, process_id: u32) -> PathBuf {
    manifest_dir.join(format!("target/markdown-doctest-{process_id}"))
}

/// Removes any previous output for this test process, then creates its
/// directory.
fn recreate_dir(path: &Path) {
    if path.exists() {
        fs::remove_dir_all(path).expect("failed to remove old markdown doctest directory");
    }
    fs::create_dir_all(path).expect("failed to create markdown doctest directory");
}

/// Collects complete fenced code blocks tagged `rust` or `rs` from a Markdown
/// file.
fn extract_rust_snippets(path: &Path) -> Vec<String> {
    let content = fs::read_to_string(path).expect("failed to read markdown file");
    let mut snippets = Vec::new();
    let mut in_rust = false;
    let mut current = String::new();

    for line in content.lines() {
        if let Some(language) = line.trim_start().strip_prefix("```") {
            if in_rust {
                snippets.push(current.trim().to_owned());
                current.clear();
                in_rust = false;
                continue;
            }
            in_rust = is_rust_fence(language);
            continue;
        }

        if in_rust {
            current.push_str(line);
            current.push('\n');
        }
    }

    snippets
}

/// Returns whether a fence language tag names Rust, allowing `rust` or `rs`.
fn is_rust_fence(language: &str) -> bool {
    let mut tags = language
        .trim()
        .split(|ch: char| ch == ',' || ch.is_whitespace())
        .filter(|tag| !tag.is_empty());
    matches!(tags.next(), Some("rust" | "rs")) && !tags.any(|tag| tag == "compile_fail" || tag == "doctest")
}

/// Writes snippets as standalone binaries and checks them with the local crate
/// dependency.
fn compile_snippets(manifest_dir: &Path, output_dir: &Path, name: &str, snippets: &[String]) {
    let crate_dir = output_dir.join(name);
    let bin_dir = crate_dir.join("src/bin");
    fs::create_dir_all(&bin_dir).expect("failed to create snippet bin directory");

    let manifest = build_markdown_doctest_manifest(name, manifest_dir);
    fs::write(crate_dir.join("Cargo.toml"), manifest).expect("failed to write snippet Cargo.toml");

    for (index, snippet) in snippets.iter().enumerate() {
        let source = normalize_snippet(snippet);
        fs::write(bin_dir.join(format!("snippet_{index}.rs")), source)
            .unwrap_or_else(|error| panic!("{} snippet {index}: failed to write source: {error}", name));
    }

    let output = Command::new("cargo")
        .arg("+1.100.1")
        .arg("check")
        .arg("--quiet")
        .arg("--bins")
        .current_dir(&crate_dir)
        .env(
            "CARGO_TARGET_DIR",
            std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| output_dir.join("target").into_os_string()),
        )
        .output()
        .unwrap_or_else(|error| panic!("{}: failed to run cargo check: {error}", name));

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let snippet_index = stderr
            .lines()
            .find_map(|line| {
                let marker = "snippet_";
                let start = line.find(marker)? + marker.len();
                let digits: String = line[start..].chars().take_while(char::is_ascii_digit).collect();
                digits.parse::<usize>().ok()
            })
            .unwrap_or(0);
        let path = match name {
            "readme_en" => manifest_dir.join("README.md"),
            "readme_zh_cn" => manifest_dir.join("README.zh_CN.md"),
            "guide_en" => manifest_dir.join("doc/user_guide.md"),
            "guide_zh_cn" => manifest_dir.join("doc/user_guide.zh_CN.md"),
            _ => manifest_dir.to_path_buf(),
        };
        panic!(
            "{} snippet {snippet_index} failed to compile:\n{stderr}",
            path.display()
        );
    }
}

/// Builds the temporary manifest used for compiling README snippets.
fn build_markdown_doctest_manifest(name: &str, manifest_dir: &Path) -> String {
    let manifest_path = toml_basic_string(&manifest_dir.display().to_string());

    format!(
        r#"[package]
name = "qubit-atomic-{name}-markdown-doctest"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
qubit-atomic = {{ path = "{manifest_path}" }}
"#
    )
}

/// Escapes a value for use inside a TOML basic string.
fn toml_basic_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\u{0008}' => escaped.push_str("\\b"),
            '\t' => escaped.push_str("\\t"),
            '\n' => escaped.push_str("\\n"),
            '\u{000C}' => escaped.push_str("\\f"),
            '\r' => escaped.push_str("\\r"),
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\u{0000}'..='\u{001F}' | '\u{007F}' => {
                write!(escaped, "\\u{:04X}", ch as u32).expect("writing TOML escape to String should not fail");
            }
            _ => escaped.push(ch),
        }
    }
    escaped
}

/// Adds a `main` wrapper when absent and permits unused items from standalone
/// examples.
fn normalize_snippet(snippet: &str) -> String {
    let allow_example_noise = "#![allow(dead_code, unused_imports, unused_variables)]\n";
    if snippet.contains("fn main") {
        format!("{allow_example_noise}{snippet}\n")
    } else {
        format!("{allow_example_noise}fn main() {{\n{snippet}\n}}\n")
    }
}

/// Verifies that Windows dependency paths are valid TOML basic strings.
#[test]
fn test_build_markdown_doctest_manifest_escapes_windows_dependency_path() {
    let manifest = build_markdown_doctest_manifest("readme_en", Path::new(r"D:\a\rs-atomic\rs-atomic"));

    assert!(
        manifest.contains(r#"qubit-atomic = { path = "D:\\a\\rs-atomic\\rs-atomic" }"#),
        "Windows backslashes must be escaped in the generated TOML manifest:\n{manifest}"
    );
}
