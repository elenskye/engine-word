# ROADMAP

现在：**v0.2.0 底子与读**已发（tag `v0.2.0`，2026-11-28）。**v0.3.0「生成与润色」在做**：Phase 1–5 完成（2026-11-30；1、2 一起做，3、4、5 一起做），等站主说「进入下一期」开 Phase 6 收尾（真实副本全量核对、文档、打 tag）。

- **先做完引擎，再接 App**（站主 2026-11-30 定，`docs/decisions/0005`，总仓库 `0016`）：功能都在 v0.3–v0.5 做完，v0.6 接 Pith、v0.7 接 Pomelo；接入时引擎只补接口、修 Bug，不加新功能。
- **分工**：v0.3.0 由本机 Claude 直接写（和 v0.2.0 一样，不经 Codex），**每期做完就停**：检查通过、commit、写 `HANDOFF.md`，等站主说「进入下一期」（`docs/decisions/0006`）。`CLAUDE.md`「二」的 Codex 分工以后要用时再说。
- 设计见 `docs/design.md`，范围见 `docs/decisions/0001`、`0006`。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 计划、设计稿、骨架 | engine-word | 完成（没打 tag） |
| v0.2.0 | **底子与读**：包和 XML 原字节保留；读段落、样式、表格、脚注、分节，按编号给模型；结构摘要；独立核对；`word_find`；.doc 等旧格式只读文字；工具包和命令行 | engine-word | 完成（tag `v0.2.0`） |
| v0.3.0 | **生成与润色**：中性文档 → .docx（Pith 报告、Pomelo 回复、见字如面三处合一）；Markdown → 中性文档；润色写回（只改不同的字，直接改、不写修订；正文、表格、脚注尾注、页眉页脚，引文外的字也能改）；读和找的每段带稳定编号 | engine-word | **Phase 1–5 完成，等 Phase 6** |
| v0.4.0 | **排版与样式**：改样式和页面；按规范排版和结构类排版；结构核对；只检查的项（从 Pith 搬，好让 Pith 接入时一次换掉 docx-engine 的通用部分） | engine-word | 大纲 |
| v0.5.0 | **批注、表格、图片、公式、页图**（原 v0.6）：批注（读你写的、留新的）、表格增删行列、图片替换插入、公式读成 LaTeX、页图（借 Word 导出 PDF，再交 engine-pdf 画；没装 Office 退回第一页缩略图）。做完引擎的功能就齐了 | engine-word | 大纲 |
| v0.6.0 | **接 Pith**（原 v0.5）：docx-engine 的通用部分换成引擎，排出的文件逐字节对出不变；插件和引文改用引擎的 `package`、`xml`；Pith `CLAUDE.md` 规则 4 改成「润色直接改、不给前后对比」 | Pith 为主，引擎只补接口、修 Bug | 大纲 |
| v0.7.0 | **接 Pomelo**：`youzi/word.rs`、`modules/articles/docx.rs`、`youzi/office.rs` 读 .doc | Pomelo 为主，引擎只补接口、修 Bug | 大纲 |
| v1.0.0 | 完成体：接口和工具清单审一遍，Pith、Pomelo 一起改钉 `v1.0.0`，全量回归 | 全部 | 大纲 |

- 每一版都是「新增功能」：分 Phase，只在最后一个 Phase 收尾时打 tag。
- **接入放在最后**（`decisions/0005`）：v0.5.0 做完，引擎的功能就齐了；v0.6、v0.7 接入时引擎只为接入补接口、修 Bug，不再加功能，免得 App 接了又要跟着改、改钉。
- App 那边每次接入是它自己的一个版本，程度到时问站主。同一个 App 一次只接一个引擎，撞上了就并进 App 的同一个版本。

## v0.3.0 生成与润色（计划，等站主看）

范围是站主 2026-11-30 定的（`docs/decisions/0006`）：润色能改正文、表格格子、脚注尾注、页眉页脚，带引文的段里引文以外的字也能改；生成时引擎自带一种「素净」，别的样子由 App 交（颜色字体或模板 .docx）；读和找的每段带稳定编号。**每期做完就停**：`./scripts/check.sh` 过 → commit → 写 `HANDOFF.md` → 等站主说「进入下一期」。

| Phase | 做什么 | 做完的样子 |
| --- | --- | --- |
| 1 对照和稳定编号（完成） | 改钉 engine-core `v0.5.0`。`word_read`、`word_find` 的每段带稳定编号 `key`（`stable_id::assign`，按「读」出的纯文字算；正文和表格里的段在一份文件里不重复，脚注、尾注、页眉页脚、批注各算各的），只放在 `data` 里，不进给模型的文字（和 engine-txt 一样）。**搬代码之前**把旧代码原样复制进 `tools/` 下的对照程序（和 v0.2 的 `tools/pith-baseline` 一样），只补最少的垫片：Pith 的 `research/docx.rs`（连同它用的 `render::Doc`），Pomelo 的 `markdown_to_docx`、`articles/docx.rs`、`edit_docx` 和 `check`。在样本上跑一遍，把生成的 .docx 字节、`doc_text`、`outline` 和 Pomelo 改写用例的输出字节存成对照，放在 `tests/fixtures/baseline/`。样本补上几种：Pomelo 测试里拼的（简历、计划表、长文），带脚注、尾注、页眉的润色样本，带 Zotero 引文域和 Pith 引文控件的段 | 对照存好，能重跑；`key` 在样本和全部真实副本里一份文件之内不重复；改一段、插一段、删一段之后，其余段的 `key` 不变；`check.sh` 过。**完成**：真实副本 54 份全过；对照 12 份生成、25 个润色用例，重跑逐字节一样；简历、计划表、长文在 Pomelo `chat.rs` 里是用 `markdown_to_docx` 生成的，放进了对照，没进 `samples` |
| 2 中性文档和写出（完成） | `neutral::Doc`：设计稿 §3 的块、行内、`Look`，能存成 JSON，带 JSON Schema。`create::docx` 写出：<br>· 真样式（标题 1–6 带大纲级别）、真编号的列表（多层、有序无序、任务框）、目录域；<br>· 脚注、超链接、书签和文档内跳转、图片（PNG、JPEG、GIF，字节由 App 交）、表格（表头行、细线）、代码、引用（带色块）、小字注、分隔线、分页；<br>· 页面（纸张、方向、页边距）、页眉文字、页码。<br>样子有三种来源：引擎自带的「素净」（正文宋体 / Times New Roman，标题黑体 / Arial，就是 Pith 报告现在的样子）；App 交的字体、颜色、纸色、标题对齐（Pomelo 的「柚儿园」「印刷」这样交）；App 交的模板 .docx，用它的样式、编号、主题、页面和页眉页脚，按 Word 内置的样式名（标题 1、正文、列表、引用、题注、目录）对上，模板里没有的用素净补。写出前用 `verify` 和 roxmltree 把每个部件解析一遍，读回来的结构对得上才交出文件 | 一份各种块都有的中性文档写出来，用引擎自己的 `read`、`outline` 读回：标题树、列表的层级和编号、表格、脚注、链接、书签、图片个数都对。素净、App 交的样子、模板三种都写得出。借本机的 Word 打开每一份、导出成 PDF（`#[ignore]`，只在 Mac 上跑；Word 弹「修复」就导不出来，算不过）。**完成**：一份各种块都有的样本用素净、App 交的样子、两种模板（Pith 的合成论文、润色样本）写出，引擎读回全对；Word 打开、导出 PDF 5 份全过（连同润色样本），PDF 看过样子；写法的取舍见 `decisions/0007` |
| 3 三处换过来和 `word_create`（完成） | `neutral::from_markdown`：用 pulldown-cmark（和 engine-txt 同一个），认标题、列表、表格、引用、代码、行内的粗斜删除线和代码、链接、脚注、任务框；文末加「出处」一节。Pith 的 `render::Doc` 和见字如面的块怎么换成中性文档，写进设计稿 §3，并写成测试里的转换函数，接入时 App 照抄。工具 `tools/word_create.json`：参数 `markdown` 或 `doc`、`look`、页面设置；交回新文件的字节，加上段数和页面设置；配例子。`Toolkit` 和命令行接上，命令行用 `--out` 写出字节 | 同样的内容分别走旧代码和引擎：`doc_text` 一样，标题、列表、表格、链接、图片的结构一样。不一样的地方（比如列表改成了真编号）逐条写进 `DIFF.md`，说明为什么更好。全部生成的文件 Word 都能打开。**完成**：12 份旧生成的输入（Pith 报告 3、Pomelo 回复 6、见字如面 3）走引擎，纯文字抹掉 `DIFF.md` 前三条后逐字一样，标题、表格、图、跳转逐个一样；差别 8 条在 `tests/fixtures/baseline/v0.3/DIFF.md`；转换函数在 `tests/convert/`；12 份 Word 都打得开、导得出 PDF（轮流放进授权过的五个路径，不用站主再点） |
| 4 润色写回：正文和表格（完成） | 把 Pomelo `edit_docx` 的字差映射搬到 `xml::XmlDoc` 上（`edit::apply`，设计稿 §5）：<br>· 没改的字留在原来的 run 里；插入的字和旁边的字用同一个格式；粗、斜、下划线变了的地方才拆 run；<br>· `# `、`- `、`1. ` 改标题级别和列表，样式和编号从文档自己的取；<br>· 空行在这段后面加段（抄这段的段落属性，不带分节符）；空文字删段（有书签、批注、图片、分节符的段不删）；<br>· 段内的制表符、换行变了就拒绝；表格只改格子里的字。<br>每处改动带「段落编号 + 开头几个字」，对不上报 `para_mismatch`。写回时用真实的部件名（`Document::view` 只管读）。写出前用 `verify` 核对，不过就不交文件 | Pomelo 的改写用例逐字节和对照一样（段落编号按设计稿 §4 换算）。样本里每一段「原样写回」得到逐字节一样的文件。随机改几处字以后，只有点名的段变了，别的部件逐字节不变。**完成**：`edit::apply`（roxmltree 定位、按字节替换，取舍见 `decisions/0008`）；Pomelo 25 个用例里改成的 16 个逐字节一样，拒绝的 5 个照旧拒绝，4 个按「项」才有的写不出来；站主定了「其余照改、列出没改的」和「格子、脚注、页眉只改字」；样本和真实副本 32 份每段原样写回逐字节一样、随机改 703 段全过 |
| 5 润色写回：引文、脚注、页眉页脚，`word_edit`（完成） | **带引文的段放开**：Zotero 引文域（域代码和显示的结果）、Pith 的引文内容控件按原字节不动；改动碰到引文里面的那一处就拒绝，说明「改到了引文」，其余照改。参考文献表、目录、页码这些整段由 Word 或 Zotero 刷新的，照旧不能改。**脚注、尾注、页眉页脚也能改**：改动写明在哪（`in`：`footnote`、`endnote`、`header`、`footer`，和 `WordLoc` 一样），段落编号在各自里面从 1 起。`word_read` 的「不能改」跟着改：带引文的段不再整段不能改，改标「引文不能改」。工具 `tools/word_edit.json`：参数 `file`、`edits`；交回新文件的字节，加上改了哪几段、拒绝了哪几处和原因、核对结果；配例子。错误种类 `para_mismatch`、`not_editable`、`verify_failed` | 带引文的段改了引文前后的字，Zotero 的域代码逐字节不变（后面的段也对得上）；改到引文里面的被拒，原因说得清。脚注、页眉里的字改了，别的部件逐字节不变。工具清单过 engine-core 的自检，例子全部跑过。**完成**：「读」只把目录、参考文献表、页码和跨段的域整段标不能改，段内的引文、交叉引用这类和段里的内容控件列成「引文不能改：……」（站主定，说明里列）；`edit` 锁住这几处、前后的字能改；脚注尾注（`note` 或 `id`）、页眉页脚（`section` + `kind`）只改字；`word_edit` 工具和 6 个例子；润色样本里 Zotero 域、Pith 引文控件逐字节不变；真实副本 32 份正文、脚注、页眉页脚原样写回 15,609 段、随机改 738 段全过；改过的润色样本和两份真实论文 Word 都打得开 |
| 6 收尾 | 真实副本全量核对：<br>· 每份文件每一段「原样写回」，逐字节一样；<br>· 每份随机挑几段改几个字（包括带引文的段、表格格子、脚注、页眉），核对只变了这几段，读回来是新的字；<br>· 拿几份真实论文的正文（`read` 读出的 Markdown）生成新的 .docx，Word 打得开。<br>更新 README、`CHANGELOG.md`（接口、工具清单、App 升级要改什么）、`docs/toolkit.md`、设计稿、`HANDOFF.md` | `./scripts/check.sh` 过，真实副本全部通过；打 tag `v0.3.0`，跑 `clean.sh --release` |

这一版不做：写成 Word 修订、给前后对比（定了不做）；改样式、页面、按规范排版（v0.4）；批注、改表格结构、换图片（v0.5）；Seeker 的简历模板填空（接 Pomelo 时再定）。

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

- **v0.4.0 排版与样式**：搬 `format`、`structure`、`verify_structure`、`plan`、`spec`、`checks`、`report` 和它们的测试；`word_style`、`word_format`、`word_check`。核对：docx-engine 的测试照样过；真实论文副本排出的文件和 docx-engine 逐字节一样。
- **v0.5.0 批注、表格、图片、公式、页图**：`word_comment`、`word_table`、`word_image`、`word_math`、`word_pages`（Mac）。做完引擎的功能就齐了。
- **v0.6.0 接 Pith**（在 Pith 仓库，照 Pith 的规矩）：排版 Agent、报告导出、正文读取、知识库读 Word（用每段的 `key`）换成引擎；docx-engine 只留引文、宏、模板；改 Pith 规则 4。引擎只补接入要的接口、修 Bug。
- **v0.7.0 接 Pomelo**（在 Pomelo 仓库）：柚子的 Word 工具、见字如面导出、知识库读 .doc 换成引擎；Seeker 的简历模板填空接入时定。引擎同上。
- **v1.0.0**：接口和工具清单审一遍；Pith、Pomelo 一起改钉 `v1.0.0`，全量回归。

## 用户验收清单

要站主亲自看、亲自做的，不挡开发：

- [ ] v0.2.0：生成的样本（`cargo run --example make_samples --features samples`，在 `samples/out/`）在 Word 里打开，不弹「修复」；读一份真实论文副本（`cargo run --example read -- <文件.docx>`，或 `cargo run --bin engine-word -- call word_read '{"file":"<文件>"}'`），编号和格式标记读起来对，「不能改」标得合理（参考文献表、引文、目录）；`word_find` 找几句论文里的话，位置对。
- [ ] v0.3.0：在 Word 里看生成的报告、回复、文章的样子（素净、App 交的样子、模板各一份；`local/word-check/` 里有 Word 导出的 PDF，Phase 2 时本机 Claude 看过；Phase 3 换过来的 12 份在 `local/runs/v0.3.0/word-check/`）；润色过的一份论文副本在 Word 里只变了要改的字，带引文的段改完以后 Zotero「Refresh」照常、引文不变，脚注和页眉里改的字对（Phase 5 改过的润色样本和两份论文副本的 PDF 也在 `local/runs/v0.3.0/word-check/edited-*.pdf`；要在 Word 里点 Zotero「Refresh」，得用一份真有 Zotero 引文的副本，命令见 `HANDOFF.md`）。
- [ ] v0.4.0：一份真实论文副本按规范排完，在 Word 里看页眉页码、三线表、标题。
- [ ] v0.5.0：Word 里看得到新留的批注；页图和 Word 里看到的一样。
- [ ] v0.6.0：Pith 里排版 Agent 排同一份论文，结果和以前一样；Word 插件、引文照常。
- [ ] v0.7.0：柚子读、改、生成 Word 照常；见字如面导出的 Word 和以前一样。
