// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

#[derive(Debug, PartialEq, Eq)]
struct RustSnippet {
    source: String,
    attributes: Vec<String>,
}

/// Extracts complete Rust and `rs` fenced code blocks from Markdown.
fn extract_rust_snippets(markdown: &str) -> Vec<RustSnippet> {
    let mut snippets = Vec::new();
    let mut fence: Option<Fence> = None;
    let mut current = String::new();

    for line in markdown.lines() {
        if let Some(open) = fence.as_ref() {
            if is_closing_fence(line, open) {
                if open.accepted {
                    snippets.push(RustSnippet {
                        source: current.trim().to_owned(),
                        attributes: open.attributes.clone(),
                    });
                }
                current.clear();
                fence = None;
            } else if open.accepted {
                current.push_str(line);
                current.push('\n');
            }
        } else if let Some(open) = parse_opening_fence(line) {
            fence = Some(open);
        }
    }

    snippets
}

/// Renders accepted Markdown snippets as Rustdoc code fences.
pub(crate) fn render_rust_doctests(markdown: &str) -> String {
    let mut doctest = String::new();
    for snippet in extract_rust_snippets(markdown) {
        let fence_length = longest_backtick_run(&snippet.source).saturating_add(1).max(3);
        let fence = "`".repeat(fence_length);
        doctest.push_str(&fence);
        doctest.push_str("rust");
        for attribute in snippet.attributes {
            doctest.push(',');
            doctest.push_str(&attribute);
        }
        doctest.push('\n');
        doctest.push_str(&snippet.source);
        doctest.push('\n');
        doctest.push_str(&fence);
        doctest.push_str("\n\n");
    }
    doctest
}

fn longest_backtick_run(source: &str) -> usize {
    let mut longest = 0;
    let mut current = 0;
    for byte in source.bytes() {
        if byte == b'`' {
            current += 1;
            longest = longest.max(current);
        } else {
            current = 0;
        }
    }
    longest
}

#[derive(Debug)]
struct Fence {
    symbol: char,
    length: usize,
    accepted: bool,
    attributes: Vec<String>,
}

fn parse_opening_fence(line: &str) -> Option<Fence> {
    let line = line.trim_start();
    let symbol = line.chars().next()?;
    if !matches!(symbol, '`' | '~') {
        return None;
    }

    let length = line.chars().take_while(|ch| *ch == symbol).count();
    if length < 3 {
        return None;
    }
    let info = line[symbol.len_utf8() * length..].trim();
    if symbol == '`' && info.contains('`') {
        return None;
    }

    let tags: Vec<&str> = info
        .split(|ch: char| ch == ',' || ch.is_whitespace())
        .filter(|tag| !tag.is_empty())
        .collect();
    let is_rust = matches!(tags.first(), Some(&"rust" | &"rs"));
    let is_skipped = tags.iter().any(|tag| matches!(*tag, "compile_fail" | "ignore"));

    let attributes = if is_rust {
        tags.iter().skip(1).map(|tag| (*tag).to_owned()).collect()
    } else {
        Vec::new()
    };

    Some(Fence {
        symbol,
        length,
        accepted: is_rust && !is_skipped,
        attributes,
    })
}

fn is_closing_fence(line: &str, open: &Fence) -> bool {
    let line = line.trim_start();
    let length = line.chars().take_while(|ch| *ch == open.symbol).count();
    length >= open.length && line[open.symbol.len_utf8() * length..].trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::RustSnippet;
    use super::extract_rust_snippets;
    use super::render_rust_doctests;

    #[test]
    fn test_four_backtick_text_ignores_inner_rust_fence() {
        let markdown = "````text\n```rust\nwrong();\n```\n````\n```rust\nlet x = 1;\n```";

        assert_eq!(
            extract_rust_snippets(markdown),
            [RustSnippet {
                source: "let x = 1;".to_owned(),
                attributes: Vec::new(),
            }]
        );
    }

    #[test]
    fn test_closing_fence_must_match_symbol_and_minimum_length() {
        let markdown = "````rust\nlet x = 1;\n```\nlet y = 2;\n~~~~\n````";

        assert_eq!(
            extract_rust_snippets(markdown),
            [RustSnippet {
                source: "let x = 1;\n```\nlet y = 2;\n~~~~".to_owned(),
                attributes: Vec::new(),
            }]
        );
    }

    #[test]
    fn test_compile_fail_and_ignore_fences_are_skipped() {
        let markdown =
            "```rust,compile_fail\ninvalid();\n```\n```rs ignore\nalso_invalid();\n```\n```rs\nlet x = 1;\n```";

        assert_eq!(
            extract_rust_snippets(markdown),
            [RustSnippet {
                source: "let x = 1;".to_owned(),
                attributes: Vec::new(),
            }]
        );
    }

    #[test]
    fn test_compile_fail_and_ignore_are_skipped_with_other_attributes() {
        let markdown =
            "```rust,compile_fail,allow_fail\ninvalid();\n```\n```rs,test_harness,ignore\nalso_invalid();\n```";

        assert!(extract_rust_snippets(markdown).is_empty());
        assert!(render_rust_doctests(markdown).is_empty());
    }

    #[test]
    fn test_unclosed_rust_fence_is_not_emitted() {
        assert!(extract_rust_snippets("```rust\nlet x = 1;").is_empty());
    }

    #[test]
    fn test_render_preserves_attributes_and_escapes_nested_fences() {
        let markdown = "```rs,no_run\npanic!(\"compile only\");\n```\n```rust,should_panic\npanic!(\"expected\");\n```\n````rust\nlet s = r#\"```\"#;\n````";
        let rendered = render_rust_doctests(markdown);

        assert!(rendered.contains("```rust,no_run\npanic!(\"compile only\");\n```"));
        assert!(rendered.contains("```rust,should_panic\npanic!(\"expected\");\n```"));
        assert!(rendered.contains("````rust\nlet s = r#\"```\"#;\n````"));
    }

    #[test]
    fn test_render_preserves_additional_rustdoc_attributes() {
        let markdown = "```rust,allow_fail\nassert!(true);\n```\n```rs,test_harness\nassert!(true);\n```";

        let rendered = render_rust_doctests(markdown);

        assert!(rendered.contains("```rust,allow_fail\nassert!(true);\n```"));
        assert!(rendered.contains("```rust,test_harness\nassert!(true);\n```"));
    }
}
