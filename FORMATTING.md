# Code Formatting Guide

## Overview

This project uses the pinned **`nightly-2026-12-12`** Rust toolchain and the repository configuration at `.infra/style/rustfmt.toml`.

## Why Nightly?

The `imports_layout` configuration option is an **unstable feature** that requires nightly Rust. This allows us to format imports with each item on its own line:

```rust
pub use module::{
    Item1,
    Item2,
    Item3,
};
```

**Official Documentation:**
- [Rustfmt Configuration Documentation](https://rust.googlesource.com/rustfmt/+/105cbf8ed517d9e42ae1dc837bdc97cc3ff28175/Configurations.md)
- [GitHub Tracking Issue #5083](https://github.com/rust-lang/rustfmt/issues/5083)

## How to Format Code

### Format check

```bash
./.infra/bin/style-check.sh
```

The script runs the repository style checks. Install the pinned toolchain separately if it is missing.

### Option 2: Manual Command

```bash
cargo +nightly-2026-12-12 fmt --all -- --check --config-path .infra/style/rustfmt.toml
```

## CI/CD Integration

The local style script (`.infra/bin/style-check.sh`) and GitHub Actions workflow (`.github/workflows/ci.yml`) use the repository defaults in `.infra/tools/defaults.toml`:

- **Local checks**: Run `./.infra/bin/style-check.sh` before committing
- **GitHub Actions**: See `.github/workflows/ci.yml`

## Configuration

The formatting configuration is defined in `.infra/style/rustfmt.toml`:

```toml
# Format imports with vertical layout (each item on its own line within braces)
imports_layout = "Vertical"
```

The repository script and explicit command above use this file.

## Important Notes

1. **Formatting requires the pinned nightly toolchain**.
2. **Defaults**: `.infra/tools/defaults.toml` records shared tool versions.

## Troubleshooting

### Format check fails in CI

Make sure your code is formatted before committing:

```bash
./.infra/bin/style-check.sh
```

### Nightly toolchain issues

Reinstall the nightly toolchain:

```bash
rustup toolchain install nightly-2026-12-12 --component rustfmt
```

## References

- [Rustfmt Documentation](https://rust-lang.github.io/rustfmt/)
- [Rustup Documentation](https://rust-lang.github.io/rustup/)

