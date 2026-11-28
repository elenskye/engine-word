# HANDOFF

更新：2026-11-28 · v0.2.0 Phase 3、4 · 本机 Claude（站主说 Phase 1–4 直接由 Claude 做，不经 Codex）

> 准则更新（2026-11-28）：「五」加了「花钱的规矩」（一次超过 $0.5 或算不出、这个服务 24 小时合计超过 $5 才问站主，按服务分开，引擎算、引擎记共用账本，总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`：开工、每轮 commit 之后、发版打 tag 之后三档，中间产物放 `local/runs/v<版本>/`、`local/tmp/`，`0013`）；「三」加了「引擎带的大文件」（App 用 `cp -c` 放一份 APFS 克隆，`0012`）。共用的代码是 engine-core v0.4.0 的 `spend` 和 `engine-clean`。本引擎：加了 `scripts/clean.sh` 和开工钩子（2026-11-28，在总仓库的会话里做的）；还没接 engine-core（Phase 5 接时直接钉 v0.4.1）。`local/baseline/` 每次覆盖，留在原处。本引擎没有付费调用、没有大文件。11-27 的「改用到的引擎」（「二」末尾，`0009`）照旧。

## 现在在哪

v0.2.0「底子与读」做完了 Phase 1–4。下一步是 Phase 5「工具包和 find」，engine-core 已经打了 v0.2.0 tag（还有 v0.2.1）。还没发版（Phase 6 才打 tag），App 不要引用。

| Phase | commit | 一句话 |
| --- | --- | --- |
| 1 骨架与样本 | `d3de6eb` | 样本从 Pith 的 fixture 搬来；Pith 对照存好；依赖版本跟 Pith 锁一致（`decisions/0002`） |
| 2 包与 XML 底子 | `a0a9f65` | `package`、`xml`；`Document::open` 分开报不是 docx、损坏、加了密码；`sniff` |
| 3 读和独立核对 | `a73adc9` | 搬 `outline`、`plan`、`verify` 的比对部分；新写 `read`（按段落编号读给模型） |
| 4 旧格式只读 | 这一轮的第二笔 | `legacy`：.doc、.rtf、.odt 借 textutil，Pages 借装着的 Pages 导出（`decisions/0003`） |

### Phase 3：读和独立核对

- **搬来的**（照 Pith 原样，JSON 字段不改）：
  - `src/outline.rs`：`read`、`preview`、`doc_text`、`snippet`。
  - `src/plan.rs`：`preview` 要用，提前从 v0.4 搬来，错误改报 `BadSpec`。
  - `src/verify.rs`：只搬了 `snapshot`、`story_of`、`compare`、`may_change`。核对规范是否生效（`check_spec` 等）要 `spec`，跟排版一起在 v0.4 搬。
- **对照**：`tools/pith-baseline` 加了一项 `preview`，用 Pith `tests/outline.rs` 里那份计划跑；样本和真实副本的对照都重新生成了，别的字段没变。
- **新写的** `src/read.rs`：
  - 编号、纯文字和 `outline` 一样，表格、文本框里的段落也编号。
  - 格式标记、不能改的原因照 Pomelo，多加了几种（内容控件、公式、修订、嵌套表格）。
  - 表格整块列出，每格的段落各有编号。
  - 脚注、尾注、页眉页脚、批注各自编号，单独列。
  - 能分段读，`Reading::to_text()` 是给模型的写法。
  - 细节写进了设计稿 §4。
- `Document` 上加了 `outline()`、`text()`、`read()`、`snapshot()`。
- `examples/read.rs`：在终端里看读的结果（命令行要到 Phase 5）。
- 依赖：`serde`、`serde_json`、`sha2`、`regex` 进了正式依赖，版本照 Pith 锁。用了 let 链，`rust-version` 改成 1.88。

### Phase 4：旧格式只读

- `src/legacy.rs` 有四个接口：`text`、`text_at`、`pages_to_docx`、`pages_to_docx_at`。
  - .docx 走本引擎。
  - .doc、.rtf、.odt 走 `/usr/bin/textutil`，时限 60 秒。
  - Pages 走 AppleScript 导出成 .docx，时限 120 秒。打开的是临时副本，导完关掉；Pages 原来没开就退出。
  - 非 macOS 上除 .docx 以外都报 `Unsupported`。
- 新的错误种类：`app_missing`、`automation_denied`、`timeout`、`file`（`office_missing` 并进了 `app_missing`），写进了设计稿 §1。
- `check.sh` 加了一步：装了 `aarch64-unknown-linux-gnu` 的话，跑一遍 Linux 的 clippy。

## 测试

- `./scripts/check.sh`：**通过**。默认配置 23 个测试、`samples` 配置 43 个，clippy 跑三种配置（默认、`samples`、Linux + `samples`）。
- 真实副本：**通过**，53 份文件里 0 份不过（32 份 .docx、3 份 .doc、1 份 .pages，其余跳过）。

  ```bash
  ENGINE_WORD_REAL=local cargo test --release --test real -- --ignored --nocapture
  ```

  - 32 份 .docx：Phase 2 的写回核对照旧通过。`outline`、`doc_text`、`snapshot`、计划预览和 Pith 的对照逐字段一样。「读」的编号、纯文字、样式名和 `outline` 一样。脚注、页眉页脚、批注都读得出。
    - 例：终稿 655 段，其中 62 段不能改，大多是 Zotero 引文和目录的域。
  - 3 份 .doc 读出来，和 Pith 以前用 textutil 转的 `req/*.txt` 逐字一样。
  - `local/pages/synthetic.pages`（我用 Pages 生成的合成文稿）导出成 .docx 后读出 3 段。
- Pomelo `read_docx` 的 3 个测试样本（`sample_docx`、`styled_docx`、表格那个）读出来，按 Pomelo 的「项」拼回去，和 Pomelo 测试里写的逐字一样。

## 未完成与已知问题

- Phase 5、6 没做。
- **带域的段落标「不能改」**：照 Pomelo 的规则。真实论文里 Zotero 引文是域，终稿 655 段里有 58 段带域。v0.3 做润色时要定：域外的字能不能改。已写进设计稿 §10。
- textutil 读坏了的 .doc 不报错，交回乱字，认不出来。坏了的 RTF 能认出来。
- Pages 导出时会开一个文稿窗口，导完就关。文稿要密码、或 Pages 弹了别的对话框时，120 秒后报 `timeout`，那个对话框要用户去关。
- Pages 第一次被控制时，系统会问一次权限，这台 Mac 上站主已经点过了。接进 App 以后，这个框归 App 的进程，第一次用时还要用户点一次。
- `outline` 照 Pith 只认 `word/document.xml`。正文部件不叫这个名字的文件（极少见）能打开，但读、结构摘要会报缺部件。
- 带加密的 .docx 仍只拿拼出来的复合文档测过。

## 等你

1. **push**：`elenskye/engine-word` 的 `main` 现在有 6 笔 commit（`b2be4fe`、`d3de6eb`、`a0a9f65`、`26053d7`、`a73adc9`、这一轮的 Phase 4）。
2. **Phase 5 要钉 engine-core 的 tag**：engine-core 的 v0.2.0（或 v0.2.1）要先推上 GitHub。没推之前，照「改用到的引擎」用 `[patch]` 指本机路径开发，发版前改回钉 tag。
3. （可选）有自己的 Pages 文稿、Word 存过的文档想拿来核对，就复制几份到 `local/pages/`、`local/docs/`。.docx 的对照用 `tools/pith-baseline real local/docs local/baseline/docs` 生成。

## 下一轮

Phase 5「工具包和 find」：

- 钉 engine-core 的 tag，读它的 `docs/design.md` §1–§3 和 v0.2.0 的接口。
- 写 `tools/word_read.json`、`word_outline.json`、`word_find.json`，`Toolkit` 实现，`src/bin/engine-word.rs` 命令行。
- `word_find` 的单元是 `read` 的段落：纯文字、位置用 `Container` + 段落编号 + 段内字数，交给 engine-core 的 `Finder`。
- `docs/toolkit.md` 定稿。
- `word_read` 的 `file` 是 .doc / Pages 时走 `legacy`：要不要支持、怎么写结果，在清单里定。
