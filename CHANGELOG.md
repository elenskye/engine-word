# CHANGELOG

每个发出去的版本（tag `v<版本>`）：公共接口和工具清单的变化、App 升级要改什么。

## v0.4.0（2026-12-01）「排版与样式」

Pith docx-engine 的排版原样搬进来（排出的文件和 docx-engine 逐字节一样），再补目录、公式编号、四线表、表注、脚注分隔线；改样式和页面；全文字数和 Word 一字不差。引用 `tag = "v0.4.0"`；engine-core 改钉 `v0.5.1`（find 查询那头带横线时找不到的 Bug）。取舍见 `docs/decisions/0009`–`0012`。

**Rust 接口（新加）**

- 从 Pith 搬来、名字和 JSON 字段不改（Pith 接入时只换路径）：`spec::Spec`（`Spec::from_json`）、`format::{apply, apply_with_plan, run, Report, Formatted}`、`structure::{apply, StructReport, Zone}`、`verify::{check_spec, check_spec_with_plan, check_protected, check_own_indents, check_page_breaks, verify_all, Check}`、`verify_structure::{compare, check}`、`checks::{run, word_count, Kind, Outcome}`、`report::markdown`。`format::run(&Document, &Spec, &Plan) -> Formatted { bytes, report, problems, checks, markdown }`：排、写出、读回、核对、出报告一步做完，保真不过 `bytes` 是 `None`。
- 新补五样（规范、计划只加可选字段，不写时和 Pith 逐字节一样）：`toc`（目录生成和更新）、`equations`（编号公式：同一段的、编号在下一段的、表格排的，`Kind`、`Target`、`targets`）、`table_notes`（表注）、`verify_extras`（这几样的独立核对）；四线表、脚注分隔线在 `structure`。
- `style::{apply, StyleSet, PageSet, Styled, StyleDone, PAPERS}`：改样式和页面，写出前核对；换方向时没写的页边距跟着纸转（和 Word 一样）。
- `wordcount::{document, paragraphs, ParaCount, count, east_asian}`：Word「字数统计」的算法（`docs/decisions/0010`）；`checks::run_in(&Package, &Outline, …)` 的全文字数用它，`checks::Kind::WordCount`。
- `Error::BadSpec` 的说法改成「排版设置有误：…」（规范、计划、样式都用它）。
- feature `samples` 加 `build_extras()`（新补几样）、`build_wordcount()` / `wordcount_cases()`（字数规矩样本，带 Word 数的值）。

**规范和计划新加的字段**（Schema 在 `tools/schemas/format-spec.json`、`format-plan.json`）

- 规范：`toc` 能写成数组分级（旧的一个对象照收）；`structure.toc`（`depth`、`title`）、`structure.equation_numbers`、`structure.four_line_tables`、`structure.footnote_separator`（`length_cm` / `length_ratio`、`width_pt`）；`table_note`；段落样子加 `italic`。
- 计划：`layout.toc_at`、`layout.skip_equations`、`layout.total_labels`。
- `StructReport` 加：`toc`、`equations`、`equations_hidden`、`equations_table`、`equations_skipped`、`styles_created`、`four_line`、`table_notes`、`table_notes_loose`、`table_notes_by_plan`、`footnote_separator`（都是空的时候不出现在 JSON 里）。

**工具清单**（本机、不花钱、不问；改文件的只交回新文件的字节）

- 新 `word_format`：`file`、`spec`、`plan`、`name`；交回排好的文件和中文报告。保真不过报 `verify_failed`，规范、计划不对报 `bad_spec`。
- 新 `word_check`：`file`、`items`（`abstract_zh_chars`、`keywords_count`、`references_count`、`caption_by_chapter`、`word_count`，可加 `min`、`max`）；只读。全文字数和 Word 一字不差；参考文献条数里表格的格子不算（修了 Pith 的 Bug）。
- 新 `word_style`：`file`、`styles`、`page`、`name`。
- `word_find`：查询那头带横线也找得到（engine-core v0.5.1）。

**修的**

- 润色：标题段以分页符开头时，改标题里的字被拒绝（认标题标记时把换行也去掉了）。

**App 升级要改什么**

- 还没有 App 接 engine-word（v0.6 接 Pith、v0.7 接 Pomelo），这一版没有要跟着改的。
- Pith 接入时：排版 Agent 换成 `format::run`（或 `apply_with_plan` + `verify_all` + `report::markdown`），只检查的项用 `checks::run_in`（参考文献条数会变对、全文字数和 Word 一样）；要求清单的提炼、计划页学会新补的五样（App 的活）。

## v0.3.0（2026-12-01）「生成与润色」

能生成 .docx、能润色写回。引用 `tag = "v0.3.0"`；engine-core 改钉 `v0.5.0`，新依赖 pulldown-cmark（`THIRD_PARTY.md`）。

**Rust 接口（新加）**

- `neutral`：中性文档 `Doc { meta, look, blocks }`：块 `Block`（标题、段、列表、表格、引用、代码、图、分隔线、分页、目录、小字注）、行内 `Inline`（字带粗斜下划线删除线、代码、上下标、高亮、颜色；链接、文档内跳转、书签、脚注、行内图）、样子 `Look`（字体、颜色、纸色、页面、页眉文字、页码）。能存成 JSON，Schema 在 `tools/schemas/neutral-doc.json`。`neutral::from_markdown(md, &sources)`：标题 1–6、多层列表、任务框、表格、引用、代码、脚注、http/https/mailto 链接；`sources` 不空时文末加「出处」。
- `create::docx(&Doc, &Options { media, template }) -> Created`：真样式（标题带大纲级别）、真编号（有序的每层都是「1.」）、目录域、脚注、超链接、书签、图片（PNG、JPEG、GIF）、表格、页面。样子三种来源：引擎的「素净」、`Look`、模板 .docx。写出前读回核对，不过不交文件。
- `edit::apply(&Document, &[Edit]) -> Edited { bytes, changed, rejected, parts }`：只改不同的字，没改的字节原样（设计稿 §5，`decisions/0008`）。`Edit::body(para, starts_with, text)`、`Edit::for_para(&Para, text)`；`In`：正文、脚注、尾注、页眉、页脚（`note` / `id`、`section` + `kind`）。一批里有几处不行时其余照改，没改的列在 `rejected`（带原因）。写出前读回逐段核对，不过报 `VerifyFailed`。
- `read::Para` 加 `key`（稳定编号：改一段、加一段、删一段，别的段不变）和 `locked`（段内不能动的几处：引文、交叉引用、题注编号、超链接、内容控件……，带 `kind`、`text`）。`read::HeaderKind` 能反序列化。
- `Error` 加 `BadDoc`、`VerifyFailed`、`ParaMismatch`、`NotEditable`（`kind()` 是 `bad_doc`、`verify_failed`、`para_mismatch`、`not_editable`）。
- feature `samples` 加润色样本 `build_polish()`、中性文档样本 `neutral_doc()` / `neutral_look()` / `neutral_media()`、`more()`。

**工具清单**（本机、不花钱、不问；改文件的只交回新文件的字节）

- 新 `word_create`：`markdown`（+ `sources`）或 `doc`、`title`、`look`、`template`、`name`；新文件作附件，命令行 `--out <目录>` 写出。
- 新 `word_edit`：`file`、`edits`（`para`、`starts_with`、`text`；脚注、页眉另给 `in`、`note`、`section`、`kind`）、`name`；交回附件和报告。一处都没改成才报错：`para_mismatch`、`not_editable`、`bad_range`。
- `word_read`、`word_find`：每段的 `data` 带 `key`（不进给模型的文字）。带引文的段不再整段不能改，说明里写「引文不能改：……」。

**App 升级要改什么**

- 还没有 App 接 engine-word（v0.6 接 Pith、v0.7 接 Pomelo），这一版没有要跟着改的。
- 接入时注意 `fixed` 的含义变了：只有目录、参考文献表、页码、跨段的域和整段在内容控件里的段整段不能改；带 Zotero 引文的段能改引文以外的字（`locked` 列出不能动的几处）。
- Pith 报告、见字如面换成 `create` 时照抄 `tests/convert/` 的转换函数；和旧代码的差别见 `tests/fixtures/baseline/v0.3/DIFF.md`。

## v0.2.0（2026-11-28）「底子与读」

第一个能用的版本。App 这样引用：`engine-word = { git = "https://github.com/elenskye/engine-word", tag = "v0.2.0" }`。

**Rust 接口**

- `Document::open(&bytes)`：.docx、.docm、.dotx、.dotm；不是 Word（`NotDocx { found }`）、坏了（`Damaged { part, detail }`）、加了密码（`Locked`）分开报，Strict Open XML 报 `Unsupported`。`sniff(&bytes) -> Format`。
- `Document` 上：`read(&ReadOptions)` → `Reading`（按段落编号读，带格式标记；`to_text()`、`content()`、`rest()`）、`find(&Query, &Scope, &Cancel)` → `Found<WordLoc>`、`outline()`、`text()`、`snapshot()`、`package()`、`main_part()`。
- 从 Pith docx-engine 原样搬来、JSON 字段不改：`package::Package`、`xml::XmlDoc`、`package::{relationships, story_parts}`、`outline`（`read`、`preview`、`doc_text`、`snippet`）、`plan::Plan`、`verify`（`snapshot`、`story_of`、`compare`、`may_change`）。
- `legacy`：`open` / `open_at` → `Opened`（.docx、Pages 导出的 .docx、.doc / .rtf / .odt 的文字）；`text`、`text_at`、`pages_to_docx`、`pages_to_docx_at`。都收 `&Cancel`。.doc、.rtf、.odt 借 textutil，Pages 借装着的 Pages（macOS；别的系统报 `Unsupported`）。
- `Error`：`kind()` 和工具清单的错误种类同名，`Display` 一句中文，`detail()` 只进日志，`hint()`、`retry()`。根上再导出 engine-core 的 `Cancel`、`Cancelled`。
- feature `samples`：代码生成的样本（`samples::all()`）。

**工具清单**（`tools/*.json`，都是本机、只读、不花钱）

- `word_read`：`file`、`from`、`limit`（200）、`max_chars`（20000）、`parts`、`view`。
- `word_outline`：`file`、`depth`（3）。
- `word_find`：`file`、`query`、`max_hits`、`context`、`parts`、`paras`。
- 三个都收 .doc、.rtf、.odt、Pages。错误种类：`not_docx`、`damaged`、`locked`、`app_missing`、`automation_denied`、`bad_range`，加 engine-core 的通用种类。
- 命令行 `engine-word tools | describe | call`。

**App 升级要改什么**

- 第一次接入，没有旧版本要改。接线见 `docs/toolkit.md`。
- 读 Pages 文稿时，系统第一次会问要不要允许 App 控制 Pages，由用户点。
- Pomelo 接入时：编号从「项」（一个表格一项）改成按段落编号；不能改的原因写出是哪种域。

## v0.1.0（未打 tag）

- 初始化仓库：`CLAUDE.md`（引擎开发准则 + 本引擎的约定）、设计稿 `docs/design.md`、范围 `docs/decisions/0001`、接线说明草案 `docs/toolkit.md`、版本表和 v0.2.0 的 Phase 计划。
- 还没有可用的接口（只有 `VERSION`），App 不要引用这一版。
