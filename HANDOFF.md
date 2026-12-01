# HANDOFF

更新：2026-12-01 · v0.4.0 Phase 1「对照」完成 · 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10）

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App；所有引用统一钉最新 tag；v1.0.0 只是完全体的标志，不冻结。

## 现在在哪

- v0.3.0 已发（tag `v0.3.0`，等推）。v0.4.0「排版与样式」在做，计划见 `ROADMAP.md`。站主说 Phase 1、2 一起做：这是 Phase 1 的交接，Phase 2 接着做。

## 这一轮（Phase 1 对照）

- 版本号改 0.4.0（`Cargo.toml`、`Cargo.lock`、`src/lib.rs` 的版本测试）。
- `tools/pith-baseline` 加 `format <cases.json> <输出目录>`：照 Pith 排版 Agent 的顺序（`apply.rs`）用 docx-engine 原样跑「格式和结构排版 → 写出 → 读回 → `verify_all` → 排好的文件上跑只检查的项 → 报告」，每个用例存 `<名字>.json`（输入和排出文件、各部件的 SHA-256，`Report`，保真问题，规范核对，检查项结果）、`.docx`（排出的文件）、`.md`（报告）。
- **样本**（进 Git）：`tests/fixtures/baseline/v0.4/`，`cases.json` 列 10 个用例：fixture 三种 × `samples/spec/thesis-sample.json`；real-like × Pith `tests/plan.rs` 的规范，带计划和不带；thesis-like、sample × `w5_layout.rs` 的规范；thesis-like × `structure.rs` 的规范，单面、双面、不给分区三种。规范和计划从 Pith 测试里抄成文件。
- **真实副本**（不进 Git）：从 Pith `local/agent-acceptance-w4/` 复制到 `local/real-thesis/w4/`：手写的 `cqu-w4.spec.json` 和两份计划；模型提炼的两份规范 `model-1`（只有页面）、`model-2`（带结构类）；`model-2` 在 W4 生成的四份计划（终稿、完整稿 × brief、full）照 Pith `Draft::to_plan` 转成计划 JSON（`w4/model-2/`）；`w4/checks.json` 是 model-2 要求清单里「只检查」的四项。`local/real-thesis/format-cases.json` 列 10 个用例，对照在 `local/baseline/v0.4/format/`。两份论文和 Pith 那边的是同一个文件（SHA-256 一样）。
- Pith 的 `tests/format.rs`、`plan.rs`、`structure.rs`、`w5_layout.rs` 原样复制到 `tests/pith/`（不编译，搬完一份删一份）。
- 改的文件：`Cargo.toml`、`Cargo.lock`、`src/lib.rs`、`tools/pith-baseline/`、`tests/fixtures/baseline/v0.4/`（新）、`tests/pith/`（新）、`ROADMAP.md`、`HANDOFF.md`。

## 测试

- 两套对照各重跑一遍，和第一遍逐字节一样（`diff -r`）。
- docx-engine 的结果：20 个用例全部交得出文件、保真没有问题；规范核对只有「不给分区」那个用例的「分区」一项不符（预期：没给正文起点，结构类按分区的几样不猜，报告里说明）。
- `./scripts/check.sh`：**通过**。

## 未完成与已知问题

- Phase 2 接着做（同一次会话）。
- 照旧：Zotero 9.0.3 首次同步卡几十秒（`user.js` 绕过）；Word 导出 PDF 偶尔弹「Can't export file」。

## 等你

- 没有。push 的命令见 Phase 2 的交接。

## 下一轮

Phase 2：搬 `spec`、`format`、`verify` 核对规范的一半、`checks`、`report`，只有格式的规范和对照逐字节一样，`tests/pith/` 的 format、plan 搬进 `tests/`。
