# HANDOFF

更新：2026-11-30 · v0.3.0 Phase 4 做完（3、4、5 一起做，这一份在 Phase 5 收尾时重写） · 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10；站主说 Phase 1、2 一起做）

> 2026-11-30：先做完引擎、再接 App（`decisions/0005`，总仓库 `0016`）。v0.3 的范围见 `decisions/0006`。

> 准则照旧：花钱的规矩（总仓库 `0011`）、清理（`./scripts/clean.sh`，`0013`）、大文件（`0012`）、改用到的引擎（`0009`）、不用云端（`0014`）。本引擎没有付费调用、没有大文件；`check.sh` 把 `ENGINE_LEDGER_DIR` 指到临时目录。

## 现在在哪

v0.2.0 已发（tag `v0.2.0`，已推）。**v0.3.0「生成与润色」**做到 Phase 2（Phase 表见 `ROADMAP.md`），等站主说「进入下一期」开 Phase 3。版本号已改成 0.3.0。

| Phase | commit | 一句话 |
| --- | --- | --- |
| 1 对照和稳定编号 | `bca475b` | 钉 engine-core `v0.5.0`；读和找的每段带 `key`；旧代码的对照存进 `tests/fixtures/baseline/v0.3/`；润色样本 |
| 2 中性文档和写出 | `bd9167a` | `neutral`、`create`：中性文档写成 .docx（素净、App 交的样子、模板），写出前读回核对；JSON Schema；借 Word 核对 |
| 3 三处换过来和 `word_create` | `257bd08` | `neutral::from_markdown`（pulldown-cmark）；Pith 报告、见字如面的转换函数（`tests/convert/`）；和旧代码比纯文字、结构，差别写进 `tests/fixtures/baseline/v0.3/DIFF.md`；`word_create` 工具和命令行 `--out`；12 份借 Word 核对全过 |
| 4 润色写回：正文和表格 | 见 `git log` | `edit::apply`：字差映射到 run，只改不同的字；Pomelo 的 16 个用例逐字节一样；不行的那几处不改、别的照改；样本、真实副本每段原样写回、随机改全过；`decisions/0008` |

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

### Phase 2：中性文档和写出

- **`neutral`**（`src/neutral.rs`）：`Doc`（标题、`Meta`、块、`Look`），块 11 种、行内 6 种，都能存成 JSON（带 `type` 的对象，不认识的字段报错）；完整写法 `tools/schemas/neutral-doc.json`，测试核对它和代码对得上。`Look` 默认是素净（`decisions/0006`）。
- **`create::docx(&Doc, &Options { media, template })`**（`src/create.rs`）→ `Created { bytes, 段数、标题数、列表数、表格数、图数、脚注数、页面 }`：
  - 真样式（标题 1–6 带大纲级别）、每个列表从头编的真编号（多层，有序 1. a. i.、项目符号 • ◦ ▪，可从几开始）、任务项 ☑ / ☐、先写好标题的目录域、脚注（里面能有链接）、外部链接和文档内跳转、书签、图片（PNG、JPEG、GIF，太宽缩到版心宽）、细线表格（表头加粗、跨页重复）、代码、引用（小标题、底色）、小字注、分隔线、分页；纸张、横向、页边距、纸色、页眉（默认首页不放）、页码。
  - App 交的样子：字体、颜色、字号、行距、标题对齐。模板：样式按 Word 内置名对上、没有的用素净补，编号接在模板后面，主题、字体表、最后一节的页面、页眉页脚（连同图）、settings 的几样带过来。
  - 写出前：每个 XML 部件解析一遍，再用「读」读回来，每段的字、标题级别、列表种类，脚注，表格个数都对上才交文件，不然 `verify_failed`。
  - 写错的中性文档报 `bad_doc`（`Error::BadDoc`，新加的种类，还有 `VerifyFailed`）：图没交、不是图、标题级别、列表层数、跳转找不到书签、书签重名、脚注套脚注、链接不是 http/https/mailto、`#` 开头的颜色写错。认不出的高亮、底色名字不算错。
  - 写法的取舍（自己拼 XML、样式名、编号、目录、书签名、宽松的颜色名、`doNotExpandShiftReturn`……）记在 `decisions/0007`。
- **样本**：`samples::neutral_doc()`（每种块、每种行内都有）、`neutral_look()`（像柚儿园：纸色、居中标题、手写体标题、横向 Letter、页眉页码）、`neutral_media()`（PNG，和 `samples/media/` 下用 sips 转的 JPEG、GIF）。`make_samples` 多写 4 份：`created-plain`、`created-look`、`created-template`（Pith 的合成论文当模板）、`created-template-polish`（润色样本当模板）。
- **借 Word 核对**（`tests/word_app.rs`，`#[ignore]`）：5 份（上面 4 份加润色样本）在 `local/word-check/` 里让 Word 打开、导出 PDF、关掉，全过；PDF 转成图看过样子。看出来的一处毛病修了：模板的正文两端对齐，用段内换行断开的行被拉满一行，加了 `doNotExpandShiftReturn`。Word 的沙盒每个新路径要站主点一次授权（这 5 个路径点过了，同一路径以后不用再点）。
- `tests/real.rs` 跳过 `local/` 下引擎自己生成的文件夹（`word-check`、`runs`、`tmp`），真实副本照旧 53 份。

## 测试

- `./scripts/check.sh`：**通过**。默认配置 38 个测试，`samples` 配置 75 个；标了 ignore 的是真实副本和借 Word 的两个；clippy 跑默认、`samples`、Linux + `samples` 三种。
- 真实副本：**通过**，53 份里 0 份不过（32 份 .docx）。Phase 1 新加：分页读的 `key` 和整份读的一样、就是按纯文字算的那份、一份文件里不重。
- 借 Word：**通过**，5 份都打得开、导得出 PDF。

  ```bash
  cargo test --features samples --test word_app -- --ignored --nocapture
  ```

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
- Word 核对加新文件时，Word 会再弹「Grant File Access」：我用提问功能找你点（你说过只能一份一份授权）。

  ```bash
  git push origin main
  ```

## 下一轮

站主说「进入下一期」后开 Phase 3「三处换过来和 `word_create`」：

- `neutral::from_markdown`（pulldown-cmark），Pith `render::Doc`、见字如面的块换成中性文档的转换函数（测试里，照 `tests/fixtures/baseline/v0.3/gen/` 的输入）；
- 和旧代码比：`doc_text` 一样、结构一样，差别写进 `DIFF.md`；
- `tools/word_create.json`（`doc` 参数指向 `tools/schemas/neutral-doc.json`）、`Toolkit`、命令行 `--out`；
- 新生成的核对文件放进 `local/word-check/` 前，先问站主授权。
