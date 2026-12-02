# HANDOFF

更新：2026-12-02 · **v0.5.0 计划写好，等站主看**（还没开工）· 本机 Claude（从 Pith 的会话来）

> v0.5.0 换了分工（`docs/decisions/0013`，`CLAUDE.md`「六」第一条）：Phase 1–8 由 Peck 或 Codex 实施、每期自己提交，Phase 9 由本机 Claude 审核收尾。

## 现在在哪

- v0.4.0 已发、已推（tag `v0.4.0`）。还没有 App 钉 engine-word（v0.6 接 Pith）。
- v0.5.0 的计划在三处：
  - `ROADMAP.md`「v0.5.0」：Phase 表，加「实施的 Agent 每期照这个做」；
  - `docs/design.md` §12：五个新工具（`word_math`、`word_comment`、`word_table`、`word_image`、`word_pages`）和改文件共用规矩的草案；
  - `docs/decisions/0013`：范围、分工、页图直接依赖 engine-pdf，以及本机 Claude 定的取舍。
- v0.4 的已知问题排进了 Phase 8。「打开时更新域以后字数多」「JUFE 页眉的 Error!」不是引擎的问题，不做（理由见 `0013`）。

## 这一轮做了什么

只写计划，没改代码。改的文件：`ROADMAP.md`、`docs/design.md`（§1 的工具表、错误种类、§10 页图那一行、§11，新加 §12）、`docs/decisions/0013-v0.5-scope-and-roles.md`（新）、`CLAUDE.md`「六」（v0.5 的分工）、`HANDOFF.md`。

## 测试

没跑：这一轮只改了文档。v0.4.0 发版时 `./scripts/check.sh` 和真实副本全量核对都通过了，结果见那一版的交接（`git show 07ca25f:HANDOFF.md`）。

## 已知问题（v0.4 留下的，排进 v0.5 Phase 8）

- 编号公式不认：两个公式中间有字的、手打点线的（南开）。
- 目录：一份文档里有几个正文目录时只更新第一个；简单域的目录、中间夹着表格或分节符的目录不更新；标题带自动编号时，目录里的编号要等 Word 更新域才有。
- 四线表的合计线固定 0.75 磅，规范里改不了；脚注的接续分隔线不动。
- 摘要字数用的是 Pith 的算法，和 Word 可能差几个字（带东亚提示的标点、破折号）。

## 等你

- **看 v0.5.0 的计划**（`ROADMAP.md`「v0.5.0」）。没问题就让 Peck 或 Codex 开 Phase 1：在 engine-word 仓库开一个会话，跟它说「进入 v0.5.0 Phase 1」。之后每一期做完它会停下，你说「进入下一期」再接着做（下一期给谁由你定）。
- **Phase 7（页图）**：第一次出页图时，Word 会给每个槽位文件各弹一次「授权访问」，要你点。
- **push**（可选，这一轮只有计划那一笔）：

  ```bash
  cd ~/Documents/GitHub/personal-engine-studio/engine-word && git push origin main
  ```

- 可选：用户验收清单（`ROADMAP.md`）里 v0.4.0 那一条。

## 下一期：Phase 1 底子（交给 Peck / Codex）

照 `ROADMAP.md`「v0.5.0」里「实施的 Agent 每期照这个做」和 Phase 1 那一行做，接口照 `docs/design.md` §12.1。开工时 `git status` 应该是干净的，最新一笔是 `v0.5.0: phase plan`。
