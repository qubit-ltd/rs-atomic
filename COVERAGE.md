# Code Coverage Guide

This project collects coverage with `cargo-llvm-cov`. The recommended entry point
is `./.infra/bin/coverage.sh`; at invocation, bootstrap selects the shared
manager and collector. A pinned version applies only to build tools that are
actually pinned. The entry point checks coverage thresholds and writes the
reports used by CI. It takes no positional format argument.

```bash
./.infra/bin/coverage.sh
```

The script generates these reports and summaries (paths are relative to the
repository root):

- `ci-summary.json` — CI coverage summary.
- `coverage-badge.json` — Shields coverage badge data.
- `coverage-summary.md` — human-readable coverage summary.
- `coverage.json` — machine-readable coverage report.
- `coverage.txt` — terminal text coverage report.
- `lcov.info` — LCOV report.
- `target/llvm-cov/cobertura.xml` — Cobertura XML report.
- `target/llvm-cov/html/index.html` — HTML report entry point.

The coverage gate requires function coverage ≥95%, line coverage >90%, and
region coverage >85%; the script exits nonzero when collection or a threshold
check fails.

## Focus a test

Pass cargo-llvm-cov options through the documented command line only when you
need a focused local report. For example, this filters to the AtomicRef tests:

```bash
cargo llvm-cov --test atomic_tests -- atomic::atomic_ref_tests::
```

For manual exports, use cargo-llvm-cov's own output options:

```bash
cargo llvm-cov --html
cargo llvm-cov --lcov --output-path lcov.info
cargo llvm-cov --json --output-path coverage.json
cargo llvm-cov --cobertura --output-path cobertura.xml
```

These manual commands generate reports; use `./.infra/bin/coverage.sh` to run
the repository's threshold gate.

## References

- [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)
- [LLVM Coverage Mapping](https://llvm.org/docs/CoverageMappingFormat.html)
- [中文覆盖率指南](COVERAGE.zh_CN.md)
