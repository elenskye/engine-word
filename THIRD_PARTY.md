# 第三方依赖

引入依赖时在这里登记一行（`CLAUDE.md`「五」）。版本照 Pith docx-engine 的 `Cargo.lock` 锁（`docs/decisions/0002`）。Phase 3 起用了 let 链，`rust-version` 是 1.88。engine-core 自己带的依赖（`tempfile`、`unicode-normalization`、`unicode-general-category`、`unicode-script`、`zeroize`）登记在它的 `THIRD_PARTY.md`。

| 名称 | 版本 | 许可证 | 用途 | 链接 |
| --- | --- | --- | --- | --- |
| `zip` | ^9.4.1（锁 9.4.1，只开 `deflate`） | MIT | 读写 .docx 的 OPC 包，没改的部件按原压缩字节复制 | [crate](https://crates.io/crates/zip) |
| `quick-xml` | ^0.42.0 | MIT | 可编辑的 XML 树，没改的标签按原字节写回 | [crate](https://crates.io/crates/quick-xml) |
| `roxmltree` | ^0.21.2 | MIT OR Apache-2.0 | 读关系部件、结构摘要、「读」；独立核对用的另一个解析器 | [crate](https://crates.io/crates/roxmltree) |
| `serde_json` | ^1.0.154 | MIT OR Apache-2.0 | 排版计划的 JSON；测试读对照 | [crate](https://crates.io/crates/serde_json) |
| `sha2` | ^0.11.1 | MIT OR Apache-2.0 | 核对时比部件的摘要 | [crate](https://crates.io/crates/sha2) |
| `serde` | ^1.0.229 | MIT OR Apache-2.0 | 结构摘要、读的结果、计划 | [crate](https://crates.io/crates/serde) |
| `regex` | ^1.13.1 | MIT OR Apache-2.0 | 排版计划里按文字识别段落（`plan`，Phase 3 跟着 `outline::preview` 先搬了） | [crate](https://crates.io/crates/regex) |
| `pulldown-cmark` | ^0.13.6（不开默认 feature；和 engine-txt 同一个） | MIT | `neutral::from_markdown`：Markdown → 中性文档（v0.3） | [crate](https://crates.io/crates/pulldown-cmark) |
| `engine-core` | tag `v0.5.0`（git 依赖） | UNLICENSED | 工具清单、调用、命令行、find、取消（`Cancel`）、段落的稳定编号（`stable_id`，v0.3 起） | [repo](https://github.com/elenskye/engine-core) |

`tools/pith-baseline`、`tools/old-baseline`（生成对照的一次性工具，不进本引擎的构建）另外依赖本机的 Pith docx-engine、research-engine（路径依赖，只读）；`old-baseline` 里原样复制了 Pith、Pomelo 的几份旧代码（见它的 `Cargo.toml`），还用 `quick-xml`、`zip`、`serde`，版本同上。
