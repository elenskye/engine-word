# HANDOFF

更新：2026-12-01 · v0.4.0 Phase 1「对照」、Phase 2「搬格式排版和检查」完成 · 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10）

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App；所有引用统一钉最新 tag；v1.0.0 只是完全体的标志，不冻结。

## 现在在哪

- v0.3.0 已发（tag `v0.3.0`）。v0.4.0「排版与样式」在做（计划见 `ROADMAP.md`）：站主说 Phase 1、2 一起做，两期都做完了，**停在这里等站主说「进入下一期」开 Phase 3**。还没有 App 钉 engine-word，这一版中间不发 tag。

## 这一轮

### Phase 1 对照（`7c678e3`）

- 版本号改 0.4.0。`tools/pith-baseline` 加 `format <cases.json> <输出目录>`：照 Pith 排版 Agent（`src-tauri/src/agent/apply.rs`）的顺序用 docx-engine 原样跑「格式和结构排版 → 写出 → 读回 → `verify_all` → 排好的文件上跑只检查的项 → 报告」，每个用例存 `.json`（输入和排出文件、各部件的 SHA-256、`Report`、保真问题、规范核对、检查项结果）、`.docx`、`.md`。
- 样本（进 Git）：`tests/fixtures/baseline/v0.4/cases.json` 10 个用例（三种样本 × Pith 测试里的五种规范、带不带计划、单面双面）。
- 真实副本（不进 Git）：Pith `local/agent-acceptance-w4/` 的规范和计划复制到 `local/real-thesis/w4/`（手写的 `cqu-w4`；模型提炼的 `model-1` 只有页面、`model-2` 带结构类；`model-2` 在 W4 生成的四份计划照 Pith `Draft::to_plan` 转成计划 JSON；`checks.json` 是「只检查」的四项）。`local/real-thesis/format-cases.json` 10 个用例，对照在 `local/baseline/v0.4/format/`。
- 两套对照各重跑一遍，和第一遍逐字节一样。Pith 的四份排版测试原样复制到 `tests/pith/` 待搬。

### Phase 2 搬格式排版和检查（这一笔）

- 新模块（照 Pith 原样，名字、JSON 字段、报告写法不改，Pith 接入时只换路径）：`spec`、`format`（`apply`、`apply_with_plan`、`Report`）、`checks`（`run`、`word_count`、`Kind`、`Outcome`）、`report`（`markdown`）；`verify` 加上核对规范的一半（`check_spec`、`check_spec_with_plan`、`check_protected`、`check_own_indents`、`check_page_breaks`、`verify_all`、`Check`）。错误：解析错归 `Damaged`，规范、计划的错归 `BadSpec`；`BadSpec` 的说法改成「排版规范或计划有误：…」（以前只说「计划」）。
- `structure`、`verify_structure` 这一期只搬格式排版要用的：子元素顺序表和顺序核对、`StructReport` 类型。**规范里有结构类要求时 `format::apply_with_plan`、`verify_all` 报 `Unsupported`**，不排半成品；Phase 3 搬全。
- 测试：Pith 的 `format.rs`、`plan.rs`、`w5_layout.rs` 搬进 `tests/`（只换路径；`w5_layout` 只测格式排版，从 Phase 3 提前）；`tests/outline.rs` 补上 Pith 里靠排版器和 `checks` 的三个测试；新加 `tests/format_baseline.rs`（样本对照）、`tests/real.rs` 的 `real_format`（真实副本对照），共用 `tests/format_cases/mod.rs`。
- 改的文件：`src/{spec,format,checks,report,structure,verify_structure}.rs`（新）、`src/verify.rs`、`src/lib.rs`、`src/error.rs`；`tests/{format,plan,w5_layout,format_baseline}.rs`、`tests/format_cases/`（新）、`tests/outline.rs`、`tests/real.rs`、`tests/pith/`；`docs/design.md`（§2 的 v0.4 接口、§6）、`ROADMAP.md`、`HANDOFF.md`。

## 测试

- `./scripts/check.sh`：**通过**（fmt、两种配置的 test 和 clippy）。
- 样本对照（`cargo test --features samples --test format_baseline`）：只有格式的 7 个用例排出的文件、`Report`、保真问题、规范核对、只检查的项、报告 Markdown 都和 Pith 逐字节一样；带结构类的 3 个报 `Unsupported`。故意改坏一份对照，测试查得出。
- 真实副本对照（`ENGINE_WORD_REAL=local cargo test --test real real_format -- --ignored --nocapture`）：**通过**。只有格式的 4 个用例（Pith 手写的 `cqu-2023`、模型提炼的 `model-1`，各配终稿、完整稿）和 Pith 逐字节一样；带结构类的 6 个等 Phase 3。
- 真实副本全量（`ENGINE_WORD_REAL=local cargo test --test real real_files -- --ignored --nocapture`）：**通过**，64 份（.docx 32 份）不过 0 份（读、写回、工具照旧；新放进 `local/` 的规范和计划不影响）。
- Pith 原来 `#[ignore]` 的 `word_saved_document_keeps_content`（`RL_WORD_DOCX=<终稿> cargo test --features samples --test format -- --ignored`）：通过。
- 没在 Word 里打开排出的文件：只有格式的输出和 Pith 的逐字节一样，Word 打开、Zotero「Refresh」放到 Phase 3 照计划一起看。

## 未完成与已知问题

- 结构类（分区、页眉、页码、奇数页起、三线表、脚注编号、标题紧跟）和它的核对：Phase 3。
- 照旧：Zotero 9.0.3 首次同步卡几十秒（`user.js` 绕过）；Word 导出 PDF 偶尔弹「Can't export file」，点掉重跑。

## 等你

- **看一眼、说「进入下一期」**开 Phase 3（搬结构类排版；Phase 3 的验收要在 Word 里打开排好的终稿、点 Zotero「Refresh」，本机 Claude 自己点）。
- **push**（被用的先推；v0.3.0 那一轮还没推的话一起）：

  ```bash
  cd ~/Documents/GitHub/personal-engine-studio/engine-word && git push origin main --tags
  ```

## 下一轮

Phase 3「搬结构类排版」：`structure.rs`、`verify_structure.rs` 照 Pith 搬全（去掉这一期的 `Unsupported`），`tests/pith/structure.rs` 搬进 `tests/`；`format_baseline` 的期望改成 10 个都一样，`real_format` 的 10 个都一样；排好的两份论文在 Word 里打开、导出 PDF，终稿点 Zotero「Refresh」看参考文献表的字体。
