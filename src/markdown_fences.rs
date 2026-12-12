// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

/// Extracts complete Rust and `rs` fenced code blocks from Markdown.
pub(crate) fn extract_rust_snippets(markdown: &str) -> Vec<String> {
    let mut snippets = Vec::new();
    let mut fence: Option<Fence> = None;
    let mut current = String::new();

    for line in markdown.lines() {
        if let Some(open) = fence.as_ref() {
            if is_closing_fence(line, open) {
                if open.accepted {
                    snippets.push(current.trim().to_owned());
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

#[derive(Debug)]
struct Fence {
    symbol: char,
    length: usize,
    accepted: bool,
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

    Some(Fence {
        symbol,
        length,
        accepted: is_rust && !is_skipped,
    })
}

fn is_closing_fence(line: &str, open: &Fence) -> bool {
    let line = line.trim_start();
    let length = line.chars().take_while(|ch| *ch == open.symbol).count();
    length >= open.length && line[open.symbol.len_utf8() * length..].trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::extract_rust_snippets;

    #[test]
    fn test_four_backtick_text_ignores_inner_rust_fence() {
        let markdown = "````text\n```rust\nwrong();\n```\n````\n```rust\nlet x = 1;\n```";

        assert_eq!(extract_rust_snippets(markdown), ["let x = 1;"]);
    }

    #[test]
    fn test_closing_fence_must_match_symbol_and_minimum_length() {
        let markdown = "````rust\nlet x = 1;\n```\nlet y = 2;\n````";

        assert_eq!(extract_rust_snippets(markdown), ["let x = 1;\n```\nlet y = 2;"]);
    }

    #[test]
    fn test_compile_fail_and_ignore_fences_are_skipped() {
        let markdown =
            "```rust,compile_fail\ninvalid();\n```\n```rs ignore\nalso_invalid();\n```\n```rs\nlet x = 1;\n```";

        assert_eq!(extract_rust_snippets(markdown), ["let x = 1;"]);
    }

    #[test]
    fn test_unclosed_rust_fence_is_not_emitted() {
        assert_eq!(extract_rust_snippets("```rust\nlet x = 1;"), Vec::<String>::new());
    }
}
