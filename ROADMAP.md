# ROADMAP

现在：**v0.4.0「排版与样式」已发**（tag `v0.4.0`，2026-12-01）。**v0.5.0「批注、表格、图片、公式、页图」的计划写好了，等站主看**（下面「v0.5.0」，`docs/decisions/0013`）：Phase 1–8 由 Peck、Codex 实施，Phase 9 本机 Claude 审核收尾。

- **先做完引擎，再接 App**（站主 2026-11-30 定，`docs/decisions/0005`，总仓库 `0016`）：功能都在 v0.3–v0.5 做完，v0.6 接 Pith、v0.7 接 Pomelo；接入时引擎只补接口、修 Bug，不加新功能。
- **分工**：v0.2–v0.4 本机 Claude 直接写；**v0.5.0 由 Peck、Codex 按 Phase 实施、每期自己提交，本机 Claude 最后审核收尾**（`docs/decisions/0013`）。**每期做完就停**：检查通过、commit、写 `HANDOFF.md`，等站主说「进入下一期」（`docs/decisions/0006`）。
- 设计见 `docs/design.md`，范围见 `docs/decisions/0001`，每版接口的变化见 `CHANGELOG.md`。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 计划、设计稿、骨架 | engine-word | 完成（没打 tag） |
| v0.2.0 | **底子与读**：包和 XML 原字节保留；读段落、样式、表格、脚注、分节，按编号给模型；结构摘要；独立核对；`word_find`；.doc 等旧格式只读文字；工具包和命令行 | engine-word | 完成（tag `v0.2.0`） |
| v0.3.0 | **生成与润色**：中性文档 → .docx（Pith 报告、Pomelo 回复、见字如面三处合一）；Markdown → 中性文档；润色写回（只改不同的字，直接改、不写修订；正文、表格、脚注尾注、页眉页脚，引文外的字也能改）；读和找的每段带稳定编号 | engine-word | 完成（tag `v0.3.0`） |
| v0.4.0 | **排版与样式**：Pith 的排版原样搬来（逐字节一样），补目录、公式编号、四线表、表注、脚注分隔线；改样式和页面；只检查的项（全文字数和 Word 一样） | engine-word | 完成（tag `v0.4.0`） |
| v0.5.0 | **批注、表格、图片、公式、页图**（原 v0.6）：批注（读、留、回复、标已解决、删）、表格增删行列和插新表、图片替换插入删、公式读成 LaTeX 和 LaTeX 写成公式、页图（借 Word 导出 PDF，再交 engine-pdf 画；没装 Word 退回第一页缩略图）；补 v0.4 留下的排版问题。做完引擎的功能就齐了 | engine-word | 计划（等站主看） |
| v0.6.0 | **接 Pith**（原 v0.5）：docx-engine 的通用部分换成引擎，排出的文件逐字节对出不变；插件和引文改用引擎的 `package`、`xml`；Pith `CLAUDE.md` 规则 4 改成「润色直接改、不给前后对比」 | Pith 为主，引擎只补接口、修 Bug | 大纲 |
| v0.7.0 | **接 Pomelo**：`youzi/word.rs`、`modules/articles/docx.rs`、`youzi/office.rs` 读 .doc | Pomelo 为主，引擎只补接口、修 Bug | 大纲 |
| v1.0.0 | 完全体：接口和工具清单审一遍，Pith、Pomelo 都钉 `v1.0.0`，全量回归；之后转维护，不冻结（总仓库 `0017`） | 全部 | 大纲 |

- 每一版都是「新增功能」：分 Phase，只在最后一个 Phase 收尾时打 tag。
- **接入放在最后**（`decisions/0005`）：v0.5.0 做完，引擎的功能就齐了；v0.6、v0.7 接入时引擎只为接入补接口、修 Bug，不再加功能，免得 App 接了又要跟着改、改钉。
- App 那边每次接入是它自己的一个版本，程度到时问站主。同一个 App 一次只接一个引擎，撞上了就并进 App 的同一个版本。

## v0.5.0 批注、表格、图片、公式、页图（计划，等站主看）

范围站主 2026-12-02 定（`docs/decisions/0013`）：大纲五样，加批注回复和标已解决、插整张新表、删批注和图片、LaTeX 写成 Word 公式，再补 v0.4 留下的排版问题。工具和接口的草案在 `docs/design.md` §12。**硬规矩**：v0.2–v0.4 的行为不变（对照、真实副本核对照过）；规范没写新字段时排版和 Pith 逐字节一样。

**分工**（只这一版，`0013`）：Phase 1–8 由 Peck 或 Codex 实施，哪一期给谁站主定，同一时间只有一个在做；Phase 9 本机 Claude 审核收尾。

### 实施的 Agent 每期照这个做

1. **开工**：读 `CLAUDE.md`、`HANDOFF.md`、本节和这一期那一行、设计稿 §12 对应的小节、`decisions/0013`。`git status` 应该是干净的（上一期已提交），不干净就停下问站主。跑 `./scripts/clean.sh --start --yes`。
2. **只做这一期**。接口照设计稿的草案；要改草案，在 `HANDOFF.md`「要本机 Claude 核对」写清改了什么、为什么。不改已有的对照（`tests/fixtures/baseline/` 只加不改）、`local/` 下的真实副本、别的仓库（要别的引擎改的写进 `HANDOFF.md`）。加依赖先看 engine-core 有没有，登记 `THIRD_PARTY.md`。
3. **检查**：`./scripts/check.sh` 通过；这一期列的真实副本核对（`ENGINE_WORD_REAL=local …`，命令写进 README）跑过。
4. **要用 Word 的**（`tests/word_app.rs`）：能驱动 Word 就跑；Word 弹「授权访问」时停下请站主点，不绕过；跑不了的写进「要本机 Claude 核对」。
5. **写 `HANDOFF.md`**（只留当前状态）：谁做的（Peck / Codex、用的模型）；做了什么、改了哪些文件；公共接口和工具清单的变化；测试（命令和结果，没跑的写没跑）；没验的；要本机 Claude 核对的；下一期从哪开始。
6. **提交**：`v0.5.0: phase N, <英文概括>`，一行、不署名（`HANDOFF.md` 一起提交）；不打 tag、不 push。然后 `./scripts/clean.sh --round --yes`。
7. **做完就停**，等站主说「进入下一期」。

### Phase 表

| Phase | 做什么 | 做完的样子 |
| --- | --- | --- |
| 1 底子 | 版本号改 0.5.0（`Cargo.toml`、`Cargo.lock`、`src/lib.rs` 的版本测试）。**共用的局部改动** `src/patch.rs`（设计稿 §12.1）：按段落编号和开头定位；段内按字切 run（从 `edit.rs` 抽出来，`edit` 改用它）；加部件、关系、内容类型，删没人用的媒体部件；不重的新 id；一次几处改动按改之前的文档定位、`partial`；`verify_change`。**样本** `src/samples/v05.rs`（feature `samples`，`make_samples` 写出）：批注（老式、带回复的新式线程、已解决、批在表格格子里、跨段）、表格（横并竖并、格子边框的三线表、表格样式的三线表、表头重复、表里套表）、图片（嵌入、浮动、表格里、页眉里、两处共用一个图片部件、链接的外部图）、公式（一组 OMML 片段配期望的 LaTeX，覆盖 §12.2 列的元素；一个 MathType 对象）。**盘点真实副本**：`local/` 里每份的批注（回复、已解决）、表格（合并格）、图片（嵌入 / 浮动、格式）、公式（OMML、OLE）各几个，写进 `local/runs/v0.5.0/survey.md`，挑出后几期验收用的文件，摘要进 `HANDOFF.md` | `check.sh` 过；`edit` 的测试、v0.3 润色对照照过（抽共用代码没改行为）；`patch` 的单元测试：加部件和关系、id 不重、切 run、越界的改动查得出；样本在 `word_read` 里读得对；盘点表 |
| 2 公式读成 LaTeX | `src/math/`：树、符号表、OMML → 树、树 → LaTeX（§12.2）；`word_math` 只读（`tools/word_math.json` 这一期只放读的参数）；`word_read` 段说明带 LaTeX；OLE 公式列出来 | 合成样本每个公式和期望的 LaTeX 一样；真实副本和公开样本里每个公式都读得出、不崩，`unsure` 列出来（`HANDOFF.md` 写个数和几个例子）；`word_edit` 的测试照过 |
| 3 LaTeX 写成公式 | LaTeX → 树（`bad_latex` 指出位置）、树 → OMML；`word_math` 加 `ops`：`insert`（独立 / 行内 / 带编号）、`replace`、`delete`；写进去的读回比对 | 论文常见写法的 LaTeX 用例至少 60 个（分数、根号、上下标、求和积分带限、矩阵、`cases`、`aligned`、括号伸缩、重音、字体）写进去再读出一样；**往返**：真实副本和公开样本里读得准的公式「读 → 写 → 再读」一样；带编号的独立公式和 v0.4 编号公式的排法一样（`verify_extras` 认得出）；不认的命令报 `bad_latex` |
| 4 批注 | `src/comments.rs`、`word_comment`：列出、加、回复、标已解决、删（§12.3）；缺的部件新建；`word_read` 的批注带回复和已解决 | 合成样本上每种操作各一组（老式批注上回复、标解决会补齐部件）；有批注的真实副本每份加三条、回复一条、标解决一条、删一条：读回来批在对的字上，正文一字不差，别的部件逐字节一样 |
| 5 表格 | `src/table_edit.rs`、`word_table`：增删行列、插整张新表（§12.4） | 样本上每种操作 × 三线表（两种写法）/ 全框线 / 合并格（切开的拒绝）；真实副本每份挑两张表各加一行一列、删一行，再插一张新表，读回对、核对过；`word_check` 的图表编号照数 |
| 6 图片 | `src/images.rs`、`word_image`：列出、替换、插入、删（§12.5）；PNG、JPEG、GIF 读文件头 | 样本上每种图（嵌入、浮动、表格里、页眉里、共用部件）换和删；插入带图题；有图的真实副本每份换一张、插一张、删一张，读回对、核对过；没人用的旧图片部件删了，还在用的留着 |
| 7 页图 | feature `pages`：依赖 engine-pdf（钉 `v1.0.3`，到时有新版就钉最新）；`check.sh` 加 `--features pages` 的配置，非 Mac 照样编得过（`CLAUDE.md`「六」的依赖、检查两条跟着改）；`src/pages.rs`、`word_pages`（§12.6）：槽位、锁、对话框、时限和取消、缓存、快速查看的退路；导出是 trait，测试用假的 | 假导出的测试过；真 Word（`word_app` 加一组）：样本和三份真实副本出页图，第一次每个槽位弹一次「授权访问」（站主点），之后不再弹；带「打开时更新域」的排好的文件不卡；缓存命中时不借 Word；快速查看的退路试过 |
| 8 v0.4 留下的排版问题 | §12.7：编号公式的另两种写法；几个正文目录、简单域的目录、夹分节符的目录；目录条目写上自动编号（`numbering.rs` 从 `wordcount.rs` 抽出）；四线表合计线粗细、脚注接续分隔线；摘要字数可选 Word 的算法。取舍记进 `decisions/` | `format_baseline`、`real_format` 照过（逐字节）；`real_word_count` 照过（抽 `numbering.rs` 没改字数）；南开（手打点线）和「两个公式中间有字」的样本认出来、排好；带两个目录、简单域目录的样本更新对；逐项改坏，核对查得出 |
| 9 审核和收尾（本机 Claude） | 逐期看 diff（接口和草案对不对、核对是不是独立、测试是不是真测了），要改的直接改、另加提交；`HANDOFF.md`「要本机 Claude 核对」逐条做；Word 里看（`word_app` 加 v0.5 一组：批注和回复成串、已解决、表格、图片、公式、页图和 Word 里看到的一样、目录条目的编号和 Word 更新域后一样）；真实副本全量核对（v0.2–v0.4 的照旧全过，v0.5 五个工具各跑一遍）；README、`CHANGELOG.md`（接口、工具清单、规范新字段、App 升级要改什么：开 `pages` 要和 engine-pdf 钉同一个 tag）、`docs/toolkit.md`、设计稿 §12 并进正文、`HANDOFF.md` | `check.sh` 过；真实副本全部通过；打 tag `v0.5.0`，`clean.sh --release`；总仓库 `ROADMAP.md` 更新 |

- **先后**：1 最先（后面都用它）；3 在 2 后面；4–8 互不依赖，次序可以换（站主说了算）。
- **这一版不做**：写成 Word 修订、给前后对比（定了不做）；页眉页脚、文本框、脚注里的批注和表格；新插浮动图；SVG、TIFF 这类图（App 先转）；读 MathType 公式；挪段落、算页码（交给 Word）；夹表格的目录（样本里没有的话）。
- **v0.6 接 Pith 时 Pith 那边跟着改的**（App 的活）：Agent 工具接上五个新工具；页图开 `pages`、engine-pdf 钉同一个 tag；摘要字数用哪种算法。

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

- **v0.6.0 接 Pith**（在 Pith 仓库，照 Pith 的规矩）：排版 Agent、报告导出、正文读取、知识库读 Word（用每段的 `key`）换成引擎；docx-engine 只留引文、宏、模板；改 Pith 规则 4；排版 Agent 的提炼和计划页学会 v0.4 新补的五样。引擎只补接入要的接口、修 Bug。
- **v0.7.0 接 Pomelo**（在 Pomelo 仓库）：柚子的 Word 工具、见字如面导出、知识库读 .doc 换成引擎；Seeker 的简历模板填空接入时定。引擎同上。
- **v1.0.0**：接口和工具清单审一遍；Pith、Pomelo 都钉 `v1.0.0`，全量回归；之后转维护，不冻结。

## 用户验收清单

要站主亲自看、亲自做的，不挡开发：

- [ ] v0.2.0：生成的样本（`cargo run --example make_samples --features samples`，在 `samples/out/`）在 Word 里打开，不弹「修复」；读一份真实论文副本（`cargo run --example read -- <文件.docx>`，或 `cargo run --bin engine-word -- call word_read '{"file":"<文件>"}'`），编号和格式标记读起来对，「不能改」标得合理（参考文献表、引文、目录）；`word_find` 找几句论文里的话，位置对。
- [ ] v0.3.0：在 Word 里看生成的样子：`local/word-check/` 里 Phase 2 的 5 份（素净、App 交的样子、模板），`local/runs/v0.3.0/word-check/` 里 Phase 3 换过来的 12 份、改过的 4 份（`edited-*.pdf`）和用真实论文读出的 Markdown 生成的 4 份（`created-from-*.pdf`）。~~带引文的段改完以后 Zotero「Refresh」照常~~（2026-12-01 本机 Claude 在 Word 里点过：照常，30 处「（改）」都在；之前卡住是 Zotero 9.0.3 自己的问题，见 `HANDOFF.md`）。
- [ ] v0.4.0：先排一遍（`ENGINE_WORD_REAL=local cargo test --release --features samples --test real real_extras -- --ignored`，写到 `local/runs/v0.4.0/extras/`；发版清理把上一次排的挪进了废纸篓），再在 Word 里打开（Word 问「更新域」点「是」）：`cqu-v04-draft.docx`、`cqu-v04-final.docx` 看页眉页码、三线表、标题、目录、表注、脚注分隔线；`public-jufe_master.docx` 看公式编号和四线表；`public-hust_master_thesis.docx`、`public-cqjtu_bachelor.docx` 看编号在下一段、表格排的公式。`word_check` 的全文字数和 Word「字数统计」对一份。
- [ ] v0.5.0：在 Word 里看新留的批注、回复和已解决，插的表格、图片、公式；页图和 Word 里看到的一样（要看的文件收尾时列在这里）。
- [ ] v0.6.0：Pith 里排版 Agent 排同一份论文，结果和以前一样；Word 插件、引文照常。
- [ ] v0.7.0：柚子读、改、生成 Word 照常；见字如面导出的 Word 和以前一样。
