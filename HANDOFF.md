# HANDOFF

更新：2026-12-01 · v0.4.0 Phase 3「搬结构类排版」、Phase 4「三个工具」完成 · 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10）

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App；所有引用统一钉最新 tag；v1.0.0 只是完全体的标志，不冻结。

## 现在在哪

- v0.4.0「排版与样式」在做（计划见 `ROADMAP.md`）：Phase 1–4 完成，**停在这里等站主说「进入下一期」开 Phase 5**（补目录、公式编号）。还没有 App 钉 engine-word，这一版中间不发 tag。

## 这一轮

### Phase 3 搬结构类排版（`93833e1`）

- `structure`、`verify_structure` 照 Pith 搬全；Pith `tests/structure.rs` 搬进来（`tests/pith/` 搬空删掉）。样本 10 个、真实副本 10 个用例排出的文件、报告、核对结果都和 Pith 逐字节一样。
- Word：13 份排好的文件都打得开、导得出 PDF（`local/runs/v0.4.0/word-check/`）。排好的终稿借 Zotero 插件的宏 `ZoteroRefresh`（Word 的窗口截不到，没点按钮；和点 Refresh 是同一个命令）重写引文和参考文献表后，参考文献还是 Times New Roman / 宋体（`local/runs/v0.4.0/zotero/`）。导出 PDF 时 Word 弹过「Grant File Access」，站主点了。

### Phase 4 三个工具（这一笔）

- **`word_format`**：`format::run`（排、写出、读回、`verify_all`、报告；保真不过不交文件）。参数 `file`、`spec`、`plan`、`name`；结果是 Pith 的中文报告 + 附件。
- **`word_check`**：五项（Pith 的四项 + 全文字数 `checks::Kind::WordCount`）。**站主定修了参考文献条数的 Bug**：表格、文本框里用参考文献样式的段落不算（终稿原稿 149 → 63）。
- **`word_style`**：新模块 `style`（`apply`、`StyleSet`、`PageSet`）：样式按内置名 / 中文显示名 / 别名 / ID 找，缺的内置样式新建；只清用这些样式的段落里和这次改的项冲突的直接格式；页面每一节都改（A4、A3、A5、B5、Letter、Legal，方向，边距）；写出前独立核对，不过不交文件。
- `spec::TextStyle` 加可选的 `italic`（不写时和以前一样）；`Error::BadSpec` 的说法改成「排版设置有误：…」。
- 规范、计划的 JSON Schema：`tools/schemas/format-spec.json`、`format-plan.json`；`tests/schemas.rs` 用一个小核对器核对 Schema 和代码一一对应（样本、Pith 测试的规范计划、带 null 的模型写法、「满的」规范计划、写错的）。
- 取舍写在 `docs/decisions/0010-v0.4-tools.md`。
- 改的文件：`src/{format,checks,spec,style,verify,verify_structure,tools,error,lib}.rs`、`tools/word_{format,check,style}.json`、`tools/schemas/format-{spec,plan}.json`（新）、`tests/{style,schemas}.rs`（新）、`tests/{tools,outline,real,word_app}.rs`、`tests/format_cases/mod.rs`、`docs/{toolkit,design}.md`、`docs/decisions/0010`（新）、`ROADMAP.md`、`HANDOFF.md`。本机 `local/real-thesis/format-cases.json` 给 model-1 两个用例加了 `differs`（参考文献条数修过）。

## 测试

- `./scripts/check.sh`：**通过**（fmt、两种配置的 test 和 clippy）。
- 工具：`cargo test --features samples --test tools`：清单过 engine-core 的自检，八个工具的例子全跑过。`tests/style.rs` 4 个、`tests/schemas.rs` 3 个。
- 真实副本（`ENGINE_WORD_REAL=local cargo test --test real real_format real_tools -- --ignored --nocapture`）：`real_format` 10 个用例和 Pith 逐字节一样（model-1 两个的参考文献条数是修过的 63）；`real_tools`：`word_format` 排十次交回的文件都和对照一样、规范核对全符合；`word_check` 两份论文五项都数得出（摘要 497 / 481 字、关键词 5 个、参考文献 63 条、图表不按章 4 个、全文 28459 / 27356 字）；`word_style` 每份三组（正文和标题、A4 横向和边距、参考文献题注页眉和 Letter 纸），读回来文字一字不差、段落数不变，核对都生效。
- 全文字数和 Word 对：Word 自己数 28464 / 27360，引擎 28459 / 27356（差在破折号、弯引号这类标点，Word 看字体；见 `decisions/0010`）。
- Word（`cargo test --features samples --test word_app word_opens_styled -- --ignored --nocapture`）：9 份（样本三组、两份论文各三组）都打得开、导得出 PDF（`local/runs/v0.4.0/word-check/style/`）；看了终稿两份：1.5 倍行距、首行缩进两字，A4 横向、标题居中，都对。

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
