# HANDOFF

更新：2026-11-30 · v0.3.0 Phase 1 做完 · 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10；站主说 Phase 1、2 一起做）

> 2026-11-30：先做完引擎、再接 App（`decisions/0005`，总仓库 `0016`）。v0.3 的范围见 `decisions/0006`。

> 准则照旧：花钱的规矩（总仓库 `0011`）、清理（`./scripts/clean.sh`，`0013`）、大文件（`0012`）、改用到的引擎（`0009`）、不用云端（`0014`）。本引擎没有付费调用、没有大文件；`check.sh` 把 `ENGINE_LEDGER_DIR` 指到临时目录。

## 现在在哪

v0.2.0 已发（tag `v0.2.0`，已推）。**v0.3.0「生成与润色」**做到 Phase 1（Phase 表见 `ROADMAP.md`）。版本号已改成 0.3.0。

| Phase | commit | 一句话 |
| --- | --- | --- |
| 1 对照和稳定编号 | 这一轮的提交 | 钉 engine-core `v0.5.0`；读和找的每段带 `key`；旧代码的对照存进 `tests/fixtures/baseline/v0.3/`；润色样本 |

### Phase 1：对照和稳定编号

- **钉 engine-core `v0.5.0`**（已在 GitHub 上），没用 `[patch]`。
- **段落的稳定编号 `key`**（`read::Para.key`、`find::WordLoc.key`，设计稿 §4）：
  - `stable_id::assign` 按「读」出的纯文字算。正文（含表格、文本框）整份一起算，分页读的和整份读的一样；脚注、尾注、批注、每个页眉页脚部件各算各的；`read::from_text`（.doc 等）按行算。
  - 只在 `data` 里（`word_read` 的每段、`word_find` 每处的 `location`），不进给模型的文字。工具清单的 `result_schema`、`docs/toolkit.md` 写上了。
- **旧代码的对照**（`tools/old-baseline`，一次性工具，不进构建）：
  - 原样复制 Pith `research/docx.rs`（7405d78）、Pomelo `youzi/word.rs` 和 `modules/articles/docx.rs`（b35b3f6），三份逐字节没改；只加了 `Options`、`jpeg_of_image` 两个垫片。Pith 的报告还按路径引 docx-engine、research-engine（只读）。
  - 写出到 `tests/fixtures/baseline/v0.3/`（392 KB），重跑逐字节一样：
    - `gen/`：12 份生成。Pith 报告 3 份（测试里的 `sample()`、它的「概要」写法、一份各样东西都有的），Pomelo 回复 6 份（租房调研、简历、求职信、90 条的手册、计划表、写法多一点的周报），见字如面 3 份（柚儿园、印刷、印刷带目录页眉）。每份有输入（`.json`；Pith 的 `render::Doc` 照样写成 JSON）、旧代码生成的 `.docx`、`.out.json`（部件、`doc_text`、`outline`，用 Pith docx-engine 读）。
    - `edit/`：Pomelo 的润色写回 25 个用例（16 个改成、9 个照旧拒绝，和 Pomelo 测试说的一样）。输入有 Pomelo 测试拼的 3 份和上面生成的 6 份回复，各带 `.items.json`（Pomelo 的「项」，编号从 0 起）；改成的存 `<用例>.document.xml`。简历、计划表、长文的用例照 Pomelo `chat.rs` 里那几个场景写成固定的改动。
  - `tests/baseline_v03.rs`：旧代码生成的 12 份，引擎读出的部件、`doc_text`、`outline` 和 Pith 读的逐字段一样；用例存的 `document.xml` 就是改出的那一份。
- **润色样本** `samples::build_polish()`（`src/samples/polish.rs`，`make_samples` 写成 `samples/out/polish.docx`）：一章正文和参考文献。正文里有 Zotero 引文域（一个的域代码拆在两个 run 里）、Pith 引文控件、两种超链接、REF 交叉引用、SEQ 题注、脚注尾注、书签和批注、表格、编号列表、段内制表符和换行；参考文献表是 ZOTERO_BIBL 域、结果跨三段；脚注两段、第一段里也有引文；页眉三种（首页、奇数、偶数）、页脚两种。`tests/polish_sample.rs` 记下 v0.2 的读法（带引文的段整段不能改，Phase 5 放开）。
- 设计稿里说的「Pomelo 测试里拼的简历、计划表、长文」实际在 Pomelo `chat.rs`，是用 `markdown_to_docx` 生成的，所以放进了对照的 `gen/`、`edit/`，没进 `samples`。

## 测试

- `./scripts/check.sh`：**通过**。默认配置 34 个测试，`samples` 配置 67 个，真实副本那 1 个标了 ignore；clippy 跑默认、`samples`、Linux + `samples` 三种。
- 真实副本：**通过**，54 份里 0 份不过（32 份 .docx）。Phase 1 新加：分页读的 `key` 和整份读的一样、就是按纯文字算的那份、一份文件里不重。

  ```bash
  ENGINE_WORD_REAL=local cargo test --release --test real -- --ignored --nocapture
  ```

- 对照重跑（要 Pith、Pomelo 仓库在旁边）：

  ```bash
  cd tools/old-baseline && CARGO_TARGET_DIR=../../target/old-baseline cargo run --release -- ../../tests/fixtures/baseline/v0.3
  ```

## 未完成与已知问题

- 带引文的段现在还整段标「不能改」，Phase 5 放开引文外的字（`decisions/0006`）。
- `Document::view` 只给读用；Phase 4 写文件时按真实的部件名改。
- `outline` 的标题树只认正文里的标题，表格、文本框里的不算。
- Pages：导出时会短暂开一个 Pages 窗口；第一次控制要系统授权；Pages 弹的对话框没人关时之后每次导出都等到 120 秒超时（`decisions/0003`）。

## 等你

- **push**（在 `engine-word/` 里）：`main`。tag 等 v0.3.0 发版时再打。

  ```bash
  git push origin main
  ```

## 下一轮

Phase 2「中性文档和写出」（站主说 Phase 1、2 一起做，接着就做）。
