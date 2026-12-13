# 代码覆盖率指南

本项目使用 `cargo-llvm-cov` 收集覆盖率。推荐入口是
`./.infra/bin/coverage.sh`：它运行仓库固定的覆盖率流程、检查门槛，并生成 CI
使用的报告。该脚本不接受格式等位置参数。

```bash
./.infra/bin/coverage.sh
```

脚本会生成以下报告（路径相对于仓库根目录）：

- `coverage.json`
- `coverage.txt`
- `lcov.info`
- `target/llvm-cov/cobertura.xml`
- `target/llvm-cov/html/index.html`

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
