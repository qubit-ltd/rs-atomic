# rs-atomic 第一轮评审修复实施计划

> 实施阶段逐项执行复选框，并为每个评审编号记录候选证据和关闭判断。

**目标**　修复三个已失败门禁，补足生产路径回归断言，并使公开文档与当前实现一致。

**实现范围**　仅修改 `/data/working/qubit/rust-common/rs-atomic`。保持公开 API、结果形状、默认内存序、布局与后端选择。无破坏性迁移、无跨仓依赖或交付顺序。实施阶段保护既有双语文档改动，并从最终候选与基线 `5c52d9125ee0a83958d05528b41a764a9202be74` 的实际差异选择验证。

## 全局约束

- 实施阶段的每个 Cargo 命令均继承 `CARGO_TARGET_DIR=/data_nvme/cargo/target/paseo/1aec0d97-c2c5-409b-bc6b-ea4e4ceb39f6`。不自行清理该目录。
- 第三方依赖只验证当前约束及构建配置下可解析的最新版。两个 feature 行共用同一候选锁文件；跳过降级、最低版本和旧版兼容，不增加此类机制。workspace 成员 `loom` 使用候选根包 `../`。如必须纳入已约定的未发布依赖，记录其开发分支、最新 SHA 和绝对包目录；当前无需引入。
- 禁止用下游项目作为依赖、测试或门禁。额外运行疑点先核查，证据支持才修复。保留本包必须通过的 CI、测试和覆盖率门禁；实施阶段可修复确实阻塞门禁的源码、测试或工具链问题。
- 常规验收使用最终源码候选的本机证据。其他平台按实记录，交叉编译只作编译证据。仅在明确要求或强制保护时等待对应远程门禁。无发布验收。

## 调度图

| 任务 | 前置 | 最小解锁产物 | 写入集合 | 局部验证与审查 |
| --- | --- | --- | --- | --- |
| T0 | 无 | 冻结的验证输入及待验证记录 | 默认只读 | 依赖预检，立即审查 |
| T1 | T0 | Rustdoc 样式修复 | 三个标量后端及 atomic_ops.rs | 机械检查由 T8 统一执行，批量审查 |
| T2 | T0 | 六个可发现的模型 | loom/tests/atomic_models_tests.rs | 专用入口由 T8 执行，批量审查 |
| T3 | T0 | 生产路径顺序及等值更新断言 | atomic_try_update.rs、src/tests/atomic_count_model_tests.rs、整数测试宏 | 针对性单元和宏测试，立即审查 |
| T4 | T0 | 引用文档和确定性冲突用例 | atomic_ref.rs、atomic_ref_tests.rs | 引用集成测试，批量审查 |
| T5 | T0 | 设计和双语指南契约对齐 | doc/atomic_design.v2.0*.md、doc/atomic_design.v0.19.zh_CN.md、doc/user_guide*.md、atomic.rs、mod.rs、atomic/number_ops.rs | 文档/示例由 T8 验证，批量审查 |
| T6 | T0 | 保留伪围栏的提取器及回归 | src/markdown_fences.rs | 提取器单元测试，批量审查 |
| T7 | T1–T6 | 集成候选的覆盖率闭环 | 按报告选择尚未覆盖的测试文件 | 覆盖率由 T8 执行，立即审查 |
| T8 | T7 | 最终候选和逐项门禁证据 | 验证记录 | 集成门禁，立即审查 |

T1–T6 可并行编辑。所有 Cargo 验证使用同一目标目录，重型命令串行。若 T0 确认须另修本包问题，先记录对应证据和写入路径，再调整相关任务的依赖。

```mermaid
flowchart TD
    T0[T0 固定候选输入] --> T1[T1 Rustdoc 样式]
    T0 --> T2[T2 专用 Loom]
    T0 --> T3[T3 标量与计数断言]
    T0 --> T4[T4 引用快照]
    T0 --> T5[T5 公开契约文档]
    T0 --> T6[T6 Markdown 提取]
    T1 --> T7[T7 覆盖闭环]
    T2 --> T7
    T3 --> T7
    T4 --> T7
    T5 --> T7
    T6 --> T7
    T7 --> T8[T8 最终候选验收]
```

### T0　冻结依赖和复核待验证项

- [ ] `CURRENT_BASELINE_VERIFICATION` 先引用基线预检的 Locking 0 packages 及已知锁摘要 `b55fdea759f0d08af93b15b22faec875af5eb0f6a5bc32300bb4d2d320309428`。候选上运行现有矩阵 preflight 和 `cargo +1.100.1 metadata --locked --format-version 1 --filter-platform x86_64-unknown-linux-gnu`，分别记录默认与 `--no-default-features`。已知直接包及 features 为 arc-swap 1.9.5 无 feature、portable-atomic 1.15.0 default/fallback、loom 0.7.3 default、criterion 0.8.2 cargo_bench_support/default/html_reports/plotters/rayon。若 dry-run 提议更新，先隔离确认差异，再按约束确定并记录候选锁及 feature；不把旧锁作为另一个验证轮次。关闭证据由 T8 绑定最终 SHA、锁摘要和工具版本。
- [ ] `SOURCE_RUNTIME_VERIFICATION` 先对照现有矩阵、原生及 i686 结果，区分已验证路径与特定弱 CAS 调度、引用发布及回收的疑点。由 T3/T4 的确定性断言和 T8 的本机门禁复核；既有跨平台结果只用于其对应提交和配置。若仍缺少适用平台或可控制调度，记录触发条件和限制。只有确认缺陷才改生产语义。

### T1　修复 Rustdoc 样式门禁

- [ ] 采纳 `STYLE_RUSTDOC_GATE_FAILURE`，因为基线本地 style 与远程 verify 同报九项。补齐 `src/atomic/atomic_bool_backend.rs`、`atomic_f32_backend.rs`、`atomic_f64_backend.rs` 各两处后端方法 Rustdoc，说明观测、顺序及结果；在 `src/atomic/atomic_ops.rs` 补弱 CAS 的 Parameters 和条件更新的 Type Parameters、Parameters。保持签名及实现。T8 的 `./.infra/bin/style-check.sh` 和配置的 Clippy 均须退出 0，机械规则不放宽。

### T2　恢复专用 Loom 发现

- [ ] 采纳 `LOOM_SUITE_DISCOVERY_FAILURE`，因为专用入口拒绝未匹配名称的成员。把 `loom/tests/atomic_models_tests.rs` 中六个 `test_reference_*` 改成 `test_loom_reference_*`，保留模型和断言。T8 专用入口须发现并运行六个模型，两个常规 feature 行仍各运行六个。无需修改复用工作流或关闭任务。

### T3　把断言接到实际标量和计数路径

- [ ] 采纳 `WEAK_CAS_SINGLE_ATTEMPT_ASSERTION`。修改 `tests/atomic/macros/atomic_integer_tests.rs` 的 `test_inner_compare_exchange_weak_success`，匹配 `compare_exchange_weak(10, 15)`。`Ok(old)` 断言 `old == 10` 且保存 15；`Err(actual)` 断言 `actual == 10` 且保存 10。保留规范拼写的直接调用和既有重试成功用例。关闭时合法虚假失败和成功均满足断言。
- [ ] 采纳 `COUNT_MODEL_MISSES_PRODUCTION_ORDERING` 和 `EQUAL_CANDIDATE_TEST_MISSES_COMMIT`。在 `src/atomic/atomic_try_update.rs` 的标准整数 `self.try_update(set_order, fetch_order, f)` 实际调用边界增加仅 `cfg(test)` 的线程局部观测。记录传入的序对和该委托返回的 `is_ok()`，以真实标准库委托结果为准。观测在测试内显式启停，退出时恢复先前状态，避免跨测试串扰。非测试构建保持原委托和返回。
- [ ] 在 `src/tests/atomic_count_model_tests.rs` 直接调用普通 `AtomicCount::try_dec()`，从 1 得到 `Ok(0)`，断言记录 `(AcqRel, Acquire, true)`，并检查从零拒绝不产生成功提交。再从 `Atomic<u64>` 的 7 调用 `try_update_with(|v| Ok::<_, ()>((v, v)))`，断言返回 7、存储为 7 且恰有一个成功的真实后端委托。读取序是标准委托的初读及失败序。保留现有 Loom 模型。关闭时检查对应反例，临时把生产递减选为 Relaxed 应使顺序断言失败，临时让等值路径跳过后端直接返回成功应使提交断言失败。反例仅用于实施验证，恢复后复核候选且不交付反例代码。
- [ ] 运行 `cargo +1.100.1 test --locked --lib atomic_count_model_tests` 与 `cargo +1.100.1 test --locked --test atomic_tests test_inner_compare_exchange_weak_success`，修复后的退出码均为 0。

### T4　锁定引用快照的异常、结果和身份

- [ ] 采纳 `REFERENCE_DROP_PANIC_CONTRACT`。在 `src/atomic/atomic_ref.rs` 为引用更新入口写共享说明或链接，区分失败候选、先前观察及失败轮自定义结果的释放，回调或失败轮析构中断，以及成功后最后一个旧快照所有者析构可能中断返回。逐个方法核对该方法实际丢弃或交付的对象。
- [ ] 采纳 `REFERENCE_CUSTOM_RESULT_RETRY_DROP`。在 `tests/atomic/atomic_ref_tests.rs` 给 `try_update_with` 增加两轮用例：初始 1，首轮回调发布不同分配的 11 并返回失败候选及带释放计数的结果；第二轮入口断言首轮结果已释放且输入为该 11 的 Arc，随后生成 12 及可辨认的第二轮结果。断言仅第二轮结果被交付、最终 Arc 是第二轮候选，且成功结果在调用方释放前保持存活。
- [ ] 采纳 `REFERENCE_RETRY_ERROR_IDENTITY_ASSERTION`。两条现有确定性冲突后拒绝用例分别对 `try_fetch_update` 和 `try_update_and_get` 取出 `Err`，以 `Arc::ptr_eq` 断言与 `competing` 相同，同时保留回调次数和存储状态断言。
- [ ] 运行 `cargo +1.100.1 test --locked --test atomic_tests atomic::atomic_ref_tests`，预期退出 0，且关闭三项分别有文档审查、结果释放、错误身份的证据。

### T5　按当前候选统一契约和迁移

- [ ] 采纳 `GENERIC_RMW_CONTRACT`。在 `doc/atomic_design.v0.19.zh_CN.md` 与 `src/atomic/atomic/number_ops.rs` 说明普通标量加减和具体类型有序方法的区别，撤回仅凭 `T: AtomicNumber` 就能调用任意有序加减的描述。检查公开方法和约束原样保留。
- [ ] 采纳 `ORDERED_MIGRATION_COVERAGE`。在两份 `doc/user_guide*.md` 限定哪些同名方法可直接迁移，给出布尔位运算表达 `flag.rmw(order).fetch_update(|old| old & mask)`，说明旧值、指定顺序和回调重试。若写为独立 Rust 示例，用 `Atomic::new(true)` 和 `false` 掩码断言旧值为 true、提交值为 false，纳入 doctest。
- [ ] 采纳 `DESIGN_API_DRIFT`。将双语 `doc/atomic_design.v2.0*.md` 显著标记为历史说明并指向当前指南，把 `src/atomic/mod.rs` 的静态构造说明统一为 `const_new`。对照 `src/atomic/atomic.rs` 和候选指南核对 CAS 与布尔便利方法仍公开、返回形状各异；已移除入口给出实际替代。关闭时逐个核对构造、计数结果、引用复制及旧入口的现行/历史措辞。
- [ ] 采纳 `REJECTION_AND_ZERO_DELTA_CONTRACT`。保留指南中已准确的拒绝和游标措辞，补足 `AtomicCount::new(6).try_add_up_to(0, 5) == Err(6)` 与 `try_add_up_to(0, 6) == Ok(6)` 的对照，后者仍是 RMW。拒绝只约束本次提交，分配上界排除编号但接受相等的候选游标。
- [ ] 采纳 `STANDARD_ATOMIC_SUPPORT_BOUNDARY`。保留两份指南已有的宽度及 `as_std_bits` 说明，在标量 Rustdoc 补齐 crate 所用 8、16、32、64 位及指针宽度标准原子的目标前提，区分浮点位访问和 portable-atomic 128 位回退。关闭时指南和 Rustdoc 一致，平台声明不超出验证证据。以上文档改动由 T8 检查差异、严格文档构建和 doctest。

### T6　收紧 Markdown 围栏结束判断

- [ ] 采纳 `MARKDOWN_FENCE_TRAILING_WHITESPACE`。在 `src/markdown_fences.rs` 增加一个真实结束围栏前含三个反引号和 U+00A0 的 Rust 多行原始字符串案例，直接断言整段提取源码保留该行。先确认旧判断会截断。
- [ ] 将尾部 `trim().is_empty()` 改成只允许 ASCII 空格和制表符的字节检查，例如 `tail.bytes().all(|byte| matches!(byte, b' ' | b'\t'))`。保留围栏符号、长度和缩进检查。以 `cargo +1.100.1 test --locked --lib markdown_fences` 退出 0、新反例及既有缩进用例通过关闭。由于这段代码参与构建和示例提取，T8 重跑 doctest。

### T7　补足函数覆盖率

- [ ] 采纳 `FUNCTION_COVERAGE_GATE_FAILURE`。合并前序产物后由 T8 收集覆盖率。若函数仍低于 95%，检查现有报告中的未覆盖函数，优先补充两个具有独立行为的公开路径，例如报告确认未覆盖时，在 `tests/atomic/atomic_ops_tests.rs` 验证有序弱 CAS 的确定性不匹配返回观察值且不写，在 `tests/atomic/atomic_ref_tests.rs` 验证 `SnapshotGuard` 的 Debug 读取其保留版本。按实际报告选择且不重复已有覆盖，回到 T8 复验。关闭要求既有入口退出 0，函数 ≥95%、行 >90%、区域 >85%，阈值、源码口径与覆盖排除保持原配置。

### T8　最终候选验收

- [ ] 记录候选提交和实际差异、锁摘要、工具版本、解析的依赖及 features。执行 `git diff --check 5c52d9125ee0a83958d05528b41a764a9202be74`，核对新增链接和工作树差异。由于本轮包含生产测试接缝、执行示例、构建提取和 Loom 测试名变更，执行下列必过入口。
  - `./.infra/bin/locked-feature-matrix.sh preflight` 后按预检 SHA 与锁摘要分别执行 `run default`、`run no-default-features`。两行的 check、workspace test（含 doctest）和严格 doc 均须退出 0。
  - `./.infra/bin/style-check.sh` 及 `cargo +nightly-2026-12-12 clippy --locked --workspace --all-targets --all-features -- -D warnings`。本地 coverage-cfg-clippy 按项目配置关闭。
  - `RUSTFLAGS='--cfg loom' ./.infra/bin/infra-tool.sh rs-infra-verify --project "$PWD" run --suite loom`，须发现并通过六个模型。Linux x86_64 运行现有 `QUBIT_ATOMIC_EXPECT_I128_LOCK_FREE=true cargo +1.100.1 test --locked -p qubit-atomic --test atomic_tests atomic::atomic_i128_tests`。
  - `./.infra/bin/infra-tool.sh rs-infra-verify --project "$PWD" run --suite readme`，核对既有双语安装差异；`./.infra/bin/coverage.sh` 验证 T7 的三个阈值。覆盖率子工具沿用指定目录，若报清理或收集错误则区分是否产出当前候选的有效报告，不手工清理指定目录。
- [ ] 分别记录每一项通过、失败或未执行、命令、实际工具和结果。适用 CI 为现有 .github/workflows/ci.yml 中的矩阵、verify、覆盖率及 Loom 检查。计划未触及 CI 对齐输入时无需 `align-ci`；若最终改动影响受管理的 CI/工具配置，再按仓库约定检查对齐。聚合 `ci-check.sh` 中断时可用上述等价门禁逐项补齐，仍记录原聚合结果。同一候选及配置的有效证据可复用；发生影响相关门禁的改动后补验。没有整体聚合命令成功的独立要求。保留已有远程证据及平台限制，i686 compile-only 不充当回退执行证据。
- [ ] 对照 T0–T7 的每个评审编号记录关闭或剩余待验证原因，确认强制门禁有结果且待验证问题已有证据处置。交付范围仅本仓。
