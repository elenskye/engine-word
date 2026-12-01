# ROADMAP

现在：**v0.4.0「排版与样式」已发**（tag `v0.4.0`，2026-12-01）。下一版 v0.5.0「批注、表格、图片、公式、页图」：开工前把大纲细化成 Phase 表，站主看过再做。

- **先做完引擎，再接 App**（站主 2026-11-30 定，`docs/decisions/0005`，总仓库 `0016`）：功能都在 v0.3–v0.5 做完，v0.6 接 Pith、v0.7 接 Pomelo；接入时引擎只补接口、修 Bug，不加新功能。
- **分工**：本机 Claude 直接写（不经 Codex），**每期做完就停**：检查通过、commit、写 `HANDOFF.md`，等站主说「进入下一期」（`docs/decisions/0006`）。
- 设计见 `docs/design.md`，范围见 `docs/decisions/0001`，每版接口的变化见 `CHANGELOG.md`。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 计划、设计稿、骨架 | engine-word | 完成（没打 tag） |
| v0.2.0 | **底子与读**：包和 XML 原字节保留；读段落、样式、表格、脚注、分节，按编号给模型；结构摘要；独立核对；`word_find`；.doc 等旧格式只读文字；工具包和命令行 | engine-word | 完成（tag `v0.2.0`） |
| v0.3.0 | **生成与润色**：中性文档 → .docx（Pith 报告、Pomelo 回复、见字如面三处合一）；Markdown → 中性文档；润色写回（只改不同的字，直接改、不写修订；正文、表格、脚注尾注、页眉页脚，引文外的字也能改）；读和找的每段带稳定编号 | engine-word | 完成（tag `v0.3.0`） |
| v0.4.0 | **排版与样式**：Pith 的排版原样搬来（逐字节一样），补目录、公式编号、四线表、表注、脚注分隔线；改样式和页面；只检查的项（全文字数和 Word 一样） | engine-word | 完成（tag `v0.4.0`） |
| v0.5.0 | **批注、表格、图片、公式、页图**（原 v0.6）：批注（读你写的、留新的）、表格增删行列、图片替换插入、公式读成 LaTeX、页图（借 Word 导出 PDF，再交 engine-pdf 画；没装 Office 退回第一页缩略图）。做完引擎的功能就齐了 | engine-word | 大纲 |
| v0.6.0 | **接 Pith**（原 v0.5）：docx-engine 的通用部分换成引擎，排出的文件逐字节对出不变；插件和引文改用引擎的 `package`、`xml`；Pith `CLAUDE.md` 规则 4 改成「润色直接改、不给前后对比」 | Pith 为主，引擎只补接口、修 Bug | 大纲 |
| v0.7.0 | **接 Pomelo**：`youzi/word.rs`、`modules/articles/docx.rs`、`youzi/office.rs` 读 .doc | Pomelo 为主，引擎只补接口、修 Bug | 大纲 |
| v1.0.0 | 完全体：接口和工具清单审一遍，Pith、Pomelo 都钉 `v1.0.0`，全量回归；之后转维护，不冻结（总仓库 `0017`） | 全部 | 大纲 |

- 每一版都是「新增功能」：分 Phase，只在最后一个 Phase 收尾时打 tag。
- **接入放在最后**（`decisions/0005`）：v0.5.0 做完，引擎的功能就齐了；v0.6、v0.7 接入时引擎只为接入补接口、修 Bug，不再加功能，免得 App 接了又要跟着改、改钉。
- App 那边每次接入是它自己的一个版本，程度到时问站主。同一个 App 一次只接一个引擎，撞上了就并进 App 的同一个版本。

## v0.4.0 排版与样式（完成）

范围站主 2026-12-01 定（`docs/decisions/0009`），三个工具 `0010`，新补五样 `0011`，收尾修的 `0012`。硬规矩：规范里没写新补的五样时，排出的文件和 Pith 逐字节一样。

| Phase | commit | 做了什么 |
| --- | --- | --- |
| 1 对照 | `7c678e3` | 用 Pith docx-engine 原样跑出排版的对照：样本 10 个用例（`tests/fixtures/baseline/v0.4/`）、真实副本 10 个（`local/baseline/v0.4/format/`） |
| 2 搬格式排版和检查 | `63af743` | `spec`、`format`、`checks`、`report`、`verify` 核对规范的一半；只有格式的规范和对照逐字节一样 |
| 3 搬结构类排版 | `93833e1` | `structure`、`verify_structure`；20 个用例全部逐字节一样，Word 打得开，Zotero「Refresh」后参考文献字体不变 |
| 4 三个工具 | `dc56b71` | `word_format`、`word_check`、`word_style`，规范和计划的 JSON Schema；参考文献条数修 Bug（表格的格子不算） |
| 5 目录、公式编号 | `6ade57a` | `toc.rs`、`equations.rs`、`verify_extras.rs`；12 份公开样本加入真实验收 |
| 6 四线表、表注、脚注分隔线 | `7852c86`、`add205d` | 合计行上面加线、表注样式、分隔线改成段落下边框；Word 里看过 |
| 7 收尾 | 发版那一笔 | engine-core `v0.5.1`（find 横线）并让所有引擎和 App 改钉；编号公式的另两种写法；全文字数和 Word 一字不差；润色时标题开头的换行、`word_style` 改方向转边距两个 Bug；真实副本全量核对（见 `HANDOFF.md`）；文档精简 |

这一版不做：挪段落（论文各部分的顺序）、算页码（交给 Word）；两个公式中间有字的、手打点线的编号公式；一份文档里第二个正文目录、简单域的目录。

## v0.3.0 生成与润色（完成）

范围站主 2026-11-30 定（`docs/decisions/0006`），润色写回的规矩见 `decisions/0008`，生成的写法见 `decisions/0007`。

| Phase | commit | 做了什么 |
| --- | --- | --- |
| 1 对照和稳定编号 | `bca475b` | 钉 engine-core `v0.5.0`；读和找的每段带 `key`；旧代码原样跑出的对照（12 份生成、25 个润色用例）存进 `tests/fixtures/baseline/v0.3/` |
| 2 中性文档和写出 | `bd9167a` | `neutral::Doc` 和 `create::docx`：素净、App 交的样子、模板三种；写出前读回核对；Word 打开、导出 PDF |
| 3 三处换过来和 `word_create` | `257bd08` | `neutral::from_markdown`；Pith 报告、见字如面的转换函数（`tests/convert/`）；和旧代码的差别 8 条（`DIFF.md`）；`word_create` |
| 4 润色写回：正文和表格 | `ebda32b` | `edit::apply`：Pomelo 改成的 16 个用例逐字节一样；几处不行时其余照改 |
| 5 引文、脚注、页眉页脚，`word_edit` | `113e7a7` | 段内的引文、域、内容控件只锁里面的字（`Para.locked`）；脚注尾注、页眉页脚能改；`word_edit` |
| 6 收尾 | 发版那一笔 | 真实副本全量核对（见 `HANDOFF.md`）：53 份读、32 份每段原样写回和随机改（每份都挑带引文的段、表格格子、页眉页脚），四份论文和规范读出的 Markdown 用 `word_create` 生成、Word 打得开；Zotero「Refresh」在 Word 里照常；有序列表每层都是「1.」；`CHANGELOG.md`、文档精简；打 tag |

这一版不做：写成 Word 修订、给前后对比（定了不做）；改样式、页面、按规范排版（v0.4）；批注、改表格结构、换图片（v0.5）；Seeker 的简历模板填空（接 Pomelo 时再定）。

## v0.2.0 底子与读（完成）

全部由本机 Claude 直接做（站主 2026-11-27、11-28 说）。

| Phase | 做了什么 |
| --- | --- |
| 1 骨架与样本 | 依赖（版本跟 Pith 锁一致，`decisions/0002`）；搬 docx-engine 的样本成 `samples` feature；搬之前存好 Pith 的对照（`tests/fixtures/baseline/`，真实副本的在 `local/baseline/`） |
| 2 包与 XML 底子 | `package`、`xml` 原字节写回；`Error`；31 份真实 .docx 每个部件逐字节一样 |
| 3 读和独立核对 | `outline`、`doc_text`、`verify`、`plan` 和 Pith 逐字段一样；按段落编号「读」（设计稿 §4） |
| 4 旧格式只读 | .doc、.rtf、.odt 借 textutil；Pages 借装着的 Pages 导出（`decisions/0003`） |
| 5 工具包和 find | `word_read`、`word_outline`、`word_find`（都收旧格式，`decisions/0004`）；命令行 `engine-word`（`9b69aaa`） |
| 6 收尾 | 53 份真实副本全过；tag `v0.2.0` |

## 之后的版本（大纲，开工前细化成 Phase 表、站主看过再做）

- **v0.5.0 批注、表格、图片、公式、页图**：`word_comment`、`word_table`、`word_image`、`word_math`、`word_pages`（Mac）。做完引擎的功能就齐了。
- **v0.6.0 接 Pith**（在 Pith 仓库，照 Pith 的规矩）：排版 Agent、报告导出、正文读取、知识库读 Word（用每段的 `key`）换成引擎；docx-engine 只留引文、宏、模板；改 Pith 规则 4；排版 Agent 的提炼和计划页学会 v0.4 新补的五样。引擎只补接入要的接口、修 Bug。
- **v0.7.0 接 Pomelo**（在 Pomelo 仓库）：柚子的 Word 工具、见字如面导出、知识库读 .doc 换成引擎；Seeker 的简历模板填空接入时定。引擎同上。
- **v1.0.0**：接口和工具清单审一遍；Pith、Pomelo 都钉 `v1.0.0`，全量回归；之后转维护，不冻结。

## 用户验收清单

要站主亲自看、亲自做的，不挡开发：

- [ ] v0.2.0：生成的样本（`cargo run --example make_samples --features samples`，在 `samples/out/`）在 Word 里打开，不弹「修复」；读一份真实论文副本（`cargo run --example read -- <文件.docx>`，或 `cargo run --bin engine-word -- call word_read '{"file":"<文件>"}'`），编号和格式标记读起来对，「不能改」标得合理（参考文献表、引文、目录）；`word_find` 找几句论文里的话，位置对。
- [ ] v0.3.0：在 Word 里看生成的样子：`local/word-check/` 里 Phase 2 的 5 份（素净、App 交的样子、模板），`local/runs/v0.3.0/word-check/` 里 Phase 3 换过来的 12 份、改过的 4 份（`edited-*.pdf`）和用真实论文读出的 Markdown 生成的 4 份（`created-from-*.pdf`）。~~带引文的段改完以后 Zotero「Refresh」照常~~（2026-12-01 本机 Claude 在 Word 里点过：照常，30 处「（改）」都在；之前卡住是 Zotero 9.0.3 自己的问题，见 `HANDOFF.md`）。
- [ ] v0.4.0：先排一遍（`ENGINE_WORD_REAL=local cargo test --release --features samples --test real real_extras -- --ignored`，写到 `local/runs/v0.4.0/extras/`；发版清理把上一次排的挪进了废纸篓），再在 Word 里打开（Word 问「更新域」点「是」）：`cqu-v04-draft.docx`、`cqu-v04-final.docx` 看页眉页码、三线表、标题、目录、表注、脚注分隔线；`public-jufe_master.docx` 看公式编号和四线表；`public-hust_master_thesis.docx`、`public-cqjtu_bachelor.docx` 看编号在下一段、表格排的公式。`word_check` 的全文字数和 Word「字数统计」对一份。
- [ ] v0.5.0：Word 里看得到新留的批注；页图和 Word 里看到的一样。
- [ ] v0.6.0：Pith 里排版 Agent 排同一份论文，结果和以前一样；Word 插件、引文照常。
- [ ] v0.7.0：柚子读、改、生成 Word 照常；见字如面导出的 Word 和以前一样。
