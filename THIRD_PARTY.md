# 第三方依赖

引入依赖时在这里登记一行（`CLAUDE.md`「五」）。标「计划」的是 v0.2.0 要引的，照 Pith docx-engine 现在用的，引入时补上确切版本和许可证。

| 名称 | 版本 | 许可证 | 用途 | 链接 |
| --- | --- | --- | --- | --- |
| `zip` | 计划 | MIT | 读写 .docx 的 OPC 包，没改的部件按原压缩字节复制 | [crate](https://crates.io/crates/zip) |
| `quick-xml` | 计划 | MIT | 可编辑的 XML 树，没改的标签按原字节写回 | [crate](https://crates.io/crates/quick-xml) |
| `roxmltree` | 计划 | MIT OR Apache-2.0 | 独立核对用的另一个解析器 | [crate](https://crates.io/crates/roxmltree) |
| `regex` | 计划 | MIT OR Apache-2.0 | 排版计划里按文字识别段落 | [crate](https://crates.io/crates/regex) |
| `serde`、`serde_json` | 计划 | MIT OR Apache-2.0 | 规范、计划、结构摘要、工具参数 | [crate](https://crates.io/crates/serde) |
| `sha2` | 计划 | MIT OR Apache-2.0 | 核对时比部件的摘要 | [crate](https://crates.io/crates/sha2) |
| `engine-core` | 计划 | UNLICENSED | 工具清单、调用、命令行、find | [repo](https://github.com/elenskye/engine-core) |
