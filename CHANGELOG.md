# CHANGELOG

每个发出去的版本（tag `v<版本>`）：公共接口和工具清单的变化、App 升级要改什么。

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
