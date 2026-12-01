# CHANGELOG

每个发出去的版本（tag `v<版本>`）：公共接口和工具清单的变化、App 升级要改什么。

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
