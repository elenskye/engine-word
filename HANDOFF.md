# HANDOFF

更新：2026-11-27 · v0.2.0 Phase 1、2 · 本机 Claude（站主说这两期直接由 Claude 做，不经 Codex）

> 准则更新（2026-11-27）：`CLAUDE.md`「二」末尾加了「改用到的引擎」（总仓库 `docs/decisions/0009`）。用到别的引擎就能直接改它、照它的规矩提交和打 tag，动之前读它的 `CLAUDE.md`；改它已有的接口先问站主。

## 现在在哪

v0.2.0「底子与读」做完了 Phase 1（骨架与样本）、Phase 2（包与 XML 底子）。下一步是 Phase 3「读和独立核对」。还没发版（只在 Phase 6 打 tag），App 不要引用。

### Phase 1：骨架与样本（commit `d3de6eb`）

- **对照**：`tools/pith-baseline` 是一个单独的 Cargo 项目，路径依赖本机的 Pith docx-engine（c723c11，只读），不进本引擎的构建。它对 3 份样本和 31 份真实 .docx 各存一份对照：整份文件和各部件的 SHA-256、读进来直接写回的 SHA-256、`outline` 的 JSON、`doc_text`、`verify::snapshot`、写回前后 `compare` 的结果。
  - 样本的对照在 `tests/fixtures/baseline/`（进 Git）。
  - 真实副本的对照在 `local/baseline/real-thesis/`（不进 Git）。
  - 怎么重做见 `docs/decisions/0002`。
- **依赖**：只引了用到的几个：`zip`、`quick-xml`、`roxmltree`，测试里用 `serde_json`、`sha2`。`regex`、`serde` 到 Phase 3 和 v0.4 用到时再引。版本和压缩后端锁成和 Pith 的 `Cargo.lock` 一样（`decisions/0002`：改过的部件要重新压缩，版本一变，压出来的字节就变）。`THIRD_PARTY.md` 已登记。
- **样本**：Pith 的 `fixture` 搬成 `src/samples.rs`，在 feature `samples` 下：函数名不变，加了 `all()` 和 `THESIS_SPEC`。合成规范放在 `samples/spec/thesis-sample.json`。`examples/make_samples` 写到 `samples/out/`。
- `check.sh` 改成默认和 `samples` 两种配置各跑一遍测试和 clippy。`.gitignore` 改成忽略所有 `target/`（工具也有自己的 `target/`）。
- 版本号改成 0.2.0（`Cargo.toml`、`Cargo.lock`、版本测试）。

### Phase 2：包与 XML 底子（这一轮的第二笔 commit）

- `src/package.rs`、`src/xml.rs` 照 Pith 原样搬来，名字和字段都不改（Pith 接入时只换路径），错误改用本引擎的 `Error`。
- `src/error.rs`：
  - `Error` 的几种：`NotDocx { found }`、`Damaged { part, detail }`、`Locked`、`Missing`、`Unsupported`、`Internal`。
  - `kind()` 和工具清单的错误种类同名。
  - `Display` 是一句中文，不带文件路径；解析器的原话放在 `detail()`。
  - `Format` 是认出来的格式。
- `src/document.rs`：`Document::open` 和 `sniff`。
  - 认得出 .doc、RTF、.odt、Pages、加了密码的、别的压缩包。
  - .docm、.dotx、.dotm 也能开。
  - 正文部件按 `_rels/.rels` 找，找到后整份解析一遍。
  - Strict Open XML 报 `unsupported`。
  - 写进了设计稿 §1、§2。
- 测试：
  - `tests/open.rs`：10 个，用代码拼的各种坏文件和别的格式。
  - `tests/package.rs`：5 个，测 XML 原样写回、只重写改了的标签、没改的部件保留原压缩字节。
  - `tests/samples.rs`：3 个，测样本和 Pith 逐字节一样。
  - `tests/real.rs`：真实副本的批量核对，`#[ignore]`。

## 测试

- `./scripts/check.sh`：**通过**。它跑 `cargo fmt --check`，默认和 `samples` 两种配置的 `cargo test`、`cargo clippy --all-targets -D warnings`。默认配置 11 个测试，`samples` 配置 19 个。
- 真实副本：**通过**（51 份文件：31 份 .docx、3 份 .doc，其余是 md、json、txt，跳过）。

  ```bash
  ENGINE_WORD_REAL=local cargo test --release --test real -- --ignored --nocapture
  ```

  - 31 份 .docx 都认得出、打得开。读进来直接写回后，每个部件解压后的字节一样，原压缩字节和 CRC 也一样，写出的文件和 Pith 的对照逐字节一样。每个 XML 部件解析后原样写回。
  - Pith 排过的 23 份写回后和原文件整份逐字节一样。Word 存的 8 份，压缩包外壳（文件头、目录）和原文件不同，但每个部件一样。Pith 写回这几份也是这样。
  - 3 份 .doc 认成旧版 Word。
- 样本：`cargo run --example make_samples --features samples` 能写出 3 份 .docx 和规范。**没在 Word 里打开看**（用户验收清单里有这项）。

## 未完成与已知问题

- Phase 3–6 没做。Phase 3 用的 `outline`、`doc_text`、`snapshot` 对照已经存好。
- 加了密码的 .docx 只拿拼出来的复合文档测过，没有真的加密文件：做一份要设密码，没做。.doc 用的是真实副本。
- `sniff` 认 .doc 和加密文件的办法：在字节里找 UTF-16 的流名，不解析复合文档。.xls、.ppt 认成 `Unknown`。
- Pages 只认单个文件的那种。文件夹式的 Pages 包交不进字节接口，Phase 4 定 Pages 怎么读时一起定。
- `textutil` 和借 Word 导出 PDF 要本机路径。engine-core 的设计稿已经有 `Files::local_path`（没有就写临时文件），Phase 4 照它做。
- engine-core 的工作区有别的会话没提交的改动，这一轮没碰。

## 等你

1. **GitHub**：建 `elenskye/engine-word`，加远端、push（`main` 现在有 3 笔 commit）。
2. 想拿自己的 Word 文档（报告、简历、文章，Word 存过的）一起核对，就复制几份到 `local/docs/`。之后的 Phase 会一起核对，对照用 `tools/pith-baseline real local/docs local/baseline/docs` 生成。

## 下一轮

Phase 3「读和独立核对」：

- 搬 `outline`（含 `doc_text`、`preview`）和 `verify`。`preview` 依赖 `plan::Plan`，要么连 `plan` 一起先搬，要么 `preview` 留到 v0.4。
- 和 `tests/fixtures/baseline/`、`local/baseline/` 逐字段对。
- 照设计稿 §4 出「读」。
- 拿 Pomelo `read_docx` 的测试样本对读出的文字（Pomelo 仓库只读）。

照原分工让 Codex 做的话，提示词：

> 读 AGENTS.md、HANDOFF.md、ROADMAP.md「v0.2.0」Phase 3、docs/design.md §4、§7、docs/decisions/0002；做 Phase 3（搬 outline、verify，和 tests/fixtures/baseline、local/baseline 逐字段对；照 §4 出「读」，对 Pomelo read_docx 的样本）。Pith、Pomelo 仓库只读。做完写 HANDOFF。
