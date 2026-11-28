# engine-word

Peck、Pith、Pomelo 共用的 Word 引擎（Rust 库 + 给 Agent 的工具包 + 命令行）。App 把 .docx 交进来，拿回带编号的正文、找到的位置、生成或改好的新文件；Word 处理只维护这一份，界面、文件权限、业务数据各 App 自己管。

> 现在在做 **v0.2.0「底子与读」**（Phase 1–4 完成）：包和 XML 的底子（读进来不改直接写回，每个部件逐字节一样）、`Document::open`（不是 docx、损坏、加了密码分开报）、`sniff`、按段落编号「读」（带格式标记；脚注、页眉页脚、批注分开列）、结构摘要和独立核对（从 Pith 搬，和它逐字段一样）、.doc / .rtf / .odt / Pages 只读文字（macOS）。find、工具包、命令行在 Phase 5；还没发版，App 不要引用。进度见 `ROADMAP.md`，交接见 `HANDOFF.md`。

## 要做到的

- **读**：段落、样式、表格、脚注、分节，按段落编号给模型，带格式标记；结构摘要。
- **找**：`word_find`，一个词或一句话，交回段落编号、在正文、表格格子还是脚注里、前后文。
- **生成**：一份中性文档（或 Markdown）→ 真样式、真列表、真目录的 .docx。
- **润色写回**：只改不同的字，格式原样，别的逐字节不变；直接改，不写修订。
- **排版**：改样式和页面；按规范排版（分区、页眉页码、三线表、脚注编号）；写出前独立核对。
- **1.0 之前还有**：批注、表格增删行列、图片、公式读成 LaTeX、页图（借 Word 导出 PDF）。
- 旧格式（.doc、Pages）只读文字。

Word 插件和引文留在 Pith。设计见 `docs/design.md`。

## App 怎么引用

钉 tag（发了第一个版本以后）：

```toml
[dependencies]
engine-word = { git = "https://github.com/elenskye/engine-word", tag = "v0.2.0" }
```

## 开发

```bash
./scripts/check.sh
```

样本文档（feature `samples`）写到 `samples/out/`：

```bash
cargo run --example make_samples --features samples
```

在终端里看「读」的结果（命令行在 Phase 5）：

```bash
cargo run --example read -- <文件.docx> [从第几段起] [最多几段]
```

真实副本的批量核对（只在本机，副本和对照放 `local/`，不进 Git；会开 Pages 导出 `local/pages/` 里的文稿）：

```bash
ENGINE_WORD_REAL=local cargo test --release --test real -- --ignored --nocapture
```

规则见 `CLAUDE.md`（Codex 读 `AGENTS.md`，是同一份）。
