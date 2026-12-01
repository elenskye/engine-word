# engine-word 设计稿

> v0.2.0–v0.4.0 的部分已定稿，v0.5 起的是草案（在它那一版的 Phase 里写定）。范围见 `docs/decisions/0001`，开发准则见 `CLAUDE.md`「一」到「五」；工具清单、调用上下文、命中类型照 engine-core 的设计稿。每版接口的变化见 `CHANGELOG.md`，取舍见 `docs/decisions/`，这里只写结论。

## 0. 从哪来、什么留在 App

- 底子（包、XML 树、原字节写回）、读的编号、排版和核对取自 **Pith** `crates/docx-engine/`（v0.2、v0.4 原样搬来，和它逐字节一样）。
- 给模型读的写法（格式标记、不能改的原因）、润色写回取自 **Pomelo** `youzi/word.rs`（v0.3）。
- 生成把 Pith 报告、Pomelo 回复、见字如面三处合成一个中性文档模型（§3）。
- **留在 Pith**：引文（`cite/`）、Word 模板和宏（`vba.rs`、`template.rs`）、插件桥接（`src-tauri/src/word/`）、排版 Agent 的业务（从要求文档提炼规范、生成计划）。引擎给它们通用的接口：`package`、`xml`、规范和计划的格式。

## 1. 工具清单

所有工具都是本机的：`cost` 是 `local`，`confirm` 是 `never`。改文件的工具只交回新文件的字节（`writes: new_bytes`），写回原处还是另存由 App 定。参数、结果、错误的细节在 `tools/*.json` 和 `docs/toolkit.md`。

| 工具 | 版本 | 做什么 | 影响 |
| --- | --- | --- | --- |
| `word_read` | v0.2 | 按段落编号读，带格式标记；表格、脚注、页眉页脚、批注分开列；没读完给 `next` | 只读 |
| `word_outline` | v0.2 | 结构摘要：标题树、分节、表格、图片和公式的个数、样式用量 | 只读 |
| `word_find` | v0.2 | 找一个词或一句话：段落编号、所在容器、段内位置、前后文 | 只读 |
| `word_create` | v0.3 | 中性文档或 Markdown → 新的 .docx | 新字节 |
| `word_edit` | v0.3 | 润色写回：只改不同的字；正文、表格格子、脚注尾注、页眉页脚，带引文的段改引文以外的字 | 新字节 |
| `word_format` | v0.4 | 按规范排版（含结构类和新补五样），中文报告，核对不过不交文件 | 新字节 |
| `word_style` | v0.4 | 改样式和页面（只改样式，不对点名的段直接改格式，`decisions/0009`） | 新字节 |
| `word_check` | v0.4 | 只检查：摘要字数、关键词个数、参考文献条数和外文占比、图表按章编号、全文字数（和 Word 一样） | 只读 |
| `word_comment` | v0.5 草案 | 列出批注；在某段某几个字上加批注（`file`、`add`：`para`、`starts_with`、`range`、`text`、`author`） | 只读 / 新字节 |
| `word_table` | v0.5 草案 | 表格增删行列 | 新字节 |
| `word_image` | v0.5 草案 | 替换、插入图片（第几张或段落编号、`width_cm`） | 新字节 |
| `word_math` | v0.5 草案 | 把 Word 公式（OMML）读成 LaTeX，读不准的标出来 | 只读 |
| `word_pages` | v0.5 草案 | 页图：借 Word 导出 PDF，再交 engine-pdf 画；没装 Office 退回第一页缩略图 | 只读（Mac） |

错误种类（engine-core 的通用种类之外）：`not_docx`、`damaged`、`locked`、`unsupported`（Strict Open XML、非 Mac 读旧格式）、`bad_doc`、`para_mismatch`、`not_editable`、`verify_failed`、`bad_spec`、`app_missing`、`automation_denied`、`timeout`、`bad_range`。什么时候报、给模型的下一步见 `docs/toolkit.md`「出错」。

## 2. Rust 接口

全部同步，纯 Rust 部分可以跨线程。

```rust
let doc = Document::open(&bytes)?;          // NotDocx / Damaged / Locked 分开报；sniff(&bytes) 只看文件头分流
doc.read(&ReadOptions { .. })?;             // Reading：按段落编号读（§4）
doc.find(&query, &Scope { parts, paras }, &cancel)?;   // Found<WordLoc>
doc.outline()?; doc.text()?;                // 结构；纯文字
legacy::open(&bytes, &cancel)?;             // .doc、.rtf、.odt 的文字，Pages 导出后读（Mac）

create::docx(&neutral::Doc, &create::Options { media, template })?;   // 生成（§3）
edit::apply(&doc, &[Edit])?;                // 润色写回（§5）
format::run(&doc, &Spec, &Plan)?;           // 排版：排、写出、读回、核对、报告（§6）
style::apply(&doc, &[StyleSet], Some(&PageSet))?;     // 改样式和页面
checks::run_in(doc.package(), &outline, kind, min, max)?;   // 只检查的项；全文字数用 wordcount（§7）

tools::toolkit()                            // engine_core::call::Toolkit<()>，命令行 src/bin/engine-word.rs
```

- `Error` 枚举，`kind()` 和错误种类同名，`Display` 一句中文（只带部件名，不带路径），解析器原话在 `detail()`，另有 `hint()`、`retry()`。
- 从 Pith 搬来的模块（`package`、`xml`、`outline`、`plan`、`verify`、`spec`、`format`、`structure`、`verify_structure`、`checks`、`report`）名字和 JSON 字段不改，Pith 接入时只换路径。

## 3. 中性文档模型（v0.3）

三处生成合成一份 `neutral::Doc`，App 交内容和样子，引擎写成 Word 认的 .docx（真样式、真列表编号、真目录域）。类型在 `src/neutral.rs`，JSON 写法在 `tools/schemas/neutral-doc.json`，写出在 `src/create.rs`，取舍见 `decisions/0007`。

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

- **样子**：引擎只自带「素净」（正文宋体 / Times New Roman，标题黑体 / Arial，五号字、1.25 倍行距，A4）；App 交 `Look`，或交模板 .docx（用模板的样式、编号、主题、页面、页眉页脚，样式按内置名对上，缺的用素净补，编号接在模板后面）。
- **图片**由 App 交字节（PNG、JPEG、GIF；别的格式 App 先转）。
- **写出前核对**：每个部件解析一遍，用引擎自己的「读」读回来，每段的字、标题级别、列表、脚注、表格个数都对才交文件。
- 三处怎么换：Pith 报告 `tests/convert/mod.rs` 的 `from_pith_report`，见字如面 `from_article`，Pomelo 回复 `neutral::from_markdown`；和旧代码的差别在 `tests/fixtures/baseline/v0.3/DIFF.md`。

## 4. 读的编号和 find 的位置

- **段落编号**：正文里每个 `w:p` 按文档顺序从 1 编号，表格里的也编，和 Pith `outline` 的 `index` 一致（Pith 排版计划的锚点不用改）。脚注、尾注、页眉页脚、批注各自从 1 编。
- **「读」的写法**（`src/read.rs`）：每段一行「[编号]（说明）文字」，说明是在哪（表格格子、文本框）、段里有的东西、不能改的原因。格式标记照 Pomelo：`# ` 标题、`- ` / `1. ` 列表、`**粗**`、`*斜*`、`<u>下划线</u>`，字面的 `*` 写成 `\*`。
- **不能改**：整段不能改的只有目录、参考文献表、页码、跨段的域和整段在内容控件里的段（`fixed`）；段内的引文、交叉引用、题注编号、超链接、日期、插件的域和内容控件只锁里面的字（`locked`，`decisions/0006`、`0008`）。
- **纯文字**和 `outline` 一样（域代码、删除的字、公式不算，插入的算）；`mc:Fallback` 里的兼容副本编号照算、列的时候跳过（`copy`），find 也跳过。
- **分页**：到 `limit` 段或 `max_chars` 字就停，不拆段；停在表格中间时读完表格。脚注、批注跟着引用它们的正文走（`decisions/0004`）。
- **稳定编号 `key`**：engine-core `stable_id::assign` 按这一段的纯文字算，只在结构化数据里。
- **`WordLoc`** = 容器（`Body`、`Table { table, row, col }`、`TextBox`、`Footnote`、`Endnote`、`Header`、`Footer`、`Comment`）+ `para` + `key` + `label`（「表格 2 第 3 行第 1 格（第 52 段）」）+ `chars`（段内第几个字，Unicode 字符，从 0 起）。find 的单元是「读」的一段，交给 engine-core 的 `Finder`。

## 5. 润色写回（v0.3）

照 Pomelo `edit_docx`，取舍见 `decisions/0008`：

- 新旧文字按字求差，差异映射到 run 上：没改的字留在原来的 run 里，插入的字跟旁边的字同一个格式，粗、斜、下划线变了才拆 run。
- 正文段能改标题、列表（样式从文档自己取）、加段（空行）、删段（有书签、批注、图片、分节符的不删）；表格格子、脚注尾注、页眉页脚只改字和粗斜下划线。
- 不改的那一处（别的照改，`partial`）：碰到引文、段内的域、内容控件里的字，制表符、换行变了的。
- **只直接改**：不写成修订，不给前后对比。写出前核对：只有点名的段落文字变了，别的段落、故事部件逐字相同，不该动的部件逐字节相同；不过就不交文件。

## 6. 排版（v0.4）

- 从 Pith 原样搬：`spec`（规范，JSON 字段不改）、`format`（样式、页面、清冲突的直接格式、计划的样式映射、按文字认题注、受保护的分节）、`structure`（分区、页眉、页码、正文从奇数页起、三线表、脚注编号、标题紧跟）、`verify` / `verify_structure`（保真只放行该有的改动，规范逐项核对）、`checks`、`report`。**规范没写新补的五样时，排出的文件、报告、核对和 docx-engine 逐字节一样**（`format_baseline`、`real_format`），Pith 接入靠这条。
- **新补五样**（`decisions/0009`、`0011`）：目录（`toc.rs`：有的按现在的标题更新，没有的在计划的位置生成，页码交给 Word 更新域）、编号公式（`equations.rs`：同一段的、编号在下一段的、表格排的）、四线表、表注（`table_notes.rs`）、脚注分隔线。规范、计划只加可选字段；独立核对在 `verify_extras.rs`。
- **改样式和页面**（`style.rs`，`decisions/0010`）：样式按内置名、显示名、别名、ID 找；清用这些样式的段落里冲突的直接格式；换方向时边距跟着纸转。
- 不做：挪段落、算页码（交给 Word）、修订、批注、文本框里的版式。

## 7. 全文字数（v0.4）

`src/wordcount.rs`：和 Word「字数统计」不勾「包括文本框、脚注和尾注」时一字不差。规矩借本机 Word 实测（`decisions/0010`）：东亚字一个算一个，中西文共用的字看 run 上的东亚提示，破折号当空白，自动编号、公式、MACROBUTTON 算进去，东亚字体是 Times New Roman 的 run 里中文也连着算。摘要字数照旧用 Pith 的算法（排版报告要和 Pith 一样）。

## 8. 迁移和回退

| 什么时候 | 做什么 | 怎么核对 |
| --- | --- | --- |
| v0.6 接 Pith | 排版 Agent、报告导出、正文读取、知识库读 Word 换成引擎；docx-engine 只留引文、宏、模板；Pith `CLAUDE.md` 规则 4 改成「润色直接改、不给前后对比」 | 排版 Agent 在真实论文上排出的文件和换之前逐字节一样；Word 插件、引文照常 |
| v0.7 接 Pomelo | 换 `word.rs`、`articles/docx.rs`、`office.rs` 的 .doc | 柚子读、改、生成照常；见字如面导出在 Word 里和以前一样 |

**回退**：引擎有问题，App 把 tag 改回上一版；接入本身有问题，装回 App 的上一版或 `git revert`。不在 App 里留新旧两套。

## 9. 样本和真实文件

- **生成的样本**（feature `samples`，能提交）：从 Pith 搬的 `build`、`build_real_like`、`build_thesis_like`；润色样本 `build_polish`；中性文档 `neutral_doc` / `neutral_look` / `neutral_media`；新补五样 `build_extras`；字数规矩 `build_wordcount`。
- **旧代码的对照**：`tests/fixtures/baseline/`（v0.2 读、v0.3 生成和润色、v0.4 排版）。
- **真实文件**（只在本机 `local/`，不进 Git）：Pith 的真实论文和规范副本（`local/real-thesis/`）、公开的论文模板和学位论文（`local/public/`，来源在 `SOURCES.md`）。批量核对标 `#[ignore]`，`ENGINE_WORD_REAL=local` 指过去，见 README。

## 10. Mac 专属

| 什么 | 怎么做 | 没有时 |
| --- | --- | --- |
| .doc（以及 .rtf、.odt）的文字 | 系统 `textutil`，60 秒时限 | 非 Mac 交 `Unsupported` |
| Pages 的文字 | 借装着的 Pages 导出 .docx 再读（`decisions/0003`），120 秒时限 | 没装：`app_missing`；没给权限：`automation_denied` |
| 页图（v0.5） | 借装着的 Word 导出 PDF，再交 engine-pdf 画 | 没装 Office：系统快速查看的第一页缩略图 |

## 11. 还没定的

- 页图要不要直接依赖 engine-pdf（feature `pages`），还是只交回 PDF 字节、由 App 交给 engine-pdf（v0.5 定；倾向前者）。
- Seeker 的简历模板填空归谁（v0.7）。
