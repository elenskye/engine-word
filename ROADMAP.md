# ROADMAP

现在：**v0.2.0 底子与读**已发（tag `v0.2.0`，2026-11-28；Phase 1–6 都是本机 Claude 直接做的，站主 2026-11-27、11-28 说）。下一版 v0.3.0「生成与润色」，开工前细化 Phase 表、站主看过再做。

分工见 `CLAUDE.md`「二」：Codex 在本机实施，本机 Claude 审核、commit、打 tag；云端 Claude 不做本引擎。设计见 `docs/design.md`，范围见 `docs/decisions/0001`。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 计划、设计稿、骨架 | engine-word | 完成（没打 tag） |
| v0.2.0 | **底子与读**：包和 XML 原字节保留；读段落、样式、表格、脚注、分节，按编号给模型；结构摘要；独立核对；`word_find`；.doc 等旧格式只读文字；工具包和命令行 | engine-word | 完成（tag `v0.2.0`） |
| v0.3.0 | **生成与润色**：中性文档 → .docx（Pith 报告、Pomelo 回复、见字如面三处合一）；Markdown → 中性文档；润色写回（只改不同的字，直接改、不写修订） | engine-word | 大纲 |
| v0.4.0 | **排版与样式**：改样式和页面；按规范排版和结构类排版；结构核对；只检查的项（从 Pith 搬，放在接 Pith 之前，好让 Pith 一次换掉 docx-engine 的通用部分） | engine-word | 大纲 |
| v0.5.0 | **接 Pith**：docx-engine 的通用部分换成引擎，排出的文件逐字节对出不变；插件和引文改用引擎的 `package`、`xml`；Pith `CLAUDE.md` 规则 4 改成「润色直接改、不给前后对比」 | Pith 为主，引擎补接口 | 大纲 |
| v0.6.0 | 批注（读你写的、留新的）、表格增删行列、图片替换插入、公式读成 LaTeX、页图（借 Word 导出 PDF，再交 engine-pdf 画；没装 Office 退回第一页缩略图） | engine-word | 大纲 |
| v0.7.0 | **接 Pomelo**：`youzi/word.rs`、`modules/articles/docx.rs`、`youzi/office.rs` 读 .doc | Pomelo 为主，引擎补接口 | 大纲 |
| v1.0.0 | 完成体：冻结接口和工具清单，Pith、Pomelo 钉 v1.0.0，全量回归 | 全部 | 大纲 |

每一版都是「新增功能」：分 Phase，只在最后一个 Phase 收尾时打 tag。App 那边每次接入是它自己的一个版本，程度到时问站主。同一个 App 一次只接一个引擎（engine-pdf、engine-web 也在接 Pith、Pomelo），撞上了就并进 App 的同一个版本。

## v0.2.0 底子与读（完成）

原计划 Codex 一个 Phase 一个 Phase 做、本机 Claude 审；实际全部由本机 Claude 直接做（站主 2026-11-27、11-28 说）。

| Phase | 做什么 | 做完的样子 | 状态 |
| --- | --- | --- | --- |
| 1 骨架与样本 | 依赖（`zip`、`quick-xml`、`roxmltree`、`regex`、`serde`、`serde_json`、`sha2`，登记 `THIRD_PARTY.md`）；搬 docx-engine 的 `fixture`（`build`、`build_real_like`、`build_thesis_like`、`png`）成 `samples` feature，连同合成规范 `spec/thesis-sample.json`；`examples/make_samples` 写出到 `samples/out/`；真实文件批量核对的骨架（`#[ignore]`，`ENGINE_WORD_REAL` 指向 `local/`）。**搬之前**先用 Pith 的 docx-engine 对样本和真实副本跑一遍，把读进来直接写回的字节、`outline` 的 JSON、`doc_text`、`verify` 的结果存成对照（`tests/fixtures/baseline/`，真实副本的只放 `local/`） | 样本能生成；对照存好；`check.sh` 两种配置都过 | 完成（`d3de6eb`）：依赖只引了用到的，版本跟 Pith 锁一致（`decisions/0002`）；真实副本的对照在 `local/baseline/` |
| 2 包与 XML 底子 | 搬 `package`（没改的部件按原压缩字节复制）、`xml`（没改的标签和文字按原字节写回）；`Error` 枚举（中文 `Display`）；打开时分开报不是 docx、损坏、加了密码 | 样本和真实副本读进来不改直接写回，每个部件逐字节一样，和对照一致 | 完成：31 份真实 .docx、3 份样本都过；Word 存的文件压缩包外壳不同、每个部件的原压缩字节一样 |
| 3 读和独立核对 | 搬 `outline`（含 `doc_text`、`preview`）、`verify`（`snapshot`、`compare`、`may_change`）；按设计稿 §4 的编号出「读」：段落带格式标记（照 Pomelo `read_docx` 的写法），表格整块列出、每格带编号，脚注、页眉页脚、批注分开列；不能改的段标原因（照 Pomelo 的规则） | `outline` 的 JSON、`doc_text` 和对照逐字段一样；Pomelo `read_docx` 在它的测试样本上读出的文字，引擎读出来内容一样（编号按新规矩） || 完成（`a73adc9`）：`outline`、`doc_text`、`snapshot`、计划预览在 3 份样本、32 份真实 .docx 上和 Pith 逐字段一样；Pomelo 的 3 个测试样本读出来内容一样；读的写法见设计稿 §4（`plan` 跟着 `preview` 先搬了） |
| 4 旧格式只读 | macOS 用 `textutil` 读 .doc（.rtf、.odt 顺带）；定下 Pages 怎么读（写成决定）；非 Mac 交 `Unsupported` | .doc 样本读出字；`cargo check --target aarch64-unknown-linux-gnu` 过 || 完成：Pages 借装着的 Pages 导出（`decisions/0003`）；3 份真实 .doc 读出来和以前 textutil 转的逐字一样；Linux 的 clippy 进了 `check.sh` |
| 5 工具包和 find | 钉 engine-core 的 tag；`tools/word_read.json`、`word_outline.json`、`word_find.json`（说明、参数、出错、例子）；`Toolkit` 实现；`src/bin/engine-word.rs` 命令行；`word_find`（设计稿 §4 的位置，域代码和删除文字不算）；`docs/toolkit.md` 定稿 | 清单过 engine-core 的自检；命令行 `tools`、`describe`、`call` 跑通；find 在样本上整句、按词、简繁、全角、表格格子里、脚注里都命中，位置对 | 完成（`9b69aaa`）：钉 engine-core `v0.4.1`；三个工具都收 .doc、.rtf、.odt、Pages（站主定，`decisions/0004`）；分页加了 `max_chars`，脚注、批注跟着正文走；不能改的原因写出是哪种域、跨段的域也算；顺手修了 HANDOFF 留的三件（正文部件不叫 document.xml、坏 .doc 认不出、加密 .docx 只拿拼的测过） |
| 6 收尾 | README、`CHANGELOG.md`、`HANDOFF.md`；真实副本批量核对一遍（读、写回、核对） | `./scripts/check.sh` 过；打 tag `v0.2.0` | 完成：53 份真实副本全过（含工具包：一页页读完、随机截句去找、结构摘要）；打了 tag `v0.2.0` |

## 之后的版本（大纲，开工前细化成 Phase 表、站主看过再做）

- **v0.3.0 生成与润色**：中性文档模型和 `word_create`（三处合一，自带几种样子 + App 给模板）→ `neutral::from_markdown` → 润色写回 `word_edit`（Pomelo 的字差映射搬到 `XmlDoc` 上，写出前核对）。核对：Pomelo 的改写用例逐字节一样；三处生成用 `doc_text` 读回内容一样，样子在 Word 里看。
- **v0.4.0 排版与样式**：搬 `format`、`structure`、`verify_structure`、`plan`、`spec`、`checks`、`report` 和它们的测试；`word_style`、`word_format`、`word_check`。核对：docx-engine 的测试照样过；真实论文副本排出的文件和 docx-engine 逐字节一样。
- **v0.5.0 接 Pith**（在 Pith 仓库，照 Pith 的规矩）：排版 Agent、报告导出、正文读取换成引擎；docx-engine 只留引文、宏、模板；改 Pith 规则 4。
- **v0.6.0**：`word_comment`、`word_table`、`word_image`、`word_math`、`word_pages`（Mac）。
- **v0.7.0 接 Pomelo**（在 Pomelo 仓库）：柚子的 Word 工具、见字如面导出、知识库读 .doc 换成引擎；Seeker 的简历模板填空接入时定。
- **v1.0.0**：接口和工具清单审一遍、冻结；Pith、Pomelo 钉 `v1.0.0` 回归。

## 用户验收清单

要站主亲自看、亲自做的，不挡开发：

- [ ] v0.2.0：生成的样本（`cargo run --example make_samples --features samples`，在 `samples/out/`）在 Word 里打开，不弹「修复」；读一份真实论文副本（`cargo run --example read -- <文件.docx>`，或 `cargo run --bin engine-word -- call word_read '{"file":"<文件>"}'`），编号和格式标记读起来对，「不能改」标得合理（参考文献表、引文、目录）；`word_find` 找几句论文里的话，位置对。
- [ ] v0.3.0：生成的报告、回复、文章在 Word 里看样子；润色过的文件在 Word 里只变了要改的字。
- [ ] v0.4.0：一份真实论文副本按规范排完，在 Word 里看页眉页码、三线表、标题。
- [ ] v0.5.0：Pith 里排版 Agent 排同一份论文，结果和以前一样；Word 插件、引文照常。
- [ ] v0.6.0：Word 里看得到新留的批注；页图和 Word 里看到的一样。
- [ ] v0.7.0：柚子读、改、生成 Word 照常；见字如面导出的 Word 和以前一样。
