# 代码覆盖率指南

本项目使用 `cargo-llvm-cov` 收集覆盖率。推荐入口是
`./.infra/bin/coverage.sh`：每次调用时由 bootstrap 选择共享管理器和收集器。只有实际固定
版本的构建工具才适用固定版本的说法。该入口检查覆盖率门槛，并生成 CI 使用的报告；脚本
不接受格式等位置参数。

```bash
./.infra/bin/coverage.sh
```

脚本会生成以下报告和摘要（路径相对于仓库根目录）：

- `ci-summary.json` — CI 覆盖率摘要。
- `coverage-badge.json` — Shields 覆盖率徽章数据。
- `coverage-summary.md` — 便于阅读的覆盖率摘要。
- `coverage.json` — 机器可读的覆盖率报告。
- `coverage.txt` — 终端文本覆盖率报告。
- `lcov.info` — LCOV 报告。
- `target/llvm-cov/cobertura.xml` — Cobertura XML 报告。
- `target/llvm-cov/html/index.html` — HTML 报告入口。

覆盖率门禁要求函数覆盖率 ≥95%、行覆盖率 >90%、区域覆盖率 >85%；收集失败或未达到
门槛时脚本返回非零状态。

## 聚焦测试

需要本地生成聚焦报告时，可向 `cargo-llvm-cov` 传入选项。例如，筛选 AtomicRef 测试：

```bash
cargo llvm-cov --test atomic_tests -- atomic::atomic_ref_tests::
```

手工导出报告时使用 `cargo-llvm-cov` 自身的输出选项：

```bash
cargo llvm-cov --html
cargo llvm-cov --lcov --output-path lcov.info
cargo llvm-cov --json --output-path coverage.json
cargo llvm-cov --cobertura --output-path cobertura.xml
```

这些手工命令生成报告；运行 `./.infra/bin/coverage.sh` 才会执行仓库覆盖率门禁。

## 参考

- [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)
- [LLVM Coverage Mapping](https://llvm.org/docs/CoverageMappingFormat.html)
- [English coverage guide](COVERAGE.md)
