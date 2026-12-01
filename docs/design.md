# engine-word 设计稿

> v0.1.0 起的计划；v0.2.0、v0.3.0 的部分已定稿（§1 前五个工具、§2–§5），v0.4 起的还是草案。依据站主 2026-11-26、11-27 定的事（`docs/decisions/0001`）和引擎开发准则（`CLAUDE.md`「一」到「五」）。工具清单的格式、调用上下文、命中类型照 engine-core 的设计稿（`engine-core/docs/design.md`）。没做的接口在各版本的 Phase 里定稿，公共接口的变化由本机 Claude 审。

## 0. 现状

两家各写了一套，Peck 现在不碰 Word。

| | 读 | 生成 | 改 | 排版和核对 | 旧格式 |
| --- | --- | --- | --- | --- | --- |
| **Pith** `crates/docx-engine/`（约 6,500 行，不算引文） | `outline.rs`（477 行）：段落（样式、分节、表格里、含图、对齐、大纲级别）、样式用量、分节、表格；`doc_text` 读成纯文字（规范、模板、论文正文都用它） | `src-tauri/src/research/docx.rs`（315 行）：报告的 `render::Doc` 用 `Package` 拼成最小的 .docx（标题、表格、列表、超链接、书签和文档内跳转） | 不改正文（只改格式） | `format.rs`（1,171）按规范改样式、页面、清理冲突的直接格式；`structure.rs`（786）分区、页眉页码、奇数页起、三线表、脚注编号；`verify.rs`（891）、`verify_structure.rs`（588）用 roxmltree 独立核对；`plan.rs`、`spec.rs`、`checks.rs`、`report.rs` | 无 |
| **Pomelo** `youzi/word.rs`（1,866 行） | `read_docx`：正文按「项」编号给模型（一段一项、一个表格一项），带格式标记（`#` 标题、`-` / `1.` 列表、`**粗**`、`*斜*`、`<u>下划线</u>`），标出不能改的原因 | `markdown_to_docx`：Markdown → .docx（标题 1–3、列表、表格、引用、代码、苹方），末尾「出处」；`modules/articles/docx.rs`（559 行）：见字如面的块 → .docx（两种样子、目录域、页眉页码、图片） | `edit_docx`：按字差映射到 run，只改不同的字，其余逐字节不变；`check` 先核对能不能改；`resume_from_template`：Seeker 的简历模板填空 | 无 | `youzi/office.rs`：.doc、.docx 经系统 `textutil` 读成纯文字（知识库）；Word 里嵌的图片按位置列给模型 |

结论：
- 底子（包、XML 树、原字节写回）和排版、核对取 **Pith**，它已经在真实论文上跑过、逐字节保真。
- 给模型读的写法和润色写回取 **Pomelo**，柚子正式版在用。
- 生成把 Pith 报告、Pomelo 回复、见字如面三处合成一个中性文档模型（§3）。

留在 Pith、不进引擎的：
- `crates/docx-engine/src/cite/`（约 2,900 行，引文）；
- `vba.rs`、`template.rs`（Word 模板和宏）；
- `src-tauri/src/word/`（2,914 行，插件桥接、本机服务、搜索窗、引文样式）；
- `src-tauri/src/agent/`（排版 Agent：从要求文档提炼规范、生成计划）。

## 1. 工具清单草案

照 engine-core §1 的字段，一个工具一份 `tools/<名字>.json`。前八个已定（v0.4 的三个见 `decisions/0010`；见 `docs/toolkit.md`、`decisions/0004`；读的三个都收 .doc、.rtf、.odt 和 Pages），后面的是草案，在它那一版的 Phase 里写定。所有工具都是本机的：`cost` 是 `local`，`confirm` 是 `never`。改文件的工具只交回新文件的字节（`writes: new_bytes`），写回原处还是另存由 App 定，所以不用确认。

| 工具 | 版本 | 做什么 | 主要参数 | 结果 | 影响 |
| --- | --- | --- | --- | --- | --- |
| `word_read` | v0.2 | 按段落编号读正文，带格式标记；表格、脚注、页眉页脚、批注分开列 | `file`、`from`（段落编号）、`limit`（默认 200 段）、`max_chars`（默认 2 万字）、`parts`（正文 / 脚注 / 页眉页脚 / 批注，默认全要）、`view`（`marked` 带格式标记 / `plain` 纯文字） | 每段「[编号] 文字」，不能改的段标原因；没读完给 `next` | 只读 |
| `word_outline` | v0.2 | 结构摘要：标题树、分节、表格、图片和公式的个数、样式用量 | `file`、`depth`（默认 3） | 摘要文字 + 结构数据 | 只读 |
| `word_find` | v0.2 | 找一个词或一句话 | `file`、`query`、`parts`、`paras`（段落范围）、`max_hits`、`context` | 每处：段落编号、所在容器、段内位置、前后文 | 只读 |
| `word_create` | v0.3 | 中性文档或 Markdown → 新的 .docx | `doc`（§3 的 JSON）或 `markdown`（+ `sources`）、`title`、`look`、`template`、`name` | 新文件的字节 + 段数、页面设置 | 新字节 |
| `word_edit` | v0.3 | 润色写回：给几段的新文字，只改不同的字；正文、表格格子、脚注尾注、页眉页脚都能改，带引文的段改引文以外的字 | `file`、`edits`（每项：`in`（默认正文；`footnote`、`endnote`、`header`、`footer`）、`para`、`starts_with`、`text`；空文字 = 删段，空行 = 在后面加段） | 新文件的字节 + 改了哪几段、拒绝了哪几处和原因、核对结果 | 新字节 |
| `word_check` | v0.4 | 只检查不改：中文摘要字数、关键词个数、参考文献条数和外文占比（表格里的格子不算）、图表是否按章编号（Pith 的四项），全文字数（Word 的算法，正文和表格） | `file`、`items`（`kind`、`min`、`max`） | 每项的结果，找不到就说找不到 | 只读 |
| `word_style` | v0.4 | 改样式和页面：某个样式的字体、字号、粗斜、行距、段前段后、缩进、对齐；页边距、纸张、方向。只改样式，不对点名的段直接改格式（`decisions/0009`） | `file`、`styles`（`style` 加 `spec` 的段落样子，多了 `italic`）、`page`（纸张 A4/A3/A5/B5/Letter/Legal、方向、边距） | 新文件的字节 + 改了什么 + 核对；核对不过不交文件 | 新字节 |
| `word_format` | v0.4 | 按规范排版（含结构类：分区、页眉页码、奇数页起、三线表、脚注编号；v0.4 另补目录、公式编号、四线表、表注、脚注分隔线） | `file`、`spec`、`plan` | 新文件的字节 + 中文报告（改了什么、没处理什么、核对结果）；核对不过不交文件 | 新字节 |
| `word_comment` | v0.5 | 列出批注（批在哪一段哪几个字）；在某段某几个字上加批注 | `file`、`add`（`para`、`starts_with`、`range`、`text`、`author`） | 批注列表，或新文件的字节 | 只读 / 新字节 |
| `word_table` | v0.5 | 表格增删行列 | `file`、`table`、`insert_rows`、`delete_rows`、`insert_cols`、`delete_cols` | 新文件的字节 | 新字节 |
| `word_image` | v0.5 | 替换、插入图片 | `file`、`replace`（第几张）或 `insert`（段落编号、位置）、`image`（文件）、`width_cm` | 新文件的字节 | 新字节 |
| `word_math` | v0.5 | 把 Word 公式（OMML）读成 LaTeX | `file`、`paras` | 每个公式：段落编号、LaTeX、读不准的标出来 | 只读 |
| `word_pages` | v0.5 | 页图：借 Word 导出 PDF，再交 engine-pdf 画；没装 Office 退回第一页缩略图 | `file`、`pages`、`max_side` | 每页一张图（附件）+ 页数；退回缩略图时说明 | 只读（Mac） |

错误种类（除 engine-core 的通用种类外）：

| 种类 | 什么时候 | 给模型的下一步 |
| --- | --- | --- |
| `not_docx` | 不是 Word 文件 | 换文件；旧格式只能读文字 |
| `damaged` | 包或 XML 坏了 | 请用户在 Word 里打开另存 |
| `locked` | 加了打开密码 | 请用户去掉密码 |
| `unsupported` | Strict Open XML 等这一版读不了的 | 请用户在 Word 里另存为普通的 .docx |
| `bad_doc` | Markdown 或中性文档写得不对 | 照说明改了再试 |
| `para_mismatch` | 段落编号处的开头和 `starts_with` 对不上 | 重新 `word_read` 再改 |
| `not_editable` | 这一段不能改（域、内容控件、文本框、段内的制表符或换行……，原因写清） | 换一段，或请用户在 Word 里改 |
| `verify_failed` | 写出后独立核对不过 | 不交文件；报告里写哪里不对 |
| `bad_spec` | 规范或计划不合格 | 照报错改规范 |
| `app_missing` | 要借的 App 这台 Mac 没装（读 Pages 文稿要 Pages；页图要 Word） | 请用户在 Pages 里导出成 Word；页图用退回的缩略图，或请用户装 Office |
| `automation_denied` | 用户没给控制 Pages、Word 的权限 | 请用户在「系统设置 → 隐私与安全性 → 自动化」里允许 |
| `timeout` | 借系统或别的 App 做的事超时（textutil 60 秒、Pages 导出 120 秒） | 请用户看一眼那个 App 是不是弹了对话框（比如要密码），再试 |
| `file` | 读不了 App 给的本机文件 | 换文件，或请用户给权限 |
| `bad_range` | 段落编号超出、范围写法不对 | 先用 `word_outline` 看一共几段 |
| `cancelled` | App 取消了（engine-core 的通用种类） | 不用重试 |

## 2. Rust 接口草案

全部同步，纯 Rust 部分可以跨线程。已定的部分：

- `Document::open(&bytes)`：.docx、.docm、.dotx、.dotm 都能开。正文部件按 `_rels/.rels` 的 officeDocument 关系找（没有这份关系时退回 `word/document.xml`），整份解析一遍，坏了当场报。`package()`、`into_package()`、`main_part()`。
- `sniff(&bytes) -> Format`：只看文件头和部件名，App 拿它分流。`Format` = `Docx`、`Encrypted`、`Doc`、`Rtf`、`Odt`、`Pages`、`OtherZip`、`Unknown`。加密的 Word 是 OLE 复合文档、里面有 `EncryptedPackage`；.doc 有 `WordDocument`；只在字节里找这两个 UTF-16 的流名，不解析复合文档。
- `Error`：`NotDocx { found: Format }`、`Damaged { part, detail }`、`Locked`、`File`、`Missing(部件)`、`BadSpec`、`Unsupported(说明)`、`AppMissing`、`AutomationDenied`、`Timeout`、`Internal`，`kind()` 和 §1 的错误种类同名（`Missing` 也算 `damaged`）。`Display` 是一句中文，只带包里的部件名、不带文件路径；解析器的原话在 `detail()`，只进日志。Strict Open XML 报 `unsupported`，请用户另存为普通的 .docx。
- `package::Package`、`xml::XmlDoc` 和 `package::{relationships, story_parts}` 照 Pith 原样公开，名字和字段不改，Pith 接入时直接换路径。
- `outline`（`read`、`preview`、`doc_text`、`snippet` 和它们的类型）、`plan::Plan`、`verify`（`snapshot`、`story_of`、`compare`、`may_change`）照 Pith 原样搬，JSON 字段不改；`verify` 里核对规范是否生效的部分跟排版在 v0.4 搬（见下面 v0.4 一条）。`Document` 上有 `outline()`、`text()`、`read()`、`snapshot()`。
- `read::ReadOptions { from, limit, parts: Parts { body, notes, headers, comments }, view: View::{Marked, Plain} }` → `Reading { total, paras, next, tables, notes, headers, comments, counts }`，`Reading::to_text()` 是给模型的写法（§4）。
- `legacy::{text, text_at, pages_to_docx, pages_to_docx_at}`（`decisions/0003`），都收 `&Cancel`（engine-core 的，根上再导出）。`legacy::open` / `open_at` → `Opened::{Word { format, doc }, Text(Text)}`，上面有 `format()`、`document()`、`read()`、`find()`：工具包从这里进。
- `ReadOptions` 加了 `max_chars`（默认 2 万）和 `ReadOptions::ALL`（整份读）；`Para.at`；`Reading::content()`、`rest()`（`to_text` = 这两样加「接着读」）；`read::from_text`（只有文字的旧格式照同样的编号读）。读过头报 `BadRange`。
- `find::{find, paras, Scope, WordLoc}`，`Document::find(&query, &scope, &cancel)`（§4）。
- `Error` 加了 `BadRange`、`Cancelled` 和 `hint()`、`retry()`；`Format` 能序列化（`docx`、`pages`……）、有 `label()`。
- `tools::{toolkit, manifest, call}`，命令行 `src/bin/engine-word.rs`。
- v0.3：`neutral`（`Doc`、`from_markdown`，§3）、`create::docx`（§3）、`edit::{apply, Edit, In, Edited, Changed, Rejected}`（§5）；`read::Para` 加 `key`、`locked`；`Error` 加 `BadDoc`、`VerifyFailed`、`ParaMismatch`、`NotEditable`；`read::HeaderKind` 能反序列化、默认 `Default`。
- v0.4 Phase 4：`format::run(&Document, &Spec, &Plan) -> Formatted { bytes: Option<…>, report, problems, checks, markdown }`（保真不过 `bytes` 是 `None`，报告照有）；`style::{apply, StyleSet, PageSet, Styled, StyleDone, PAPERS}`；`checks::Kind::WordCount`；`spec::TextStyle` 加 `italic`（可选，不写时序列化不出现）和 `validate`、`is_empty`。规范、计划的 JSON Schema 在 `tools/schemas/format-spec.json`、`format-plan.json`（`tests/schemas.rs` 核对和代码一一对应）。
- v0.4：`spec::Spec`（和它的各个部分、`same_font`、`cm_to_twips`）、`format::{apply, apply_with_plan, Report}`、`structure::{apply, StructReport, Zone}`、`verify::{check_spec, check_spec_with_plan, check_protected, check_own_indents, check_page_breaks, verify_all, Check}`、`verify_structure::{compare, check}`、`checks::{run, word_count, Kind, Outcome}`、`report::markdown` 照 Pith 原样搬（Phase 2、3），名字、JSON 字段、报告的写法都不改，Pith 接入时只换路径；排出的文件和 docx-engine 逐字节一样。`Error::BadSpec` 的说法改成「排版设置有误：…」（规范、计划、`word_style` 的样式都用它）。

```rust
let doc = Document::open(&bytes)?;          // NotDocx / Damaged / Locked 分开报（已做）
doc.outline()?;                             // Outline：段落、样式用量、分节、表格（已做）
doc.read(&ReadOptions { from: 1, limit: 200, parts, view: View::Marked })?;   // Reading，§4 的编号（已做）
doc.text()?;                                // 纯文字（知识库、规范文件用；已做）
doc.find(&query, &Scope { parts, paras }, &cancel)?;                        // Found<WordLoc>（已做）

create::docx(&neutral::Doc, &create::Options { media, template })?;   // Created { bytes, 段数、页面…}（已做）
neutral::from_markdown(md, &sources);       // Markdown → 中性文档（已做）
edit::apply(&doc, &[Edit])?;                // Edited { bytes, changed, rejected, parts }，写出前核对（已做）
format::apply(&doc, &Spec, &Plan)?;         // (Vec<u8>, Report)，写出前核对（v0.4）
verify::compare(&before, &after, &Allowed)?;                                // Vec<Problem>

legacy::open(&bytes, &cancel)?;             // Opened：.docx、Pages 成 Document，.doc、.rtf、.odt 成文字（已做）
legacy::text(&bytes, &cancel)?;             // .doc、.rtf、.odt、Pages 只读文字（macOS；已做）
pages::render(path, &pages, max_side)?;     // 页图（macOS，v0.5）

tools::toolkit()                            // engine_core::call::Toolkit<()>（已做）
```

- 低层的 `package::Package`、`xml::XmlDoc` 也公开：Pith 的引文（留在 Pith）在它们上面读写内容控件和数据部件，接入后改用引擎的这两个类型。
- `Error` 枚举，中文 `Display`，映射到 engine-core 的 `ToolError` 种类。

## 3. 中性文档模型（v0.3）

三处生成合成一份 `neutral::Doc`，App 交内容和样子，引擎写成 Word 认的 .docx（真样式、真列表编号、真目录域）。类型在 `src/neutral.rs`，JSON 的完整写法在 `tools/schemas/neutral-doc.json`（`tests/create.rs` 核对两边对得上），写出在 `src/create.rs`。

```text
Doc    { title, meta: { subtitle, byline, date, tags, author }, blocks: [Block], look: Look }
Block  = heading { level 1–6, inlines, bookmark? } | para { inlines, align?, bookmark? }
       | list { ordered, start?, items: [{ level 0–8, inlines, ordered?, done? }] }
       | quote { inlines, label?, tint? } | code { lines, lang? }
       | table { head?, rows: [{ cells: [inlines], bookmark? }] }
       | picture { src, width_pt, height_pt, caption?, alt? } | note { inlines }
       | rule | toc { title? } | page_break
Inline = text { text, bold, italic, underline, strike, code, sup, sub, highlight?, color? }
       | link { url, inlines } | ref { to, inlines } | bookmark { name } | footnote { inlines }
       | picture { src, width_pt, height_pt }
Look   = fonts、colors、size_pt、line、title_align、page（纸张、横向、页边距）、header、header_on_first_page、page_numbers、toc
```

- **JSON**：块和行内都是带 `type` 的对象（`snake_case`），不认识的字段报错；图片只写 `src`，字节由 App 在 `create::Options::media` 里交（PNG、JPEG、GIF，按字节认；HEIC、WebP 这类先由 App 转）。工具清单的参数格式（engine-core）写不了带标签的联合，`word_create` 的 `doc` 参数指向这份 Schema。
- **样子**（站主 2026-11-30 定，`decisions/0006`）：引擎只自带「素净」（正文宋体 / Times New Roman，标题黑体 / Arial，代码 Courier New，五号字、1.25 倍行距，A4、上下 2.54 左右 2.2 厘米）。Pomelo 的「柚儿园」「印刷」由 Pomelo 交 `Look` 的字体和颜色（见字如面现在的 `Theme`：墨色、浅色、链接、笔色、线色、纸色、代码底、高亮和底色的名字）。
- **模板**（`create::Options::template`）：用模板的样式、编号、主题、字体表、最后一节的页面（纸张、边距、分栏、页码格式、首页不同）、页眉页脚（连同它们的关系和图），和 settings 里的制表位、奇偶页不同、字距、compat。样式按 Word 内置的样式名对上（「heading 1」「Title」「List Paragraph」「caption」「toc 1」……，不分大小写），模板里没有的用素净的定义补上（ID 撞了加 `EW` 前缀，basedOn 指模板的正文样式）。编号接在模板的后面（abstractNumId、numId 都从模板最大的往后数）。用模板时 `Look` 的字体、颜色、页面、页眉页码不用；模板的正文内容不要（填模板是另一件事，接 Pomelo 时定）。
- **写出前核对**：每个 XML 部件解析一遍；用引擎自己的「读」读回来，每段的纯文字、标题级别、是不是列表、哪种列表，脚注的字，表格个数，都和写的时候记下的一样才交出文件，不然报 `verify_failed`。
- **Word 认不认**：`tests/word_app.rs`（`#[ignore]`，Mac）借本机的 Word 打开生成的文件、导出 PDF；弹「修复」就导不出来。Word 的沙盒对每个文件路径要授权一次（站主点），文件夹固定在 `local/word-check/`，同一个路径以后不用再点。
- 写法上的取舍见 `decisions/0007`。

| 来源 | 换法 |
| --- | --- |
| Pith `research-engine::render::Doc`（标题、副标题、短答、各节；`Text`、`Strong`、`Ref`、`Link`、`Flag`、`Tag`；段落、两种列表、表格、引文、小标题） | 署名 → `meta.subtitle`；「短答」/「概要」和「全过程」→ 标题 1，各节 → 标题 2（没有「全过程」时标题 1）；小标题 → 标题 3；`Ref` → 加粗的 `Ref`，事实表那一行带同名书签；`Flag` → 红字黄底加粗的 `Text`，后面红字「（原因）」；`Tag` → 深黄的「〔标签〕」。转换函数 `tests/convert/mod.rs` 的 `from_pith_report` |
| Pomelo 回复的 Markdown + 出处 | `neutral::from_markdown`（pulldown-cmark：标题 1–6、多层列表、任务框、表格、引用、代码、分隔线、行内粗斜删除线代码、链接、脚注）；出处成文末一节「出处」 |
| 见字如面的块（`h`、`p`、`li`、`quote`、`code`、`table`、`hr`、`pic`、`note`；run 的粗斜下划删除、代码、上标、高亮色、链接、行内图）+ 主题色 | 一一对应；连着的 `li` 合成一个列表（`mark` 是数字的是有序，☑ / ☐ 是任务项，做完的加删除线和浅色）；表格第一行作表头；日期和标签照原来的分隔写进 `meta.byline`；主题色、字体、页边距进 `Look`；目录（印刷的标题「目　录」用 `toc` 块）、页眉（「标题　见字如面」）、页码进 `Look`。转换函数 `tests/convert/mod.rs` 的 `from_article` |

图片由 App 交字节（HEIC、WebP 这类先由 App 转成 JPEG；以后 engine-image 管）。公式、图表这类 App 画好的图也作 `Picture`。

**和旧代码比**（`tests/create_baseline.rs`）：12 份旧生成的输入换成中性文档写出，纯文字逐字一样、标题、表格、图、跳转逐个一样；不一样的地方（表格后的空段、真链接、真列表编号、目录列 1–3 级、页眉一行字）逐条写在 `tests/fixtures/baseline/v0.3/DIFF.md`。12 份 Word 都打得开、导得出 PDF。

**工具 `word_create`**（`tools/word_create.json`）：`markdown`（加 `sources`）或 `doc` 二选一，`title`、`look`、`template`（模板文件）、`name`；图片的 `src` 写文件路径，工具经 `Ctx.files` 读字节。新文件作附件（`Attachment`，`.docx`）交回，`data` 是 `Created` 的数加 `name`、`bytes`；命令行加 `--out <目录>` 写出。

## 4. 读的编号和 find 的位置

- **段落编号**：正文里每个 `w:p` 按文档顺序从 1 编号，表格里的也编，和 Pith `outline` 的 `index` 一致。Pith 排版计划里的锚点（段落编号 + 开头文字）不用改。
- Pomelo 原来按「项」编号（一个表格算一项），接入时改成这套。读给模型时，表格整块列出（前面一行「表格 2：3 行 4 列」，读到一半的表格读完再停），每格标「[编号]（表格 t 第 r 行第 c 格）」，润色照样能改格子里的字。
- **「读」的写法**（`src/read.rs`）：
  - 每段一行「[编号] 文字」；有说明时写成「[编号]（说明；说明）文字」。说明依次是：在哪（表格格子、文本框里）、段里有的东西（图片、公式、文本框、「脚注 1」「批注 2」）、不能改的原因（「不能改：域（页码、目录这类）」；空段只写「空段」）。
  - 格式标记照 Pomelo：`# ` 标题（样式名「heading N」，没有就看大纲级别；样式写了大纲级别 9 就是正文，不再继承它基于的标题样式）、`- ` / `1. ` 列表（直接设的编号，项目符号看第 0 级）、`**粗**`、`*斜*`、`<u>下划线</u>`（只看 run 上直接设的格式），字面的 `*` 写成 `\*`，像标记的开头前面加 `\`。不能改的段只给纯文字。
  - 不能改的原因：域、文本框、内容控件、公式、修订、和上面的格子合并了、表格里的表格、只有图片、空段。其中域只有目录、参考文献表、页码三种，和不在这一段里开始、收尾的（跨段的、坏了的），整段不能改；段内的引文、交叉引用、题注编号、超链接、日期、插件的域，和段里的内容控件（Pith 的引文控件这类；段落整个在内容控件里的照旧整段不能改），只锁里面的字，列在 `Para.locked`（`kind`、`text`），说明里写「引文不能改：（张三，2020）、……」（一种最多列 5 处），别的字能改（站主 2026-11-30 定，`decisions/0006`、`0008`）。域写出是哪种（目录、参考文献表、引文、页码、交叉引用、题注编号、超链接、日期、插件），结果跨好几段的域（参考文献表、目录）中间的段也算。不能整段删的原因：分节符、图片、脚注、书签或批注。比 Pomelo 多了内容控件（段内的也算，Pith 的引文是内容控件）、公式、修订、嵌套表格。
  - 段落的纯文字和 `outline` 一样（域代码、删除的文字、公式不算，插入的字算）；`mc:Fallback` 里的兼容副本编号照算、列的时候跳过。
  - 脚注、尾注按正文里第一次引用的先后编「脚注 N」（和 Word 显示的一样），位置用 `w:id`；批注按引用先后编「批注 N」，写上谁批的、批在第几段哪几个字；页眉页脚一个部件列一次，写上用它的那几节（「第 1–2 节页眉」「第 3 节偶数页页脚」）。
  - 最后一行说还有什么没列（脚注几条、页眉页脚几个、批注几条）、从第几段接着读。
  - 分页：到 `limit` 段或 `max_chars` 字就停，不拆段；停在表格中间时读完表格，剩下的太长就停在一行末尾。脚注、尾注、批注只列这次读到的正文里引用的（没引用的在从第 1 段读的那次），页眉页脚在从第 1 段读的那次列（`decisions/0004`）。
- 脚注、尾注、页眉页脚、批注各自编号，读的时候单独列，位置写成「脚注 3」「第 2 节页眉」「批注 5」。
- **每段的稳定编号 `key`**（v0.3，站主 2026-11-30 定，`decisions/0006`）：engine-core `stable_id::assign` 按「读」出的这一段的纯文字算，8 个字母数字；正文（含表格里的）在一份文件里不重，脚注、尾注、页眉页脚、批注各算各的。文件别处改了，这一段的编号不变；这一段的字改了，编号就变，App 按内容再找。只放在结构化数据里（`word_read` 每段、`word_find` 每处），不进给模型的文字。接 Pith 时知识库直接用，和 engine-txt、engine-web 的一样。
- `WordLoc { container, para, label, chars }`：
  - `container`：`Body`、`Table { table, row, col }`、`TextBox`、`Footnote { id }`、`Endnote { id }`、`Header { section, kind }`、`Footer { section, kind }`、`Comment { id }`（JSON 里展开：`"in": "table", "table": 2, …`）；
  - `para`：段落编号（正文用全文的，脚注、页眉、批注里的从 1 编）；
  - `label`：给人看的位置，和「读」一样；
  - `chars`：段内第几个字到第几个字（Unicode 字符，从 0 起，不含后一个）。
- find 给模型的写法：「第 37 段」「表格 2 第 3 行第 1 格（第 52 段）」「脚注 4」「第 1–2 节页眉」「批注 2」。
- find 的单元是「读」的一段：纯文字（域代码、删除文字、公式不算），兼容副本跳过，交给 engine-core 的 `Finder`。范围参数 `parts`、`paras`；给了 `paras` 时脚注、批注跟着引用它们的段落走，页眉页脚不找。

## 5. 润色写回（v0.3）

照 Pomelo `edit_docx` 的做法：

- 新旧文字按字求差，差异映射到 run 上：
  - 没改的字留在原来的 run 里，格式不动；
  - 插入的字跟旁边的字同一个格式；
  - 粗、斜、下划线变了的地方才拆 run，其他属性照抄。
- 标题级别、列表从文档自己的样式取（按名字找「标题 N」，附近列表段的编号）。
- 新文字里有空行：在这一段后面加段，照抄这一段的段落属性，不带分节符。
- 新文字是空的：删段。有书签、批注、图片、分节符的段不删。
- 段内的制表符、换行变了的那一处不改（它们不在 run 的文字里；紧挨着的字和它算一处，原因里告诉模型把它原样留着再改）。
- 表格保持行列，只改格子里的字。
- 文件里别的东西（表格结构、图片、批注、样式）逐字节不变。

能改的地方和引文（站主 2026-11-30 定，`decisions/0006`）：

- **正文、表格格子、脚注尾注、页眉页脚**都能改。改动写明在哪：`in` 是 `body`（默认）、`footnote`、`endnote`、`header`、`footer`，和 `WordLoc` 的容器一样；段落编号在各自里面从 1 起（和「读」的编号一样）。批注在 v0.5。
- **带引文的段，引文外的字能改**：Zotero 引文域（`ADDIN ZOTERO_ITEM` 的域代码和显示的结果）、Pith 的引文内容控件按原字节不动；字差碰到引文里面的那一处就拒绝这一处（`not_editable`，「改到了引文」），这一段别的改动照做。新文字里引文那几个字要原样留着，删了也算碰到。
- 参考文献表、目录、页码这类整段由 Word 或 Zotero 刷新的段照旧不能改；别的域（超链接、交叉引用、题注编号、日期）同引文：域外的字能改、域内不动。

**只直接改**：不写成 Word 修订，也不给前后对比，站主在 Word 里自己看。写出前核对：

- 只有点名的段落文字变了；
- 别的段落、别的故事部件逐字相同；
- 不该动的部件逐字节相同。

核对不过就不交文件（`verify_failed`）。

**做法**（`src/edit.rs`，取舍见 `decisions/0008`）：

- `Edit { in, note, id, section, kind, para, starts_with, text }`（`Edit::for_para(&Para, text)` 照「读」给的一段拼，App 接线用）：`in` 是 `body`（默认）、`footnote`、`endnote`、`header`、`footer`；正文的 `para` 是「读」的段落编号（表格格子里的段也编）；脚注、尾注用 `note`（第几条，和读出的「脚注 N」一样）或 `id`（「读」的 `container` 里的 `w:id`）；页眉页脚用 `section`（读出的「第 1–2 节页眉」里任一节，默认 1）+ `kind`（`default`、`first`、`even`）；`para` 在脚注、页眉里从 1 起。
- `apply(&doc, &edits) -> Edited { bytes, changed: [Changed { edit, label, in, para, added, deleted, partial }], rejected: [Rejected { edit, label, in, para, kind, why }], parts }`（按改动的先后排；`edit` 是第几处改动）。新文字和读出来的一样的那一处跳过。编号都按改之前的文档算。不行的那几处不改、写进 `rejected`（`para_mismatch`、`not_editable`、`bad_range`），别的照改；一处都没改成时 `changed` 是空的。
- 表格格子、脚注、页眉页脚的段只改字和粗斜下划线；正文段能改标题、列表、加段、删段。一段里碰到制表符、换行、引文、域、内容控件的那一处不改，别的照改，`partial` 为真。
- 实现：roxmltree 定位（和「读」同一个解析器，编号和字一一对得上），按字节替换，没改的字节原样。写出前读回逐段核对、`verify::story_of` 比域代码、书签、图片这些。
- **和 Pomelo 比**（`tests/edit_baseline.rs`）：Pomelo 的 25 个用例里 16 个改成的逐字节一样；5 个拒绝的照旧拒绝、原因一样（表格里合并格子那个，按「其余照改」别的格子改了）；4 个按「项」才有的写不出来（整表改成字、删表、加行、整格改好几段）。
- **样本和真实副本**（`tests/edit.rs`）：每一段原样写回，文件逐字节一样；随机改几处字，只有点名的段变了、别的部件逐字节不变。真实副本 32 份 .docx：原样写回 15,609 段；随机改 973 段（每份都挑带引文的段、表格格子、页眉页脚），只有这几段变了，改了的部件里每个域和内容控件原文不变。

**引文、域、脚注页眉**：

- 引文和段内的域：`apply` 把每个最外层的域（begin 的 run 到 end 的 run）、`fldSimple`、段里的内容控件当成一处不能动的。差异里碰到它里面的字（删、改、在中间插）的那一处不改，原因写「改到了引文「（张三，2020）」（里面的字要原样留着）」；在它前后插的字另写一个 run 放在外面（格式照最近的能改的 run，不照引文的上标）。有不能动的几处的段不能整段删。
- 脚注、尾注、页眉页脚：改各自的部件（照正文部件的关系找真实的部件名），只改字和粗斜下划线。
- 工具 `word_edit`（`tools/word_edit.json`）：`file`、`edits`、`name`；交回附件和报告；一处都没改成时报错。
- **核对**（`tests/edit_citations.rs`）：润色样本里引文前后的字改了，Zotero 的域（域代码拆在两个 run 里的那个也算）、Pith 的引文控件、交叉引用、题注编号的原文一字节不差；改到引文里面、删掉引文的那一处不改、说得清；脚注、尾注、两种页眉改了，别的部件逐字节不变；参考文献表、页码照旧不能改。借 Word：改过的润色样本和两份改过的真实论文副本都打得开、导得出 PDF；真实论文副本 30 段带引文的段在引文后加字，64 个 Zotero 域原文一字节不差，Word 里点 Zotero「Refresh」照常，加的字还在。

## 6. 排版搬过来的边界（v0.4）

| Pith docx-engine 的模块 | 去向 |
| --- | --- |
| `xml`、`package` | v0.2 进引擎（底子） |
| `outline`（含 `doc_text`、`preview`）、`verify` | v0.2 进引擎 |
| `format`、`structure`、`verify_structure`、`plan`、`spec`、`checks`、`report` | v0.4 进引擎（`plan` 在 v0.2 先搬；Phase 2 搬 `spec`、`format`、`checks`、`report` 和 `verify` 的后一半，Phase 3 搬结构类） |
| `fixture`、`spec/thesis-sample.json`（合成的规范） | v0.2 进引擎的 `samples` |
| `main.rs`（命令行） | 不搬，换成引擎的命令行（`apply`、`verify` 变成 `word_format` 和核对） |
| `cite/`、`vba`、`template` | 留在 Pith |

- Pith 接入后（v0.6），`docx-engine` 只剩引文、宏、模板。
- 它和 Pith 的排版 Agent、报告导出、正文读取都改成依赖 engine-word（git tag）。
- 引文读写内容控件和数据部件，用引擎公开的 `package`、`xml`。
- 规范（`Spec`）和计划（`Plan`）的 JSON 格式照搬，字段不改，Pith 存下的规范和计划照样能用。
- 学校规范的具体内容（真实的那几份）是 Pith 的数据，不进引擎。
- 参考文献表的字体：Zotero 刷新参考文献表时整段套「Bibliography」样式，样式没设字体就变成主题字体（Aptos）。docx-engine 排版时已经设好（规范有参考文献一项时照它，没有时正文样式和文档默认字体也写明了），搬过来就有，v0.4 在 Word 里点 Refresh 核对。
- **v0.4 另补 Pith 做不了的五样**（站主 2026-12-01 定，`decisions/0009`）：目录（生成、更新，各级字体；页码交给 Word 更新域）、公式编号靠右（两个制表位，字和公式不动）、四线表（合计行上面加一条线）、表注（紧跟表格的「注：」段照规范的样子，不挪位置）、脚注分隔线（只改分隔符）。规范、计划只加可选字段；**规范没写这五样时，排出的文件和 docx-engine 逐字节一样**；每样都有独立核对。
  - 目录、公式编号（Phase 5，`decisions/0011`）：`src/toc.rs`、`src/equations.rs`，在 `structure::apply` 里排（先公式，再目录，目录插删了段落以后分区按挪过的编号做）；核对在 `src/verify_extras.rs`（保真时目录那几段不比、新加的 `_Toc` 书签不算、编号公式段不看空白；生效逐项）。
  - 四线表、表注、脚注分隔线（Phase 6，同上）：四线表在 `structure::three_line`，表注在 `src/table_notes.rs`（样式 RL Table Note 在 `format` 里建），分隔线在 `structure::footnote_separator`（去掉 Word 的线、改成段落下边框）；核对在 `verify_structure::check_table` 和 `verify_extras`。

## 7. 从两家搬什么、怎么核对旧行为

| 什么时候 | 搬什么 | 怎么核对 |
| --- | --- | --- |
| v0.2 | Pith `xml`、`package`、`outline`、`verify`、`fixture` | 搬之前用 docx-engine 对样本和真实副本跑一遍：读进来直接写回的字节、`outline` 的 JSON、`doc_text`、`verify` 的结果，存成对照；搬完必须逐字节、逐字段一样 |
| v0.3 | Pomelo `read_docx`、`edit_docx`、`check`、`markdown_to_docx`；Pith `research/docx.rs`；Pomelo `articles/docx.rs` | Pomelo 的测试用例搬过来：改写结果和原来逐字节一样（编号按 §4 换算）；生成的 .docx 用 `doc_text` 读回，内容和原来一样，样子在 Word 里看 |
| v0.4 | Pith `format`、`structure`、`verify_structure`、`plan`、`spec`、`checks`、`report` | docx-engine 的 `tests/`（format、structure、w5_layout、plan、outline）搬过来照样过；真实论文副本排一遍，输出和 docx-engine 逐字节一样 |
| v0.6 接 Pith | 换依赖 | Pith 的排版 Agent 在真实论文上排出的文件和换之前逐字节一样；Word 插件、引文照常；Pith `CLAUDE.md` 规则 4 改成「润色直接改、不给前后对比」 |
| v0.7 接 Pomelo | 换 `word.rs`、`articles/docx.rs`、`office.rs` 的 .doc | 柚子读、改、生成照常；见字如面导出在 Word 里看起来和以前一样；Seeker 的简历模板填空能用 `word_edit` 表达就换，不能就留在 Pomelo（接入时定） |

**回退**：引擎有问题，App 把 tag 改回上一版。接入本身有问题，装回 App 的上一版，或 `git revert` 接入那几笔。不在 App 里留新旧两套。

## 8. 样本和真实文件

- **生成的样本**（`samples` feature，能提交）：
  - 搬 docx-engine 的 `fixture::build`：三级标题、目录域、脚注尾注、批注、修订、代码块、合并单元格表格、图片、公式、SEQ 题注、交叉引用、编号列表、横向分节、页眉页脚、内容控件，样式 ID 仿中文版 Word；
  - 搬 `build_real_like`、`build_thesis_like`；
  - 生成用的中性文档 `neutral_doc`、App 的样子 `neutral_look`、图 `neutral_media`（PNG 和 `samples/media/` 下 sips 转的 JPEG、GIF，v0.3）。
  - 润色样本 `build_polish`（v0.3）：Zotero 引文域、Pith 引文控件、超链接、交叉引用、题注、脚注尾注（脚注里也有引文）、三种页眉、跨三段的参考文献表域。
- **旧代码的对照**（v0.3，`tests/fixtures/baseline/v0.3/`，`tools/old-baseline` 原样跑旧代码生成）：Pith 报告、Pomelo 回复（含 Pomelo `chat.rs` 里的简历、计划表、长文）、见字如面各几份生成，和 Pomelo 润色写回的 25 个用例。
- **真实文件**（只在本机 `local/`，不进 Git）：
  - Pith `local/real-thesis/` 的副本（学校规范、两份真实论文和它们的计划）；
  - 站主另给的 Word 存过的文档。
  - 批量核对标 `#[ignore]`，用环境变量 `ENGINE_WORD_REAL=<目录>` 指过去，手动跑。

## 9. Mac 专属

| 什么 | 怎么做 | 没有时 |
| --- | --- | --- |
| .doc（以及 .rtf、.odt）的文字 | 系统 `/usr/bin/textutil -convert txt -encoding UTF-8 -output <临时文件>`，60 秒时限 | 非 Mac 交 `Unsupported` |
| Pages 的文字 | 借装着的 Pages 导出 .docx 再读（`decisions/0003`），120 秒时限 | 没装：`app_missing`；没给权限：`automation_denied`；非 Mac：`Unsupported` |
| 页图 | 借装着的 Word（AppleScript，不开窗口）导出 PDF，再交 engine-pdf 画；Word 的沙盒对文件位置有限制，导出走临时目录 | 没装 Office：系统快速查看的第一页缩略图；没给控制 Word 的权限：`automation_denied` |

## 10. 还没定的

- §4 的编号用 Pith 的段落编号（表格里的也编），Pomelo 接入时跟着改。这是 Claude 定的，审稿时再看一眼。
- 页图要不要直接依赖 engine-pdf（feature `pages`），还是只交回 PDF 字节、由 App 交给 engine-pdf（v0.5 定；倾向前者，App 少接一次线）。
- Seeker 的简历模板填空归谁（v0.7）。
