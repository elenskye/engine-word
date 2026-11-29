# HANDOFF

更新：2026-11-28 · v0.2.0 Phase 5、6，已发版（tag `v0.2.0`）· 本机 Claude（站主说 Phase 1–6 直接由 Claude 做，不经 Codex）

> 准则（2026-11-29）：不再用云端开发，GUIDE 去掉了云端 Claude 那一方（总仓库 `docs/decisions/0014`），`CLAUDE.md`「二」「四」照新的重新生成。

> 准则（2026-11-28）：「五」的「花钱的规矩」（`decisions/0011`）和「清理」（`./scripts/clean.sh`，`0013`）、「三」的「引擎带的大文件」（`0012`）、「二」末尾的「改用到的引擎」（`0009`）照旧。本引擎没有付费调用、没有大文件；`check.sh` 照规矩把 `ENGINE_LEDGER_DIR` 指到临时目录。

## 现在在哪

**v0.2.0「底子与读」发了**：tag `v0.2.0`，等站主 push。App 可以钉它（`docs/toolkit.md` 是接线说明）。下一版 v0.3.0「生成与润色」，开工前要细化 Phase 表、站主看过。

| Phase | commit | 一句话 |
| --- | --- | --- |
| 1 骨架与样本 | `d3de6eb` | 样本从 Pith 的 fixture 搬来；Pith 对照存好；依赖版本跟 Pith 锁一致（`decisions/0002`） |
| 2 包与 XML 底子 | `a0a9f65` | `package`、`xml`；`Document::open` 分开报不是 docx、损坏、加了密码；`sniff` |
| 3 读和独立核对 | `a73adc9` | 搬 `outline`、`plan`、`verify` 的比对部分；新写 `read` |
| 4 旧格式只读 | `a8a2248` | `legacy`：.doc、.rtf、.odt 借 textutil，Pages 借装着的 Pages 导出（`decisions/0003`） |
| 5 工具包和 find | `9b69aaa` | `word_read`、`word_outline`、`word_find`，命令行 `engine-word`，`find`（`decisions/0004`） |
| 6 收尾 | 这一轮的最后一笔，tag `v0.2.0` | README、`CHANGELOG.md`、ROADMAP、本文件；真实副本全量核对 |

### Phase 5：工具包和 find

- **钉 engine-core `v0.4.1`**（已在 GitHub 上），没用 `[patch]`。
- **三个工具**（`tools/*.json`、`src/tools.rs`、`src/bin/engine-word.rs`），都收 .docx、.doc、.rtf、.odt、Pages（站主定，`decisions/0004`），从 `legacy::open` 进：
  - `word_read`：`from`、`limit`（200）、`max_chars`（2 万，新加的）、`parts`（默认全要）、`view`。正文包在 `<file-text>` 里；`next` 是 `{"from": N}`。脚注、尾注、批注跟着正文走（只列这次读到的正文里引用的），页眉页脚在第一页列。
  - `word_outline`：标题树（带段落编号）、分节（纸张、方向、第几段到第几段）、表格、个数、样式用量。
  - `word_find`：位置是 `WordLoc`（容器 + 段落编号 + `label` + 段内第几个字）；`paras` 只找某几段正文。
- **读的改动**：
  - 分页加 `max_chars`。停在表格中间时读完表格；剩下的太长就停在一行末尾。
  - 读过头报 `bad_range`。
  - `ReadOptions::ALL`、`Para.at`。
  - `Reading::content()` / `rest()`。
  - `read::from_text`：旧格式的文字照同样的编号读。
- **不能改的原因写出是哪种域**：目录、参考文献表、引文、页码、交叉引用、题注编号、超链接、日期、插件。
  - 结果跨段的域，中间的段也算。终稿的「不能改」从 62 段变成 125 段：参考文献表 62 段、引文 30 段、目录 29 段。以前参考文献表中间的 60 条显示能改，但 Zotero 刷新时会被盖掉。
  - 域代码没完的坏域不往下带：Pomelo 的样本里就有一个，这样它后面的段照常能改。
- **`legacy`**：
  - 都收 `&Cancel`，取消就杀掉 textutil、osascript。
  - `Opened` 有 `read`、`find`、`document()`。
- **`Error`**：
  - 加了 `BadRange`、`Cancelled`、`hint()`、`retry()`。
  - `Format` 能序列化、有 `label()`。
  - 根上再导出 `Cancel`。
- **HANDOFF 留下的问题，这轮修了三件**：
  - 正文部件不叫 `word/document.xml` 时，读、结构摘要、找、快照用另拼的包，测过和原样一样（`Document::view`）。
  - 坏了的 .doc、.odt：textutil 把整个文件当纯文字交回，输出里有 NUL 就报 `damaged`，测了截半、清零两种。
  - 加密的 .docx：用 Pages 导出了一份真加了打开密码的合成文稿，放在 `tests/fixtures/locked-by-pages.docx`（13 KB，密码是测试用的）。认出来是 `Encrypted`，打开报 `locked`。
- 文档：`docs/toolkit.md` 定稿，设计稿 §1、§2、§4、§10，`decisions/0004`，`0003` 加了 Pages 的两条经验。

### Phase 6：收尾

- README、`CHANGELOG.md`（v0.2.0：接口、工具清单、App 升级要改什么）、ROADMAP、本文件。
- 真实副本全量核对，结果见下。

## 测试

- `./scripts/check.sh`：**通过**。
  - 默认配置 29 个测试，`samples` 配置 58 个；另有真实副本那 1 个标了 ignore。
  - clippy 跑三种配置：默认、`samples`、Linux + `samples`。
- 真实副本：**通过**，53 份里 0 份不过（32 份 .docx、3 份 .doc、1 份 .pages、1 份 Pages 导出的 .docx，其余跳过）。

  ```bash
  ENGINE_WORD_REAL=local cargo test --release --test real -- --ignored --nocapture
  ```

  - Phase 2–4 的核对照旧都过：写回逐字节；`outline` 等和 Pith 逐字段一样；.doc 和以前 textutil 转的逐字一样。
  - Phase 5 新加：
    - `word_read` 照 `next` 一页页读完：终稿 655 段分 3–4 页，段落不重不漏，分页读的脚注、批注合起来和整份读的一样。
    - 每份随机截 12 个字的句子去 `word_find`：每份 15–20 句，全在原处整句找到。
    - `word_outline` 出得来：终稿标题 28 个。
- 样本上的工具例子（每份清单的 `examples`）全跑过：
  - 整句、按词、简繁、全角；
  - 表格格子、脚注、页眉、批注；
  - 段落范围、删掉的修订和域代码找不到；
  - 分页的 `next`、读过头、不是 Word。

## 未完成与已知问题

- **带引文域的段落标「不能改」**（终稿里 30 段），照 Pomelo。v0.3 做润色时要定：引文域外面的字能不能改。参考文献表、目录的段该一直不能改。写在设计稿 §10。
- Pages：
  - 导出时会短暂开一个 Pages 窗口。
  - 第一次控制 Pages 时，系统弹权限框；接进 App 后这个框归 App 的进程。
  - Pages 弹出的对话框（文稿要密码、读不了）没人关时，之后每次导出都会等到 120 秒超时，关掉就好。这轮试的时候碰到过一次，见 `decisions/0003`。
- `Document::view` 只给读用；v0.3 写文件时要按真实的部件名改。
- `outline` 的标题树只认正文里的标题，表格、文本框里的不算。

## 等你

1. **push**（在 `engine-word/` 里）：`main` 和 tag `v0.2.0`。

   ```bash
   git push origin main --tags
   ```

   engine-core 的 `v0.4.1` 已经在 GitHub 上，不用先推别的。
2. （可选）验收清单里 v0.2.0 那条：在 Word 里打开生成的样本，看会不会弹「修复」；读一份真实论文，看编号和「不能改」标得对不对（`ROADMAP.md`「用户验收清单」）。
3. （可选）有自己的 Pages 文稿、Word 存过的文档想拿来核对，就复制几份到 `local/pages/`、`local/docs/`。

## 下一轮

v0.3.0「生成与润色」：先在 `ROADMAP.md` 细化 Phase 表，站主看过再做。要先定的：

- 中性文档的 `Look` 自带几种；
- 引文所在的段能不能改（上面第一条）；
- 润色从 Pomelo 的字差映射搬到 `XmlDoc` 上。
