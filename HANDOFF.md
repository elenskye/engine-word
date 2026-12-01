# HANDOFF

更新：2026-12-01 · v0.4.0 Phase 3「搬结构类排版」完成 · 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10）

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App；所有引用统一钉最新 tag；v1.0.0 只是完全体的标志，不冻结。

## 现在在哪

- v0.4.0「排版与样式」在做（计划见 `ROADMAP.md`）：Phase 1–3 完成；站主说 Phase 3、4 一起做，这是 Phase 3 的交接，Phase 4（三个工具）接着做。还没有 App 钉 engine-word，这一版中间不发 tag。

## 这一轮（Phase 3）

- `structure`、`verify_structure` 照 Pith 搬全（分区、页眉、页码、奇数页起、三线表、脚注编号、标题紧跟，和它们的独立核对），去掉 Phase 2 的 `Unsupported`。错误照旧归 `Damaged`、`BadSpec`、`Missing`。
- 测试：Pith `tests/structure.rs` 搬进 `tests/`（`tests/pith/` 搬空、删掉）；`tests/format_cases/mod.rs` 不再特判结构类，加 `load`、`outputs`；`tests/format_baseline.rs` 要求 10 个都一样，`tests/real.rs` 的 `real_format` 也是；`tests/word_app.rs` 加 `word_opens_formatted_files`（排好的文件轮流放进授权过的五个路径给 Word 打开、导出 PDF）。
- 改的文件：`src/structure.rs`、`src/verify_structure.rs`、`tests/structure.rs`（新）、`tests/format_cases/mod.rs`、`tests/format_baseline.rs`、`tests/real.rs`、`tests/word_app.rs`、`tests/pith/`（删）、`docs/design.md`（§2 的 v0.4 接口）、`ROADMAP.md`、`HANDOFF.md`。

## 测试

- `./scripts/check.sh`：**通过**。
- 样本对照：10 个用例（含带结构类的 3 个）排出的文件、`Report`、保真、规范核对、只检查的项、报告 Markdown 都和 Pith 逐字节一样。Pith 的 structure 测试 10 个照样过。
- 真实副本对照（`ENGINE_WORD_REAL=local cargo test --test real real_format -- --ignored --nocapture`）：10 个用例（手写的 `cqu-2023`、`cqu-w4`，模型提炼的 `model-1`、`model-2` 配四份计划）都和 Pith 逐字节一样，保真全过、规范核对全符合。
- Word（`ENGINE_WORD_REAL=local cargo test --features samples --test word_app word_opens_formatted -- --ignored --nocapture`）：13 份（样本 3、真实 10）都打得开、导得出 PDF，在 `local/runs/v0.4.0/word-check/`。看了终稿的偶数页：页眉居中「重庆大学本科学生毕业论文（设计）」带横线，正文页码阿拉伯数字。
- Zotero「Refresh」：排好的终稿（`cqu-w4-final`）在 Word 里打开，借 Zotero 插件的宏 `ZoteroRefresh`（和点选项卡上的 Refresh 是同一个命令，Word 的窗口截不到所以没点按钮）重写引文和参考文献表、存盘、导出 PDF（`local/runs/v0.4.0/zotero/`）。参考文献那几页 Refresh 前后用到的字体一样（西文 Times New Roman，中文宋体），看得见的字没有一个是 Aptos；参考文献段都是 Bibliography 样式、没有直接字体。导出时 Word 弹过一次「Grant File Access」，站主点了 Grant Access。

## 未完成与已知问题

- Phase 4 接着做。
- 照旧：Zotero 9.0.3 首次同步卡几十秒（`user.js` 绕过）；Word 导出 PDF 偶尔弹「Can't export file」。

## 等你

- 没有（push 的命令见 Phase 4 的交接）。

## 下一轮

Phase 4：`word_format`、`word_check`、`word_style` 三个工具，规范、计划的 JSON Schema（`tools/schemas/format-spec.json`、`format-plan.json`，草稿已写），`Toolkit`、命令行、`docs/toolkit.md`。
