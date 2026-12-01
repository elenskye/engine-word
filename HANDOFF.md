# HANDOFF

更新：2026-12-01 · v0.4.0 Phase 5「目录、公式编号」完成，Phase 6 在做 · 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10）

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App；所有引用统一钉最新 tag；v1.0.0 只是完全体的标志，不冻结。

## 现在在哪

- v0.4.0「排版与样式」在做（计划见 `ROADMAP.md`）：Phase 1–5 完成，站主说 5、6 一起做，Phase 6（四线表、表注、脚注分隔线）接着做。还没有 App 钉 engine-word，这一版中间不发 tag。

## 这一轮：Phase 5 目录、公式编号

- 站主定（提问）：新生成的目录加「目  录」标题、另起一页；编号公式前后的空白换成制表符；排了目录自动打开「打开时更新域」。取舍全文见 `docs/decisions/0011`。
- 新模块：`src/toc.rs`（目录：更新已有的、在 `layout.toc_at` 生成；认 `\o`、`\t`、`\u` 和「域从目录标题段末尾开始」的写法）、`src/equations.rs`（编号公式：认段、删空白加两个制表符、居中靠右制表位）、`src/verify_extras.rs`（独立核对：保真时目录那几段不比、新书签不算、编号公式段不看空白；生效逐项）、`src/samples/extras.rs`（合成样本）、`tests/extras.rs`（9 个测试，含逐项改坏查得出）。
- 改的：`spec`（`toc` 能分级写、`structure.toc`、`structure.equation_numbers`）、`plan`（`layout.toc_at`、`layout.skip_equations`、`Plan::shifted`）、`structure`（先公式、再目录，分区按挪过的编号）、`format`（分级目录样式；目录插删段落后受保护标记跟着挪）、`verify`（`Mask`、`check_protected_mapped`、`check_page_breaks_mapped`、`check_named`）、`verify_structure`、`report`、Schema 两份、`tools/word_format.json`（说明和一个例子）、`tests/{schemas,real,word_app}.rs`、`docs/{design,toolkit}.md`。

## 测试（Phase 5 提交时）

- `./scripts/check.sh`：**通过**。
- `ENGINE_WORD_REAL=local cargo test --features samples --test real real_format -- --ignored`：10 个用例和 Pith 逐字节一样（规范没写新补的几样）。
- `real_extras`（新）：两份论文 + 12 份公开样本，14 个全过（保真、规范核对全符合）。Word 更新目录、导出 PDF 的全量结果写在 Phase 6 收尾的交接里。

## 未完成与已知问题

- 全文字数和 Word 差几个字（约万分之二），结果里写明了；没再往下抠。
- `word_style` 改方向时不旋转页边距（Word 界面里改方向会转）。
- 照旧：Zotero 9.0.3 首次同步卡几十秒（`user.js` 绕过）；Word 导出 PDF 偶尔弹「Can't export file」。Word 每遇到新路径或新的文件类型会弹「Grant File Access」，核对都走已经授权过的五个路径。

## 等你

- **看一眼、说「进入下一期」**开 Phase 5（目录、公式编号）。Phase 5、6 也可以说一起做。
- **push**（被用的先推；之前几轮没推的一起）：

  ```bash
  cd ~/Documents/GitHub/personal-engine-studio/engine-word && git push origin main --tags
  ```

- **可选**：手上有带公式（行末「（3.5）」这种编号）或带合计行表格的论文副本，放进 `engine-word/local/`，Phase 5、6 拿它验真。

## 下一轮

Phase 5「补：目录、公式编号」：规范、计划加可选字段（`toc` 分级写；目录位置；公式编号的排除），`structure` 里生成 / 更新目录域、给编号公式段加居中和靠右的制表位，`verify_structure` 只放行这两样、逐项核对；规范没写时和对照逐字节一样（`format_baseline`、`real_format` 照跑）。
