# HANDOFF

更新：2026-11-30 · v0.3.0 Phase 3、4、5 做完 · 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10；站主说 Phase 3、4、5 一起做）

> 2026-11-30：先做完引擎、再接 App（`decisions/0005`，总仓库 `0016`）。v0.3 的范围见 `decisions/0006`，润色写回的规矩见 `decisions/0008`。

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App（Pith、Pomelo、Peck；直接、间接用到和正在接的都算），动之前必读 App 的 `CLAUDE.md`、照它的规矩做；App 没在做新版时改钉、改接口算补丁号，照 App 的规矩装正式版。改已有接口不用再先问，同一轮把用到它的引擎和 App 都改好（在 App 的会话里改照旧先问）。所有引用统一钉最新 tag，用法的差别写进文档。v1.0.0 只是完全体的标志，不冻结。

## 现在在哪

v0.2.0 已发（tag `v0.2.0`，已推）。**v0.3.0「生成与润色」**做到 Phase 5（Phase 表见 `ROADMAP.md`），等站主说「进入下一期」开 Phase 6 收尾。版本号是 0.3.0，还没打 tag。

| Phase | commit | 一句话 |
| --- | --- | --- |
| 1 对照和稳定编号 | `bca475b` | 钉 engine-core `v0.5.0`；读和找的每段带 `key`；旧代码的对照存进 `tests/fixtures/baseline/v0.3/`；润色样本 |
| 2 中性文档和写出 | `bd9167a` | `neutral`、`create`：中性文档写成 .docx（素净、App 交的样子、模板），写出前读回核对；借 Word 核对 |
| 3 三处换过来和 `word_create` | `257bd08` | `neutral::from_markdown`；Pith 报告、见字如面的转换函数；和旧代码比，差别写进 `DIFF.md`；`word_create` |
| 4 润色写回：正文和表格 | `ebda32b` | `edit::apply`；Pomelo 的 16 个用例逐字节一样；不行的那几处不改、别的照改 |
| 5 引文、脚注、页眉页脚，`word_edit` | 这一轮的最后一笔 | 段内的域、引文控件只锁里面的字；脚注尾注、页眉页脚能改；`word_edit` |

### 站主这一轮定的（提问功能，`decisions/0008`）

- 一批改动里有几处不行时：**其余照改，列出没改的**；一处都没改成才报错、不交文件。
- 表格格子、脚注尾注、页眉页脚：**只改字和粗斜下划线**（不加段、不删段、不改标题列表，空文字是把字删光）。
- 带引文的段：**在说明里列出不能动的那几处**（「引文不能改：（Campbell 等，1954）、……」），正文写法不变。

### Phase 3：三处换过来和 `word_create`

- **`neutral::from_markdown(md, &sources)`**（`src/neutral/markdown.rs`，pulldown-cmark `^0.13.6`，和 engine-txt 同一个，登记了 `THIRD_PARTY.md`）：标题 1–6、多层列表、任务框、表格（第一行作表头）、引用、代码、分隔线、粗斜删除线代码、链接（只收 http/https/mailto）、脚注 `[^1]`；软换行、硬换行都是段内换行（和 Pomelo 一样）；图片写成「[图：说明]」；`sources` 不空时文末加「出处」一节。
- **转换函数**（`tests/convert/mod.rs`，接入时 App 照抄）：`from_pith_report`（Pith `render::Doc` 的 JSON）、`from_article`（见字如面的块、主题、选项）。
- **和旧代码比**（`tests/create_baseline.rs`）：12 份旧生成的输入走引擎，纯文字抹掉 `DIFF.md` 前三条后逐字一样；标题、表格、图、文档内跳转逐个一样，列表、外部链接除了写明的差别也一样。差别 8 条在 `tests/fixtures/baseline/v0.3/DIFF.md`（表格后的空段、真链接、真列表编号、目录 1–3 级、页眉一行字……）。
- **`word_create`**（`tools/word_create.json`）：`markdown`（+`sources`）或 `doc`、`title`、`look`、`template`、`name`；图片 `src` 是文件路径，经 `Ctx.files` 读；新文件作附件（engine-core 的 `Attachment`），命令行 `--out <目录>` 写出；文件名默认用标题，没有用第一个标题段。
- **借 Word**：12 份都打得开、导得出 PDF（`local/runs/v0.3.0/word-check/`）。为了不让站主再点授权，`tests/word_app.rs` 把要核对的文件轮流放进已经授权过的五个路径（`SLOTS`），PDF 另存一份。

### Phase 4：润色写回（正文和表格）

- **`edit::apply(&doc, &edits) -> Edited { bytes, changed, rejected, parts }`**（`src/edit.rs`）：照 Pomelo `edit_docx` 的字差映射（没改的字留在原 run、插入的字跟旁边的格式、粗斜下划线变了才拆 run；`# ` / `- ` / `1. ` 改标题列表，样式和编号从文档自己的取；空行加段、空文字删段）。
- **写法**：roxmltree 定位（「读」用的解析器，编号和字一一对得上）、按字节替换，没改的字节原样（`decisions/0008` 写了为什么不用 `XmlDoc`）。
- **写出前核对**：读回来逐段比（改的、加的、删的、没动的），没点名的部件逐字节比，改了的部件用 `verify::story_of` 比域代码、书签、超链接、图片、修订、公式和结构个数。不过报 `verify_failed`。
- `Error` 加了 `ParaMismatch`、`NotEditable`；`read::HeaderKind` 能反序列化。
- 修了 Pomelo 的两处：改标题时丢分节符；段末带换行的段一改就碰到换行。

### Phase 5：引文、脚注、页眉页脚、`word_edit`

- **「读」**：只有目录、参考文献表、页码三种域和跨段的域整段不能改；段内的引文、交叉引用、题注编号、超链接、日期、插件的域，和段里的内容控件（Pith 的引文控件），列在 `Para.locked`（`kind`、`text`），说明里写「引文不能改：……」。段落整个在内容控件里的照旧整段不能改。
- **`edit`**：这几处里面的字不动，碰到的那一处不改（「改到了引文「（张三，2020）」」），前后新写的字放在外面；有它们的段不能整段删。脚注尾注用 `note`（第几条）或 `id`，页眉页脚用 `section` + `kind`。`Edit::for_para(&Para, text)` 照「读」给的一段拼（App 接线用）。`Changed`、`Rejected` 带 `edit`（第几处改动），按先后排。
- **`word_edit`**（`tools/word_edit.json`）：`file`、`edits`、`name`；交回附件和报告；一处都没改成时报错（`para_mismatch` / `not_editable` / `bad_range`，`message` 列出每一处）。只收 .docx（.docm 等交回同一种）。
- `word_read` 的说明、`docs/toolkit.md`、设计稿 §4 §5、README 跟着改了。

## 测试

- `./scripts/check.sh`：**通过**。默认配置 48 个测试、`samples` 配置 103 个，忽略的是真实副本和借 Word 的；clippy 跑默认、`samples`、Linux + `samples`。
- Pomelo 的润色用例（`tests/edit_baseline.rs`）：**16 个改成的逐字节一样**；5 个拒绝的照旧拒绝、原因一样（合并格子那个按「其余照改」别的格子改了）；4 个按 Pomelo「项」才有的写不出来（整表改成字、删表、加行、整格改好几段），列在测试里。
- 真实副本 v0.2 那套：**通过**，53 份里 0 份不过（32 份 .docx）。

  ```bash
  ENGINE_WORD_REAL=local cargo test --release --test real -- --ignored --nocapture
  ```

- 真实副本的润色（正文、脚注尾注、页眉页脚）：**通过**，32 份 .docx 每段原样写回 15,609 段逐字节一样，随机改 738 段只变了这几段。

  ```bash
  ENGINE_WORD_REAL=local cargo test --release --features samples --test edit -- --ignored --nocapture
  ```

- 借 Word：**通过**。Phase 3 换过来的 12 份、改过的润色样本、两份随机改过的真实论文、引文旁加了字的那份（下一条），都打得开、导得出 PDF（`local/runs/v0.3.0/word-check/`），没弹授权。Phase 2 那 5 份的测试没重跑（这一轮没动 `create`）。

  ```bash
  ENGINE_WORD_REAL=local cargo test --features samples --test word_app -- --ignored --nocapture
  ```

- Zotero 核对用的副本：`毕业论文_终稿.docx` 里 30 段带引文的段（v0.2 时整段不能改的那 30 段）都在引文后加了「（改）」，63 个 Zotero 域的原文一字节不差：`local/runs/v0.3.0/zotero-check/毕业论文_终稿-引文旁加了（改）.docx`。

  ```bash
  ENGINE_WORD_REAL=local cargo test --features samples --test edit_citations -- --ignored --nocapture
  ```

## 未完成与已知问题

- **Zotero「Refresh」没在 Word 里点过**：域代码逐字节不变，按理照常；要站主点一次（见「等你」）。
- 一处 = 连着的一串改动：「电话→手机」和「制表符→空格」挨着时一起不改（`decisions/0008`）；模型分开写两处就行。
- 见字如面的列表：只有第二层是编号时编号写成「a.」（按层的格式），原来页面上写的是「1.」（`DIFF.md` 第 4 条）。
- `outline` 的标题树只认正文里的标题，表格、文本框里的不算。
- 批注里的段不能改（v0.5 `word_comment`）；Pages：导出时会短暂开一个 Pages 窗口（`decisions/0003`）。
- `CHANGELOG.md` 还没写 v0.3.0（Phase 6 发版时写）。

## 等你

- **push**（在 `engine-word/` 里）：`main`。tag 等 Phase 6 发版时再打。

  ```bash
  git push origin main
  ```

- **Zotero「Refresh」**（用户验收，不挡开发）：在 Finder 里打开 `engine-word/local/runs/v0.3.0/zotero-check/毕业论文_终稿-引文旁加了（改）.docx`，Word 里点 Zotero 选项卡的「Refresh」。看：引文和参考文献表照常刷新、不报错；引文后面的「（改）」还在。
- 想看样子的话：`local/runs/v0.3.0/word-check/` 里的 PDF（12 份换过来的生成、4 份改过的）。

## 下一轮

站主说「进入下一期」后开 Phase 6「收尾」：

- 真实副本全量核对（已有的两套照跑）：拿几份真实论文的正文（`read` 读出的 Markdown 写法）用 `word_create` 生成新的 .docx，Word 打得开；
- 写 `CHANGELOG.md`（v0.3.0：`create`、`neutral`、`edit`、`word_create`、`word_edit`、`Para.locked`、`fixed` 的变化、`Error` 的新种类、App 升级要改什么）；README、`docs/toolkit.md`、设计稿过一遍；
- `./scripts/check.sh` → 打 tag `v0.3.0` → `./scripts/clean.sh --release --yes`。
