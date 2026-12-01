# HANDOFF

更新：2026-12-01 · v0.3.0 发版（Phase 6 收尾）· 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10）

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App（Pith、Pomelo、Peck；直接、间接用到和正在接的都算），动之前必读 App 的 `CLAUDE.md`、照它的规矩做；App 没在做新版时改钉、改接口算补丁号，照 App 的规矩装正式版。改已有接口不用再先问，同一轮把用到它的引擎和 App 都改好（在 App 的会话里改照旧先问）。所有引用统一钉最新 tag，用法的差别写进文档。v1.0.0 只是完全体的标志，不冻结。

## 现在在哪

**v0.3.0「生成与润色」已发**：tag `v0.3.0`（本机打的，等推）。接口和工具清单的变化见 `CHANGELOG.md`，Phase 表见 `ROADMAP.md`。还没有 App 钉 engine-word（v0.6 接 Pith），所以这次发版没有要改钉的。下一版 v0.4.0「排版与样式」。

## 这一轮（Phase 6）

**Zotero「Refresh」卡住：查清了，不是引擎的问题，已在站主的 Mac 上绕过去**

- 现象：Word 里点 Zotero 选项卡的「Refresh」，Zotero 未响应，Word 报「Word could not communicate with Zotero」。
- 原因：Zotero 9.0.3 新加的附件同步「文件变动监视」（`fileChangeWatcher_fsevents.js`）。每次启动后第一次同步，它从上次记下的事件号起，在**主线程**上回放整块盘的文件事件（`FSEventStreamFlushSync`）。这台 Mac 编译动得多，约 10 秒 / 1 亿条，隔几天就要几十秒到几分钟。强退的话新事件号没记下，下次启动又从头回放，所以每次都卡。证据：`/Library/Logs/DiagnosticReports/zotero_2026-12-01-0922*.hang`（主线程卡在 `FSEventStreamFlushSync`，fseventsd 在读历史日志）；同样的回放用一个小程序量过：1 亿条约 9.5 秒，4 亿条约 40 秒。
- 复现：把 Zotero 记下的事件号往回拨 3 亿条、重开 Zotero、点 Refresh：卡约 40 秒，Word 报连不上。原稿不经引擎也一样卡（和文件无关）。
- 绕过（站主定：留着）：Zotero 配置文件夹里加了 `~/Library/Application Support/Zotero/Profiles/d6sg8mbj.default/user.js`，一行：启动时把 `extensions.zotero.sync.storage.watcher.fsEventsEventID` 清空，Zotero 改用以前的全量扫描。同样拨回 3 亿条再试：不卡，Refresh 5.7 秒完成。**撤销**：删掉这个 `user.js`。Zotero 官方修了以后再删。改前的 `prefs.js` 存在会话临时目录（会被清，不用留）。
- 验收结果：引文旁加了「（改）」的那份，Refresh 照常，30 处「（改）」都在。

**Refresh 后参考文献表变成 Aptos**：原稿也一样，是 Zotero 重写参考文献表时套了文档的「Bibliography」样式、那个样式没设字体。站主定：排进 v0.4，排版时把「Bibliography」样式按规范设好（`ROADMAP.md`、设计稿 §6 记了）。

**测试里的漏洞（修了）**：`tests/edit_citations.rs` 取域的正则只认不带属性、格式的 `<w:r>`，真实论文里的域一个都没取到，「Zotero 域逐字节不差」那条在真实副本上是空过的（样本上是真比了）。改成认带属性、格式的 run、域里套域、`fldSimple`、带属性的 `w:sdt`，放进 `tests/fields/mod.rs`，加了自测；真实副本那条现在断言至少取到 64 个 Zotero 域。重跑：65 个域和控件（Zotero 64 个）逐字节不差。

**HANDOFF 留下的问题**

- 见字如面的列表编号：有序列表每层都是「1.」（原来第二层是「a.」），和 App 页面上（HTML）看到的一样（`src/create.rs`；`DIFF.md` 第 4 条、`tests/create.rs`）。
- 「电话→手机」挨着「制表符→空格」一起不改：拆不开（分不清哪个新字顶替了制表符），定了不拆；原因改成「……原样留着，旁边的字照常改」，`word_edit` 的说明也写了，模型照着重写一次就成（`src/edit.rs`、`tools/word_edit.json`、`decisions/0008`、`tests/edit.rs`）。
- `outline` 只认正文里的标题：和 docx-engine 一样，挪到 v0.4 搬 `structure` 时一起看（`ROADMAP.md`）。

**真实副本全量核对加强**

- `tests/edit.rs` 的随机改：每份文件带引文的段、表格格子、脚注尾注、页眉页脚有的话各至少挑一段，按种类数；改了的部件里每个域和内容控件的原文逐字节比。
- 新测试 `word_creates_from_real_files`（`tests/word_app.rs`）：两份真实论文、两份学校规范用「读」读出的 Markdown 交给 `word_create`，读回来标题一个不少、表格个数一样，Word 打得开、导得出 PDF。

**文档**：`CHANGELOG.md` 写了 v0.3.0；`README.md`、`docs/toolkit.md`、`docs/design.md` 去掉 Phase 过程记录、改成发版后的样子（设计稿 §6 加了「Bibliography」样式）；`ROADMAP.md` 的 v0.2、v0.3 表压成一期一行。

改的文件：`src/create.rs`、`src/edit.rs`、`tools/word_edit.json`、`tests/{create,edit,edit_citations,word_app}.rs`、`tests/fields/mod.rs`（新）、`tests/fixtures/baseline/v0.3/DIFF.md`、`CHANGELOG.md`、`README.md`、`ROADMAP.md`、`HANDOFF.md`、`docs/{design,toolkit}.md`、`docs/decisions/0008-polish-write-back.md`。

## 测试

- `./scripts/check.sh`：**通过**（fmt、默认和 `samples` 两种配置的测试、clippy 含 Linux）。
- 真实副本 v0.2 那套：**通过**，53 份（.docx 32 份）0 份不过。

  ```bash
  ENGINE_WORD_REAL=local cargo test --release --test real -- --ignored --nocapture
  ```

- 真实副本的润色：**通过**。32 份每段原样写回 15,609 段逐字节一样；随机改 973 段（带引文的段 121、表格格子 576、页眉页脚 71、别的正文 205），只有这几段变了，域和控件原文不变。脚注尾注 0：真实副本里只有分隔符、没有脚注正文，脚注尾注的润色只在样本上验过。

  ```bash
  ENGINE_WORD_REAL=local cargo test --release --features samples --test edit -- --ignored --nocapture
  ```

- Zotero 核对用的副本：**通过**，带引文的段 30 段全改成，64 个 Zotero 域逐字节不差（`local/runs/v0.3.0/zotero-check/`）。

  ```bash
  ENGINE_WORD_REAL=local cargo test --features samples --test edit_citations -- --ignored --nocapture
  ```

- 借 Word：**通过**，25 份都打得开、导得出 PDF：Phase 2 的 5 份（有序列表改了，重跑）、换过来的 12 份、改过的 4 份（润色样本、两份随机改过的真实论文、引文旁加了字的那份）、真实论文和规范读出的 Markdown 生成的 4 份（两份论文标题 26、24 个，表格各 2 个，读回来一个不少）。

  ```bash
  ENGINE_WORD_REAL=local cargo test --features samples --test word_app -- --ignored --nocapture --test-threads=1
  ```

- Word 里点 Zotero「Refresh」：**照常**（本机 Claude 用 computer use 点的，见上）。

## 未完成与已知问题

- Zotero 9.0.3 的卡顿是 Zotero 自己的 Bug，`user.js` 只是绕过；Zotero 更新后可以删掉它试试。要报给 Zotero 的话站主在 forums.zotero.org 发（附上面的原因和 `.hang` 文件）。
- Word 导出 PDF 偶尔走微软的在线服务，网络不好时弹「Can't export file」，`word_app` 的测试会超时、后面几份跟着失败；点掉对话框、关掉剩下的文档，重跑就好（这一轮遇到一次）。
- 批注里的段不能改（v0.5 `word_comment`）；Pages：导出时会短暂开一个 Pages 窗口（`decisions/0003`）。

## 等你

- **push**（在 `engine-word/` 里，连 tag）：

  ```bash
  git push origin main --tags
  ```

  总仓库 `personal-engine-studio/` 的 `main` 也有一笔（engine-word 的状态）：

  ```bash
  git push origin main
  ```

- **想看样子的话**（用户验收，不挡开发）：`local/runs/v0.3.0/word-check/` 里的 PDF：换过来的 12 份、改过的 4 份（`edited-*`）、真实论文读出的 Markdown 生成的 4 份（`created-from-*`）；`local/word-check/` 里 Phase 2 的 5 份。`clean.sh --release` 会把 `local/runs/v0.3.0/` 挪进废纸篓，要看就从废纸篓里找，或重跑上面的 `word_app` 测试。

## 下一轮

v0.4.0「排版与样式」：先在 `ROADMAP.md` 写 Phase 表给站主看（搬 Pith docx-engine 的 `format`、`structure`、`verify_structure`、`plan`、`spec`、`checks`、`report` 和测试；`word_style`、`word_format`、`word_check`；「Bibliography」样式；`outline` 认不认表格里的标题），站主看过再做。
