# HANDOFF

更新：2026-12-01 · v0.3.0 已发、v0.4.0 Phase 计划写好 · 本机 Claude（从 Pith 的会话来，Pith `CLAUDE.md` 规则 10）

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App（Pith、Pomelo、Peck；直接、间接用到和正在接的都算），动之前必读 App 的 `CLAUDE.md`、照它的规矩做；App 没在做新版时改钉、改接口算补丁号，照 App 的规矩装正式版。改已有接口不用再先问，同一轮把用到它的引擎和 App 都改好（在 App 的会话里改照旧先问）。所有引用统一钉最新 tag，用法的差别写进文档。v1.0.0 只是完全体的标志，不冻结。

## 现在在哪

- **v0.3.0「生成与润色」已发**：tag `v0.3.0`（`dc47180`，本机打的，等推）。接口的变化见 `CHANGELOG.md`。还没有 App 钉 engine-word。
- **v0.4.0「排版与样式」的 Phase 计划写好了**（`ROADMAP.md`，范围 `docs/decisions/0009`），**没开工**，等站主看过、说「进入下一期」开 Phase 1。

## 这一轮

只拟计划、不写代码。站主用提问功能定了两件（`decisions/0009`）：

- **搬，再补做不了的五样**：Pith docx-engine 的排版原样搬进来，再补目录（生成、更新、各级字体）、公式编号靠右、四线表、表注、脚注分隔线。
- **`word_style` 只改样式和页面**，不对点名的段直接改格式。

本机 Claude 定的（同一份决定里）：规范没写新补五样时排出的文件和 Pith 逐字节一样（v0.6 接 Pith 靠这条）；规范、计划的 JSON 只加可选字段；目录页码交给 Word 更新域；公式编号用两个制表位、不动公式；表注不挪位置；`word_check` 加全文字数；`word_format` 也是给模型的工具；真实验收用 Pith 现成的规范和计划（`~/Documents/GitHub/pith/local/agent-acceptance-w4/` 里手写的 `cqu-w4.spec.json` 和模型提炼的两份），不调模型、不花钱。

顺带查清：v0.3 时 Zotero「Refresh」后参考文献表变 Aptos，是因为那份原稿没排过版；Pith 排版时已经把「Bibliography」样式和文档默认字体设好了（`local/real-thesis/out/` 里排过的终稿就是 Times New Roman / 宋体 10.5 磅），搬过来就有，v0.4 Phase 3 在 Word 里点 Refresh 核对。

看过的：Pith docx-engine 从 2026-11-24 起没改过（对照稳定）；真实论文里终稿有目录、完整稿没有，各有两处「注：」，都有脚注分隔符，**没有公式、没有合计行**。

改的文件：`ROADMAP.md`（v0.4 的 Phase 表、v0.6 要 Pith 跟着改的、验收清单）、`docs/decisions/0009-v0.4-scope.md`（新）、`docs/design.md`（§1 三个工具、§6 补的五样和参考文献表的字体）、`HANDOFF.md`。

## 测试

这一轮只改文档；`./scripts/check.sh` 照跑了一遍：**通过**。v0.3.0 发版时 `./scripts/check.sh` 和真实副本全过，见 `CHANGELOG.md`。

## 未完成与已知问题

- Zotero 9.0.3 每次启动第一次同步附件时在主线程回放整块盘的文件事件，会卡几十秒（不是引擎的问题）。站主的 Mac 上加了 `~/Library/Application Support/Zotero/Profiles/d6sg8mbj.default/user.js` 绕过（启动时清掉记下的事件号）；删掉它就恢复原样，Zotero 修了以后再删。要报给 Zotero 的话站主在 forums.zotero.org 发。
- Word 导出 PDF 偶尔走微软的在线服务，网络不好时弹「Can't export file」，`tests/word_app.rs` 会超时；点掉对话框、关掉剩下的文档，重跑就好。
- 真实副本里没有脚注正文，脚注尾注的润色只在样本上验过。

## 等你

- **看 v0.4.0 的 Phase 表**（`ROADMAP.md`「v0.4.0 排版与样式」）：没问题就说「进入下一期」开 Phase 1。Phase 2、3（原样搬）和 5、6（补的五样）也可以说一起做。
- **push**（v0.3.0 那一轮的还没推的话；被用的先推）：

  ```bash
  cd ~/Documents/GitHub/personal-engine-studio/engine-word && git push origin main --tags
  ```

  ```bash
  cd ~/Documents/GitHub/personal-engine-studio && git push origin main
  ```

- **可选**：手上有带公式（编号在行末，如「（3.5）」）或带合计行的表格的论文副本，放进 `engine-word/local/`，Phase 5、6 拿它验真；没有就只在合成样本上验。

## 下一轮

站主说「进入下一期」后开 v0.4.0 Phase 1「对照」：先把 Pith `local/agent-acceptance-w4/` 的规范和计划复制进 `local/`，`tools/pith-baseline` 加 `format` 子命令，用 docx-engine 原样跑出样本和真实副本的对照（排出的文件、各部件的 SHA-256、报告、核对结果），版本号改 0.4.0。
