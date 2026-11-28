# 工具包接线说明（草案）

> v0.1.0 草案，v0.2.0 Phase 5 定稿。工具清单在 `tools/`，格式见 engine-core 的设计稿；每个工具做什么见 `docs/design.md` §1。

## App 要交什么

engine-word 的工具都在本机跑、不花钱，`Ctx` 里用到的只有：

| `Ctx` | 用来 |
| --- | --- |
| `files` | 读 `file` 参数指的文件；App 在这里管能读哪些路径 |
| `cancel` | 长文档的读、找、排版逐段检查 |
| `progress` | 排版、批量读时报进度 |
| `keys`、`approve`、`prices` | 不用（没有花钱的工具） |

改文件的工具（`word_create`、`word_edit`、`word_style`、`word_format`、`word_comment` 加批注、`word_table`、`word_image`）把新文件的字节放在 `Output.attachments`，带建议的文件名。**引擎从不改原文件**，写回原处还是另存由 App 定。站主定了润色直接改、不给前后对比，所以 App 不用在写回前再弹对比。

读 Pages 文稿借装着的 Pages：第一次用时系统会问要不要允许 App 控制 Pages，由用户点；没装 Pages 报 `app_missing`，没给权限报 `automation_denied`（`decisions/0003`）。.doc、.rtf、.odt 借系统的 textutil，不用权限。App 有本机路径就用 `legacy::text_at`，省一次复制。

## App 能覆盖什么

按工具名覆盖：说明、默认值、上限（只能收紧）、确认方式、关掉。常见的：

- 只给模型读，不给改：关掉 `word_edit`、`word_format` 等改文件的工具。
- 调读的默认段数：`word_read` 的 `limit`。
- 说明的口吻：Pomelo 的柚子、Pith 的排版 Agent 各写各的说明。

## 三家怎么接

| App | 接哪些 | 替换掉的 |
| --- | --- | --- |
| Pith（v0.5） | 排版 Agent：`word_outline`、`word_check`、`word_format`、`word_find`；报告导出：`create::docx`；读正文：`Document::text`；引文：`package`、`xml` 两个低层类型 | docx-engine 的通用部分、`research/docx.rs` |
| Pomelo（v0.7） | 柚子：`word_read`、`word_edit`、`word_create`、`word_find`（以后加 `word_comment`、`word_pages`）；知识库：`Document::text`、`legacy::text`；见字如面：`create::docx` + 自己的 `Look` | `youzi/word.rs`、`modules/articles/docx.rs`、`office.rs` 读 .doc |
| Peck | 先不接（后期） | — |

## 给模型的结果怎么读

- 段落写成「[37] 文字」，表格格子写成「[52]（表格 2 第 3 行第 1 格）文字」，脚注、页眉、批注单独成节。
- 改的时候带 `para` 和 `starts_with`（这一段开头几个字），开头对不上会报 `para_mismatch`，要先重新读。
- 太长读不完时，结果里有 `next`，照它接着读。
