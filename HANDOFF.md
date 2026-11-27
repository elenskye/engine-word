# HANDOFF

更新：2026-11-27 · v0.1.0 计划 · 本机 Claude

## 现在在哪

v0.1.0 只有计划和骨架，没有可用的接口。下一步 v0.2.0「底子与读」，Phase 计划在 `ROADMAP.md`，**等站主看过再开工**。

这一轮写了：

- `CLAUDE.md`：开头的「是什么」；「一」到「五」由总仓库的 `scripts/compose-claude.py` 从 `GUIDE.md` 照抄进来；「六」是本引擎的依赖、Mac 专属、位置约定、边界、检查、文档表。
- `docs/design.md`：
  - 现状（两家各有什么、出处和行数）；
  - 工具清单草案（13 个工具，各在哪一版做）；
  - Rust 接口；
  - 中性文档模型（三处生成合一）；
  - 编号和 find 的位置；
  - 润色写回；
  - 排版搬过来的边界；
  - 迁移和核对；
  - 样本和真实文件；
  - Mac 专属；
  - 还没定的。
- `docs/decisions/0001-scope-and-roles.md`（站主定的范围、边界、润色规矩、分工，自足的一份）、`docs/toolkit.md`（接线说明草案）。
- `ROADMAP.md`（版本表到 1.0、v0.2.0 的 6 个 Phase、用户验收清单）、`README.md`、`CHANGELOG.md`、`THIRD_PARTY.md`（计划中的依赖）。
- 骨架：`Cargo.toml`（还没加依赖）、`src/lib.rs`（`VERSION` 和版本测试）。

## 测试

- `./scripts/check.sh`：通过（`cargo fmt --check`、`cargo test` 1 个、`cargo clippy --all-targets -D warnings`）。

## 已知问题、要留意的

- 编号用 Pith `outline` 的段落编号（表格里的段落也编），Pomelo 原来按「项」编号，接 Pomelo 时跟着改（设计稿 §4、§10）。
- `textutil` 和借 Word 导出 PDF 要真实的文件路径，engine-core 的 `Files` 现在只交字节；v0.2 Phase 4 之前要么写临时文件，要么请 engine-core 加一个「本机路径（可选）」。
- Pages 怎么读还没定（v0.2 Phase 4）。

## 等你

1. **GitHub**：建 `elenskye/engine-word`，照总仓库会话给的命令加远端、push。
2. **真实论文副本**：v0.2 要拿真实论文核对「读进来直接写回逐字节一样」和排版结果。同意的话，把 Pith 的那份只读副本再复制一份到本仓库的 `local/`（不进 Git）：

   ```bash
   mkdir -p ~/Documents/GitHub/personal-engine-studio/engine-word/local && cp -R ~/Documents/GitHub/pith/local/real-thesis ~/Documents/GitHub/personal-engine-studio/engine-word/local/real-thesis
   ```

   另外有自己的 Word 文档（报告、简历、文章，Word 存过的）想拿来核对的，复制几份到 `local/docs/`。
3. **看 v0.2.0 的计划**：`ROADMAP.md`「v0.2.0 底子与读」。

## 下一轮

站主批了计划之后，让 Codex 做 v0.2.0 Phase 1：

> 读 AGENTS.md、HANDOFF.md、ROADMAP.md「v0.2.0」、docs/design.md §0、§4、§7、§8；做 Phase 1（依赖、搬 docx-engine 的 fixture 成 samples feature、先用 Pith 的 docx-engine 存好对照、真实文件核对骨架）。Pith 仓库只读。做完写 HANDOFF。

Codex 做完回到本机 Claude 审核、commit。Phase 5 要等 engine-core 发 v0.2.0 的 tag。
