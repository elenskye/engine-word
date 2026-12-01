# HANDOFF

更新：2026-12-01 · **v0.4.0「排版与样式」发版**（tag `v0.4.0`，本机打的、等推）· 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10）

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App；所有引用统一钉最新 tag；v1.0.0 只是完全体的标志，不冻结。

## 现在在哪

- v0.4.0 发了：Phase 1–7 都完成（每期做了什么见 `ROADMAP.md`「v0.4.0」，接口变化见 `CHANGELOG.md`）。还没有 App 钉 engine-word（v0.6 接 Pith）。
- 下一版 **v0.5.0「批注、表格、图片、公式、页图」**：开工前把 `ROADMAP.md` 的大纲细化成 Phase 表，站主看过再做。

## Phase 7 做了什么

站主在提问里定的：find 横线的 Bug 当轮在 engine-core 修、所有引擎和 App 改钉；做编号公式的另两种写法；全文字数和 Word 一字不差；三家 App 的正式版站主在别的会话里和小改动一起装。取舍见 `docs/decisions/0010`–`0012`。

- **find 的两处老问题**（`decisions/0012`）：中国科学院大学模板是测试拿文本框的兼容副本截句（引擎对，测试改了）；南开模板「-MM—YYYY-MM」是 engine-core 归一化的 Bug，engine-core 出 `v0.5.1` 修了，本引擎钉它。
- **编号公式的另两种写法**（`src/equations.rs`、`verify_extras.rs`，`decisions/0011`「Phase 7」）：编号在下一段（段落标记隐藏；Word 里这一行的制表位带 `specVanish` 时看公式段、只有 `vanish` 时看编号段，在 Word 里试过，两段都写）、表格排的（公式那格居中、编号那格靠右）。编号里的不间断连字符也认了。
- **全文字数和 Word 一字不差**（新模块 `src/wordcount.rs`，`checks::run_in`，`decisions/0010`）：借本机 Word 一格格试出规矩（东亚提示、破折号当空白、`--`、Times New Roman 东亚字体、自动编号、公式、MACROBUTTON、只有分页符的编号段……），摘要字数照旧用 Pith 的算法。
- **两个 Bug**：润色时标题段以分页符开头会被拒绝（`edit.rs` 认标题标记时连换行一起去掉）；`word_style` 改方向时页边距跟着纸转（照 Word）。
- **文档精简**：`docs/design.md` 去掉各版的过程（270 → 约 150 行），`ROADMAP.md` v0.4 收成表，README 重写，`CHANGELOG.md` v0.4.0，`docs/toolkit.md`、工具说明（`word_check`、`word_format`、`word_style`）。
- 改的文件：`src/{wordcount,samples/wordcount}.rs`（新）、`src/{equations,verify_extras,structure,report,checks,tools,style,edit,lib,samples}.rs`、`src/samples/extras.rs`、`tests/{wordcount}.rs`（新）、`tests/{extras,real,style}.rs`、`tools/{word_check,word_format,word_style}.json`、`Cargo.toml`、`Cargo.lock`、`docs/decisions/{0010,0011}`、`docs/decisions/0012`（新）、`docs/{design,toolkit}.md`、README、CHANGELOG、ROADMAP、HANDOFF。

## 测试

- `./scripts/check.sh`：**通过**（fmt、两种配置的 test 和 clippy）。
- 真实副本全量核对（`ENGINE_WORD_REAL=local`，命令见 README）：
  - `real_files`：87 份（.docx 44 份，含 12 份公开样本）全过：认得出、原样写回、读、分页读、稳定编号、find 在原处找到。
  - `real_format`：10 个用例和 Pith 逐字节一样；`real_tools` 三个工具照过；`real_extras` 14 个用例保真全过、规范核对全符合（编号公式：重庆交通 4 处（下一段 1、表格 2）、华中科大硕士 5 处（下一段 4）、北科大 1 处（下一段））。
  - 润色写回（`--test edit`）：44 份，原样写回 21676 段、随机改 1342 段（带引文的 166、表格格子 690、脚注尾注 12、页眉页脚 93），不过 0 处。
  - `real_word_count`：41 份（两份论文原稿、Pith 排过的 26 份、Pages 导出的 1 份、12 份公开样本）和 Word 自己数的一字不差（Word 的数在 `local/checks/word-counts.json`，`local/checks/word_counts.py` 借 Word 数）。合成样本：规矩样本 23 段逐段、6 份合成样本整份都和 Word 一样（`tests/wordcount.rs`，进 Git）。
- Word（`--test word_app`，经已授权的五个路径，不弹授权）：七组全过：样本 5、v0.3 换过来的 12、改过的 3、用论文读出的 Markdown 生成的 4、排过的 13、改样式的 9、新补几样（更新目录、导出 PDF）17。第一次整组跑时 Word 在一份 715 段的大文件上卡了 300 秒，之后几份连着报「没有活动文档」；Word 空闲后逐组重跑全过，是 Word 自己卡住，不是文件的问题。
- 在 PDF 里看了编号公式：重庆交通（编号在下一段 1 处、表格排的 2 处）、华中科大硕士、北科大都是公式居中、编号靠右（PDF 在 `local/runs/v0.4.0/word-check/extras/`，发版清理后在废纸篓；要再看就重跑 `real_extras` 和 `word_app word_updates_tocs`）。北科大那一处第一版还靠左（只有 `vanish`，Word 用编号段的排法），改成两段都写以后对了（`decisions/0011`）。

## 未完成与已知问题

- 编号公式不认：两个公式中间有字的、手打点线的（南开）。原样不动，报告里说找到了几段。
- 目录：一份文档里有几个正文目录只更新第一个；简单域的目录、中间夹表格或分节符的目录不更新（报告里说）。带自动编号的标题，目录里的编号要 Word 更新域后才有。
- 四线表的合计线 0.75 磅，规范里不能改；脚注的接续分隔线不动。
- 摘要字数照旧是 Pith 的算法，和 Word 可能差几个（带东亚提示的标点、破折号）；v0.6 接 Pith 时可以一起换成 `wordcount`。
- 排好的文件开着「打开时更新域」，Word 打开时先更新目录、填页码，那时的字数比文件里多（目录的页码），`real_word_count` 不拿它们比。
- JUFE 模板页眉的「Error! Use the Home tab…」是它自己的页眉域（中文样式名），和排版无关。

## 等你

- **push**（先推被用的）：engine-core `v0.5.1` 已推。现在推这几个（顺序不要紧，都只依赖 engine-core）：

  ```bash
  cd ~/Documents/GitHub/personal-engine-studio/engine-word && git push origin main && git push origin v0.4.0
  ```

  engine-pdf、engine-web、engine-txt、engine-excel 的 push 写在各自的 `HANDOFF.md`；推了以后三家 App 换回钉 tag（见各 App 的 `HANDOFF.md`）。
- **可选**：用户验收清单（`ROADMAP.md`）里 v0.4.0 那一条：重排一遍，在 Word 里看排好的论文和公开样本。

## 下一轮

v0.5.0：把「批注、表格、图片、公式、页图」细化成 Phase 表（工具清单草案在 `docs/design.md` §1），站主看过再做。页图要不要直接依赖 engine-pdf 在那一版定（`design.md` §11）。
