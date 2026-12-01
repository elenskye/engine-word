# HANDOFF

更新：2026-12-01 · v0.4.0 Phase 5「目录、公式编号」、Phase 6「四线表、表注、脚注分隔线」完成 · 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10）

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App；所有引用统一钉最新 tag；v1.0.0 只是完全体的标志，不冻结。

## 现在在哪

- v0.4.0「排版与样式」在做（计划见 `ROADMAP.md`）：Phase 1–6 完成，**停在这里等站主说「进入下一期」开 Phase 7**（收尾：全量核对、文档、打 tag）。还没有 App 钉 engine-word，这一版中间不发 tag。

## 这一轮（站主说 5、6 一起做，各自 commit）

站主定的（提问）：新生成的目录加「目  录」标题、另起一页；编号公式前后的空白换成制表符；排了目录自动打开「打开时更新域」；表格和「注：」之间只隔着空段也算紧跟。全部取舍在 `docs/decisions/0011`。

### Phase 5 目录、公式编号（`6ade57a`）

- `src/toc.rs`：有目录的按现在的标题更新条目，没有的在计划 `layout.toc_at` 那一段前面生成（`TOC \o "1-N" \h \z \u`，标题用「TOC Heading」样式）；条目带跳到标题的链接（标题上的 `_Toc` 书签，原来有就用）、页码域留空、打开时更新域。认域代码的 `\o "a-b"`、`\t "样式,级别"`（「标题 1」认成 heading 1）、`\u`，认「域从目录标题段末尾开始」的写法（公开样本里很常见）。
- `src/equations.rs`：正文里「公式（Word 公式、MathType 这类对象、图片）+ 括号编号」单独一行的段，删掉前后的空白换成两个制表符，段落上写居中、靠右制表位（版心宽度）、左对齐、缩进 0；书签、批注标记不算字。计划 `layout.skip_equations` 能排除。
- `src/verify_extras.rs`：独立核对（保真时目录那几段不比、新书签不算、编号公式段不看空白；目录的位置、域代码、条目和标题一条条对、链接和页码域、更新域；公式每段只剩「⇥公式⇥编号」和制表位）。目录插删段落以后，分区、受保护段落、段前分页按挪过的编号对（`Plan::shifted`、`check_protected_mapped`、`check_page_breaks_mapped`）。
- 规范 `toc` 能分级写（数组，旧的一个对象照收）、`structure.toc`、`structure.equation_numbers`；计划 `layout.toc_at`、`layout.skip_equations`。

### Phase 6 四线表、表注、脚注分隔线（这一笔）

- 四线表：`structure.four_line_tables`（要和三线表一起开），最后一行第一格是「合计」「总计」……（计划 `layout.total_labels` 能换）的，合计行上面加 0.75 磅的线；`verify_structure::check_table` 多核对一种。
- 表注：规范 `table_note`，新建样式 RL Table Note；`src/table_notes.rs` 认紧跟表格（只隔空段也算）的「注：」「Note:」段套样式；不紧跟的、计划认成别的样式的列进报告。
- 脚注分隔线：`structure.footnote_separator`（`length_cm` 或 `length_ratio`、`width_pt`）：去掉 Word 自己画的线，分隔符那段改成下边框，线长用右缩进定；接续分隔线不动。
- 改的文件（两期合计）：`src/{toc,equations,table_notes,verify_extras}.rs`、`src/samples/extras.rs`（新）、`src/{spec,plan,structure,format,verify,verify_structure,report,samples,lib}.rs`、`tools/schemas/format-{spec,plan}.json`、`tools/word_format.json`（说明、两个例子）、`tests/extras.rs`（新，14 个）、`tests/{schemas,real,word_app}.rs`、`docs/{design,toolkit}.md`、`docs/decisions/0011`（新）、`ROADMAP.md`、`HANDOFF.md`。

### 测试材料（站主让联网找的）

- `local/public/`（不进 Git）：12 份公开的 .docx——各校论文模板（江西财经大学、南京航空航天大学、中国科学院大学、北京科技大学、中国矿业大学、华中科技大学本科、重庆交通大学、四川大学、南开大学、苏州大学）和两份公开的学位论文（华中科技大学 2016 硕士、北航 2013 硕士），来源、大小、许可、里面有什么写在 `local/public/SOURCES.md`。带「（3.5）」式编号公式的有 8 份（制表符、空格、STYLEREF+SEQ 域编号、MathType / AxMath 对象），带「合计」行表格的 3 份，带紧跟表格「注：」的 2 份。两份学位论文没写许可，只在本机测、不提交。
- 没找到的：「总计」「Total」结尾的表格；图片排的编号公式。

## 测试

- `./scripts/check.sh`：**通过**（fmt、两种配置的 test 和 clippy）。
- 合成样本：`cargo test --features samples --test extras`：14 个全过（目录生成、更新、改级数、公式、跑两遍一样、没位置报告不猜、受保护 / 过期位置拒绝、四线表表注分隔线、空段隔开的表注、计划换合计字 / 计划规则优先、错的规范不收；两组「逐项改坏查得出」）。`tests/schemas.rs`、`tests/tools.rs`（两个新例子）照过。
- 规范没写新补五样时：`format_baseline` 样本 10 个、`ENGINE_WORD_REAL=local cargo test --features samples --test real real_format -- --ignored` 真实副本 10 个用例和 Pith 逐字节一样。
- 新补五样的真实验收：`ENGINE_WORD_REAL=local cargo test --features samples --test real real_extras -- --ignored --nocapture`：14 个全过（保真全过、规范核对全符合）。两份论文按带新补五样的重庆大学规范排（`local/real-thesis/w4/cqu-v04.spec.json`，目录各级照 C7）：完整稿在「1引言」前新生成目录（24 条、加书签 24），终稿更新目录（26 条）；两份的 2 个表注都排上（终稿那两个隔着空段）；分隔线版心 1/4。公开样本：目录全部更新（10–94 条），编号公式 32 段，四线表 3 个（CUMT、JUFE、NUAA 的「合计」表），表注 7 段，13 份有脚注的分隔线都改了。
- Word（`cargo test --features samples --test word_app word_updates_tocs -- --ignored --nocapture`，经已授权的五个路径，不弹授权）：打开、更新每个目录、导出 PDF（`local/runs/v0.4.0/word-check/extras/`）。Phase 5、Phase 6 排出的各 16 份（合成 2 + 论文 2 + 公开 12）全部打得开、目录更新得了、导得出 PDF，不弹授权（Phase 5 的 PDF 在 `extras-phase5/`，Phase 6 的在 `extras/`）。看了 JUFE 第 12 页：顶线、底线粗，栏目线、合计线细，「注：」照表注样子。这条测试又加了第三份合成样本（四线表、表注、分隔线），下次跑就有。
- 目录页码（`python3 -I local/checks/toc_pages.py <PDF 文件夹>`，看 Word 更新后的目录每条页码和标题所在页的页码）：重庆大学终稿 26 条对上 25 条（没对上的是「目 录」标题自己那一条，在目录页上），完整稿 24 条对上 22 条（另两条是封面上的论文题名，封面没有页码）；公开样本 NUAA 36/36、四川大学 43/43、重庆交通 10/10、北科大 60/62、合成样本 7/7。没对上的都看过，是核对脚本认不准（页眉里重复的章名、手打点线的公式被当成目录行、标题和目录在同一页），不是目录错。看了 JUFE 第 13 页：三个公式（Word 公式和 AxMath 对象）居中、编号靠右。

## 未完成与已知问题

- 读和找的老问题（v0.2，公开样本揭出来的，不是这两期的代码）：`real_files` 在 `local/public/` 的两份上不过——中国科学院大学模板文本框里的段落 `word_read` 编第 45 段、`word_find` 报第 44 段；南开的查询「-MM—YYYY-MM」（从半个词开头、带破折号）找不到。真实论文副本照旧全过。Phase 7 全量核对时先修。
- 编号公式不认的写法：编号在下一段（隐藏段落标记，华中科大、北科大、重庆交通都有）、表格排的、手打点线的（南开）、两个公式中间有字的。这几种原样不动，报告里只说找到了几段。
- 目录：一份文档里有几个正文目录只更新第一个；简单域（fldSimple）的目录、中间夹表格或分节符的目录不更新（报告里说，核对里「目录」几项不符合）。带自动编号的标题，目录里的编号要 Word 更新域后才有。
- 四线表的合计线 0.75 磅（和栏目线一样），规范里不能改；脚注的接续分隔线不动。
- JUFE 模板页眉的「Error! Use the Home tab…」是它自己的页眉域 `STYLEREF "标题 1"`（中文样式名，英文 Word 认不出），排版前后页眉部件逐字节一样，不是排版造成的。
- 照旧：`word_style` 改方向时不旋转页边距；全文字数和 Word 差几个字。

## 等你

- **看一眼、说「进入下一期」**开 Phase 7（收尾：真实副本全量核对含公开样本、修上面两处读和找的老问题、CHANGELOG、文档、打 tag `v0.4.0`）。
- **可选**：在 Word 里看 `local/runs/v0.4.0/extras/cqu-v04-draft.docx`（完整稿生成的目录）、`cqu-v04-final.docx`（终稿更新的目录、表注），打开时 Word 会问一次「更新域」，点「是」；`public-jufe_master.docx` 看公式编号和四线表。用户验收清单在 `ROADMAP.md`。
- **push**（被用的先推；之前几轮没推的一起）：

  ```bash
  cd ~/Documents/GitHub/personal-engine-studio/engine-word && git push origin main --tags
  ```

## 下一轮

Phase 7「收尾」：`real_files` 加上公开样本后先修 `word_find` 那两处（文本框段落的编号、半个词开头的查询），再全量跑一遍（读、写回、润色、排版对照、`real_extras`、Word），写 `CHANGELOG.md`（新字段、新模块、App 升级要改什么）、README、`docs/toolkit.md`，打 tag `v0.4.0`、`clean.sh --release`。
