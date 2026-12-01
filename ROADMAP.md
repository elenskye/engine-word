# ROADMAP

现在：**v0.4.0「排版与样式」在做**：Phase 1–6 完成（2026-12-01），等站主说「进入下一期」开 Phase 7（收尾、打 tag）。v0.3.0「生成与润色」已发（tag `v0.3.0`）。

- **先做完引擎，再接 App**（站主 2026-11-30 定，`docs/decisions/0005`，总仓库 `0016`）：功能都在 v0.3–v0.5 做完，v0.6 接 Pith、v0.7 接 Pomelo；接入时引擎只补接口、修 Bug，不加新功能。
- **分工**：本机 Claude 直接写（不经 Codex），**每期做完就停**：检查通过、commit、写 `HANDOFF.md`，等站主说「进入下一期」（`docs/decisions/0006`）。
- 设计见 `docs/design.md`，范围见 `docs/decisions/0001`、`0006`，每版接口的变化见 `CHANGELOG.md`。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 计划、设计稿、骨架 | engine-word | 完成（没打 tag） |
| v0.2.0 | **底子与读**：包和 XML 原字节保留；读段落、样式、表格、脚注、分节，按编号给模型；结构摘要；独立核对；`word_find`；.doc 等旧格式只读文字；工具包和命令行 | engine-word | 完成（tag `v0.2.0`） |
| v0.3.0 | **生成与润色**：中性文档 → .docx（Pith 报告、Pomelo 回复、见字如面三处合一）；Markdown → 中性文档；润色写回（只改不同的字，直接改、不写修订；正文、表格、脚注尾注、页眉页脚，引文外的字也能改）；读和找的每段带稳定编号 | engine-word | 完成（tag `v0.3.0`） |
| v0.4.0 | **排版与样式**：按规范排版和结构类排版、结构核对、只检查的项（从 Pith 搬，好让 Pith 接入时一次换掉 docx-engine 的通用部分），再补 Pith 做不了的目录、公式编号、四线表、表注、脚注分隔线；改样式和页面 | engine-word | **在做**：Phase 1–6 完成 |
| v0.5.0 | **批注、表格、图片、公式、页图**（原 v0.6）：批注（读你写的、留新的）、表格增删行列、图片替换插入、公式读成 LaTeX、页图（借 Word 导出 PDF，再交 engine-pdf 画；没装 Office 退回第一页缩略图）。做完引擎的功能就齐了 | engine-word | 大纲 |
| v0.6.0 | **接 Pith**（原 v0.5）：docx-engine 的通用部分换成引擎，排出的文件逐字节对出不变；插件和引文改用引擎的 `package`、`xml`；Pith `CLAUDE.md` 规则 4 改成「润色直接改、不给前后对比」 | Pith 为主，引擎只补接口、修 Bug | 大纲 |
| v0.7.0 | **接 Pomelo**：`youzi/word.rs`、`modules/articles/docx.rs`、`youzi/office.rs` 读 .doc | Pomelo 为主，引擎只补接口、修 Bug | 大纲 |
| v1.0.0 | 完全体：接口和工具清单审一遍，Pith、Pomelo 都钉 `v1.0.0`，全量回归；之后转维护，不冻结（总仓库 `0017`） | 全部 | 大纲 |

- 每一版都是「新增功能」：分 Phase，只在最后一个 Phase 收尾时打 tag。
- **接入放在最后**（`decisions/0005`）：v0.5.0 做完，引擎的功能就齐了；v0.6、v0.7 接入时引擎只为接入补接口、修 Bug，不再加功能，免得 App 接了又要跟着改、改钉。
- App 那边每次接入是它自己的一个版本，程度到时问站主。同一个 App 一次只接一个引擎，撞上了就并进 App 的同一个版本。

## v0.4.0 排版与样式（在做）

范围站主 2026-12-01 定（`docs/decisions/0009`）：Pith docx-engine 的排版原样搬进引擎，再补 Pith 报告里「这一版没有做」的五样；`word_style` 只改样式和页面。**硬规矩：规范里没写新补的五样时，排出的文件和 Pith 逐字节一样**（v0.6 接 Pith 靠这条）；docx-engine 那边这一版不再改排版的代码（`0005`）。真实验收用 Pith 现成的规范和计划，不调模型，不花钱。**每期做完就停**：`./scripts/check.sh` 过 → commit → 写 `HANDOFF.md` → 等站主说「进入下一期」。

| Phase | 做什么 | 做完的样子 |
| --- | --- | --- |
| 1 对照 | 版本号改 0.4.0。**搬代码之前**存对照：`tools/pith-baseline` 加 `format` 子命令，用 Pith docx-engine 原样跑一遍「格式排版 → 结构类排版 → 保真和规范核对 → 只检查的项 → 报告」。输入：样本（fixture 三种，配 Pith 测试里的规范、计划和 `spec/thesis-sample.json`）；真实副本（重庆大学的手写规范 `cqu-2023.spec.json` 配终稿、完整稿的计划；W4 验收的手写结构类规范 `cqu-w4.spec.json` 和两份模型提炼的规范，配各自的计划，从 Pith `local/agent-acceptance-w4/` 复制进本仓库 `local/`）。存排出的文件和每个部件的 SHA-256、格式和结构的报告、保真问题、规范核对、检查项结果、报告的 Markdown。Pith 的 `tests/format.rs`、`plan.rs`、`structure.rs`、`w5_layout.rs` 原样复制进来待搬 | 对照存好，重跑两次一样；`check.sh` 过 |
| 2 搬格式排版和检查 | `spec`（JSON 字段不改，Pith 存下的规范照样能读）、`format`（样式按内置名找、页面、清冲突的直接格式、计划的样式映射、按文字认题注、受保护的分节）、`verify` 里核对规范生效的那一半、`checks`、`report`。错误归进 `Error`（`bad_spec` 这类） | 只有格式的规范：样本和真实副本排出的文件、报告、核对结果和对照逐字节一样；Pith 的 format、plan 测试照样过 |
| 3 搬结构类排版 | `structure`（分区、页眉、页码、正文从奇数页起、三线表、脚注编号、标题紧跟时段前不空）、`verify_structure`（保真只放行该有的改动、逐项核对生效） | 带结构类的三份规范在两份真实论文上排出的文件和对照逐字节一样，保真全过、规范核对全符合；structure、w5_layout 测试照样过；Word 打得开、导得出 PDF；排好的终稿在 Word 里点 Zotero「Refresh」，参考文献表还是规范的字体（不变 Aptos） |
| 4 三个工具 | `word_format`：`file`、`spec`、`plan` → 新文件和中文报告（改了什么、没做什么、核对结果）；保真不过不交文件；规范、计划的 JSON Schema 放 `tools/schemas/`。`word_check`：只检查不改，Pith 的四项（中文摘要字数、关键词个数、参考文献条数和外文占比、图表按章编号）加全文字数（Word 的算法），找不到要统计的地方说「没找到」。`word_style`：改样式和页面（样式按内置名或显示名找：字体、字号、粗斜、行距、段前段后、缩进、对齐；页边距、纸张、方向），冲突的直接格式照 `format` 的规矩清；写出前核对只有样式和页面变了、文字一字不差。`Toolkit`、命令行、`docs/toolkit.md` | 清单过 engine-core 的自检，例子全跑过；三个工具在真实副本上各跑几次，读回来对，Word 打得开 |
| 5 补：目录、公式编号 | **目录**：没有目录的在计划指定的位置生成目录域（标题按大纲级别，带跳到标题的链接），有目录的按现在的标题更新条目；各级的字体字号行距照规范（`toc` 能分级写，旧的单一写法照收）；页码交给 Word 更新域时填，引擎不猜。**公式编号**：单独一行的公式后面带「（3.5）」这类编号的段，加居中、靠右两个制表位，公式居中、编号靠到行最右（加的只是制表符，字一个不改，公式本身不动）；计划能排除个别段。规范、计划只加可选的新字段；`verify_structure` 只放行这两样该有的改动，逐项核对生效 | 规范没写这两项时和对照逐字节一样；完整稿（没有目录）生成、终稿（有目录）更新，Word 里更新域后目录的字、级别、页码和标题对得上；合成样本的公式编号在 Word 导出的 PDF 里靠右；把排好的文件逐项改坏，核对查得出 |
| 6 补：四线表、表注、脚注分隔线 | **四线表**：三线表里最后的合计行（第一格是「合计」「总计」这类，计划能改）上面加一条线。**表注**：紧跟表格、以「注：」「注:」「Note:」开头的段照规范的表注样子（字体字号、对齐、缩进），不挪位置，不紧跟的列进报告。**脚注分隔线**：照规范改分隔线的长短粗细（只改脚注部件里的分隔符）。同样只加可选字段、各有独立核对 | 同 Phase 5 的硬规矩；两份真实论文的表注、脚注分隔线排好；合成样本的四线表在 Word 里看得出四条线；逐项改坏查得出 |
| 7 收尾 | 真实副本全量核对：读、写回、润色照旧；所有规范和计划在真实论文上排一遍（带新补五样的规范另写一份），保真全过、规范核对全符合，Word 打得开。README、`CHANGELOG.md`（接口、工具清单、规范和计划新加的字段、App 升级要改什么）、`docs/toolkit.md`、设计稿、`HANDOFF.md` | `./scripts/check.sh` 过；真实副本全部通过；打 tag `v0.4.0`，跑 `clean.sh --release` |

- Phase 2、3 是原样搬，可以一起做；5、6 也可以一起做（站主说了算）。站主 2026-12-01 说 1、2 一起做，5、6 一起做（各自 commit）。
- 进度：Phase 1 完成：样本的对照 `tests/fixtures/baseline/v0.4/`（10 个用例，`cases.json`），真实副本的 `local/baseline/v0.4/format/`（10 个用例，`local/real-thesis/format-cases.json`）；Pith 的四份测试在 `tests/pith/` 待搬。Phase 2 完成：`spec`、`format`、`checks`、`report`、`verify` 核对规范的一半搬进来；只有格式的规范在样本（7 个用例，`tests/format_baseline.rs`）和真实副本（4 个用例，`tests/real.rs` 的 `real_format`）上排出的文件、报告、核对结果和对照逐字节一样；带结构类要求的 9 个用例报 `Unsupported`，Phase 3 再比。Pith 的 format、plan、w5_layout 测试（`w5_layout` 只测格式排版，提前到这一期）和 outline 里靠排版器的三个测试照样过。Phase 3 完成：`structure`、`verify_structure` 搬全，样本 10 个、真实副本 10 个用例（含带结构类的三份规范）排出的文件、报告、核对结果都和对照逐字节一样，保真全过、规范核对全符合；Pith 的 structure 测试照样过；13 份排好的文件 Word 都打得开、导得出 PDF；排好的终稿借 Zotero 插件的 Refresh 重写引文和参考文献表后，参考文献还是 Times New Roman / 宋体（不变 Aptos）。Phase 4 完成：`word_format`、`word_check`、`word_style` 三个工具（`decisions/0010`），规范、计划的 JSON Schema（`tools/schemas/`，`tests/schemas.rs` 核对和代码一一对应）；清单过 engine-core 的自检、例子全跑过；真实副本上 `word_format` 排十次都和 Pith 逐字节一样，`word_check` 五项都数得出（全文字数和 Word 差 5、4 个），`word_style` 每份论文三组读回来文字一字不差、Word 打得开；站主定参考文献条数修 Bug（表格里的格子不算）。Phase 5 完成：目录（`src/toc.rs`：有的按现在的标题更新、没有的在 `layout.toc_at` 生成，标题「目  录」、另起一页；认 `\o`、`\t`、`\u` 和「域从目录标题段末尾开始」的写法；打开时更新域）、编号公式（`src/equations.rs`：空白换成两个制表符，居中、靠右两个制表位）、独立核对（`src/verify_extras.rs`），取舍见 `decisions/0011`（站主定：加标题另起一页、空白换制表符、自动打开更新域）；规范没写时样本 10 个、真实副本 10 个用例和 Pith 逐字节一样；合成样本 9 个测试（含逐项改坏查得出）；两份论文和 12 份公开样本（各校模板、两份公开学位论文，`local/public/SOURCES.md`）排完保真全过、规范核对全符合，Word 更新目录后的页码核对见 `HANDOFF.md`。Phase 6 完成：四线表（`structure::three_line` 合计行上面加 0.75 磅线，`layout.total_labels` 能换认合计行的字）、表注（`src/table_notes.rs`，新建样式 RL Table Note；站主定只隔着空段也算紧跟）、脚注分隔线（去掉 Word 的线、改成段落下边框，`length_cm` / `length_ratio`、`width_pt`），各有独立核对（`decisions/0011`）；合成样本 5 个测试（含逐项改坏查得出）；两份论文的 2 个表注都排上（终稿隔着空段的也算）、3 份公开样本的「合计」表排成四线表、13 份有脚注的改了分隔线，保真全过、规范核对全符合，Word 都打得开、导得出 PDF。
- Phase 7 的真实副本全量核对把 `local/public/` 的 12 份公开样本也算上：`real_files` 在两份上有 `word_find` 找不回原处（文本框里的段落 `word_read` 和 `word_find` 编号差一段；查询从半个词开头、带破折号时找不到），是 v0.2 读和找的老问题，收尾时先修。
- 这一版不做：挪段落（论文各部分的顺序、表注挪到表格后面）；算页码（交给 Word）；批注、表格增删行列、图片、公式读成 LaTeX、页图（v0.5）。
- `outline` 的标题树照旧只认正文里的标题（和 docx-engine 一样，排版的计划、预览靠它的编号）。
- v0.6 接 Pith 时 Pith 那边要跟着改：要求清单的提炼学会新补的五样设置，计划页加目录位置、不排编号的公式、合计行（App 的活，引擎不加功能）。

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

- **v0.4.0 排版与样式**：Phase 表见上。
- **v0.5.0 批注、表格、图片、公式、页图**：`word_comment`、`word_table`、`word_image`、`word_math`、`word_pages`（Mac）。做完引擎的功能就齐了。
- **v0.6.0 接 Pith**（在 Pith 仓库，照 Pith 的规矩）：排版 Agent、报告导出、正文读取、知识库读 Word（用每段的 `key`）换成引擎；docx-engine 只留引文、宏、模板；改 Pith 规则 4；排版 Agent 的提炼和计划页学会 v0.4 新补的五样。引擎只补接入要的接口、修 Bug。
- **v0.7.0 接 Pomelo**（在 Pomelo 仓库）：柚子的 Word 工具、见字如面导出、知识库读 .doc 换成引擎；Seeker 的简历模板填空接入时定。引擎同上。
- **v1.0.0**：接口和工具清单审一遍；Pith、Pomelo 都钉 `v1.0.0`，全量回归；之后转维护，不冻结。

## 用户验收清单

要站主亲自看、亲自做的，不挡开发：

- [ ] v0.2.0：生成的样本（`cargo run --example make_samples --features samples`，在 `samples/out/`）在 Word 里打开，不弹「修复」；读一份真实论文副本（`cargo run --example read -- <文件.docx>`，或 `cargo run --bin engine-word -- call word_read '{"file":"<文件>"}'`），编号和格式标记读起来对，「不能改」标得合理（参考文献表、引文、目录）；`word_find` 找几句论文里的话，位置对。
- [ ] v0.3.0：在 Word 里看生成的样子：`local/word-check/` 里 Phase 2 的 5 份（素净、App 交的样子、模板），`local/runs/v0.3.0/word-check/` 里 Phase 3 换过来的 12 份、改过的 4 份（`edited-*.pdf`）和用真实论文读出的 Markdown 生成的 4 份（`created-from-*.pdf`）。~~带引文的段改完以后 Zotero「Refresh」照常~~（2026-12-01 本机 Claude 在 Word 里点过：照常，30 处「（改）」都在；之前卡住是 Zotero 9.0.3 自己的问题，见 `HANDOFF.md`）。
- [ ] v0.4.0：一份真实论文副本按规范排完，在 Word 里看页眉页码、三线表、标题、目录（更新域以后）、表注、脚注分隔线；合成样本里看公式编号、四线表。
- [ ] v0.5.0：Word 里看得到新留的批注；页图和 Word 里看到的一样。
- [ ] v0.6.0：Pith 里排版 Agent 排同一份论文，结果和以前一样；Word 插件、引文照常。
- [ ] v0.7.0：柚子读、改、生成 Word 照常；见字如面导出的 Word 和以前一样。
