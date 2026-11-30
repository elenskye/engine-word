//! v0.3 的对照（engine-word v0.3.0 Phase 1）：旧代码原样跑一遍，结果存进 `tests/fixtures/baseline/v0.3/`。
//!
//!   CARGO_TARGET_DIR=../../target/old-baseline cargo run --release -- ../../tests/fixtures/baseline/v0.3
//!
//! 编译产物放进本仓库的 `target/`（不进 Git）。重跑写出的文件逐字节一样。
//!
//! - `gen/`：三处生成。每份一个输入（`<名字>.json`，Pith 报告是 `render::Doc` 照样写成的 JSON；Pomelo 回复是
//!   Markdown 和出处；见字如面是页面交来的 JSON 和选项）、旧代码生成的 `<名字>.docx`、和 `<名字>.out.json`
//!   （各部件的 SHA-256、Pith docx-engine 读出的 `doc_text` 和 `outline`，引擎 v0.2 和它逐字段一样）。
//! - `edit/`：Pomelo 的润色写回。输入文档（Pomelo 测试拼的三份、回复生成的几份）各有 `<名字>.items.json`
//!   （`read_docx` 的「项」：Pomelo 的编号从 0 起，一个表格一项）；`cases.json` 每个用例的改动和结果：
//!   成功的存改出的 `<用例>.document.xml` 和各部件的 SHA-256、改后的项，失败的存报错。
//!
//! 生成的 .docx 的压缩包外壳跟 zip 的版本走，比的是解压后的部件、`doc_text`、`outline`，不比整份文件。

#![allow(dead_code)]

mod articles;
mod pith_report;
mod pomelo_samples;
mod pomelo_word;
mod print;

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use docx_engine::outline;
use docx_engine::package::Package;
use research_engine::render::{Block, Doc, Inline, Row, Section, text};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// 1×1 的透明 PNG
const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

fn hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

fn put(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
    println!("{}", path.display());
}

fn put_json(path: &Path, v: &Value) {
    put(path, format!("{}\n", serde_json::to_string_pretty(v).unwrap()).as_bytes());
}

/// 解压后的各部件（名字, 字节），按压缩包里的顺序
fn parts(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    (0..z.len())
        .map(|i| {
            let mut f = z.by_index(i).unwrap();
            let mut data = Vec::new();
            f.read_to_end(&mut data).unwrap();
            (f.name().unwrap().to_string(), data)
        })
        .collect()
}

fn part_hashes(bytes: &[u8]) -> Value {
    json!(parts(bytes).iter().map(|(n, d)| json!([n, hex(d)])).collect::<Vec<_>>())
}

/// 生成的文件读成什么样（Pith docx-engine）
fn gen_out(bytes: &[u8]) -> Value {
    let pkg = Package::read(bytes).unwrap();
    json!({
        "parts": part_hashes(bytes),
        "doc_text": outline::doc_text(&pkg).unwrap(),
        "outline": serde_json::to_value(outline::read(&pkg).unwrap()).unwrap(),
    })
}

// ---------- Pith 的报告 ----------

fn inline(i: &Inline) -> Value {
    match i {
        Inline::Text(s) => json!({ "text": s }),
        Inline::Strong(s) => json!({ "strong": s }),
        Inline::Ref { text, target } => json!({ "ref": { "text": text, "target": target } }),
        Inline::Link { text, url } => json!({ "link": { "text": text, "url": url } }),
        Inline::Flag { text, why } => json!({ "flag": { "text": text, "why": why } }),
        Inline::Tag(s) => json!({ "tag": s }),
    }
}

fn inlines(list: &[Inline]) -> Value {
    json!(list.iter().map(inline).collect::<Vec<_>>())
}

fn block(b: &Block) -> Value {
    match b {
        Block::Para(v) => json!({ "para": inlines(v) }),
        Block::Bullets(items) => json!({ "bullets": items.iter().map(|i| inlines(i)).collect::<Vec<_>>() }),
        Block::Numbered(items) => json!({ "numbered": items.iter().map(|i| inlines(i)).collect::<Vec<_>>() }),
        Block::Table { head, rows } => json!({ "table": {
            "head": head,
            "rows": rows.iter().map(|r| json!({
                "anchor": r.anchor,
                "cells": r.cells.iter().map(|c| inlines(c)).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        } }),
        Block::Quote(s) => json!({ "quote": s }),
        Block::Sub(s) => json!({ "sub": s }),
    }
}

/// `render::Doc` 照样写成 JSON（engine-word 的测试按这份转成中性文档），加上 `write_with` 的两个标题
fn doc_json(d: &Doc, lead: &str, rest: Option<&str>) -> Value {
    json!({
        "title": d.title,
        "byline": d.byline,
        "lead": d.lead.iter().map(block).collect::<Vec<_>>(),
        "sections": d.sections.iter().map(|s| json!({
            "title": s.title,
            "blocks": s.blocks.iter().map(block).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "lead_heading": lead,
        "rest_heading": rest,
    })
}

/// Pith `research/docx.rs` 测试里的 `sample()`
fn pith_sample() -> Doc {
    Doc {
        title: "示例市 <青年> 就业 & 工资".into(),
        byline: "第 1 次调查".into(),
        lead: vec![
            Block::Numbered(vec![vec![text("失业率为 "), Inline::Ref { text: "12.3%".into(), target: "F1".into() }, text("，"), Inline::Flag { text: "17.6%".into(), why: "对不上".into() }, Inline::Tag("互相矛盾".into())]]),
            Block::Sub("没有查到的".into()),
            Block::Bullets(vec![vec![text("灵活就业")]]),
        ],
        sections: vec![Section {
            title: "事实表".into(),
            blocks: vec![Block::Table {
                head: vec!["编号".into(), "来源".into(), "摘录".into()],
                rows: vec![Row { anchor: Some("F1".into()), cells: vec![vec![text("F1")], vec![Inline::Link { text: "公报".into(), url: "https://stats.example.invalid/a?x=1&y=2".into() }], vec![text("2024\t12.3")]] }],
            }],
        }],
    }
}

/// 一份各样东西都有的报告：结论里的数字点回事实表和计算表、对不上的数、标签、两种列表、摘录、来源链接
fn pith_full() -> Doc {
    let link = |t: &str, u: &str| Inline::Link { text: t.into(), url: u.into() };
    let r = |t: &str, to: &str| Inline::Ref { text: t.into(), target: to.into() };
    Doc {
        title: "2022–2024 年示例市青年就业".into(),
        byline: "2026 年 11 月 30 日 · 第 2 次调查 · 合成数据".into(),
        lead: vec![
            Block::Para(vec![text("16–24 岁青年的调查失业率 2024 年是 "), r("12.3%", "F1"), text("，比 2023 年的 "), r("13.4%", "F2"), text(" 低 "), r("1.1 个百分点", "C1"), text("。"), Inline::Strong("样本市更低".into()), text("。")]),
            Block::Numbered(vec![
                vec![text("就业人数增加 "), r("2.1 万", "F3"), text("。")],
                vec![text("灵活就业占比 "), Inline::Flag { text: "31%".into(), why: "两处来源不一致".into() }, Inline::Tag("待核实".into())],
                vec![text("最低工资上调到 "), r("2,450 元", "F4"), text("（"), link("通知", "https://gov.example.invalid/notice?id=7&lang=zh"), text("）。")],
            ]),
            Block::Sub("没有查到的".into()),
            Block::Bullets(vec![vec![text("分行业的青年失业率")], vec![text("2024 年第四季度的数")]]),
        ],
        sections: vec![
            Section {
                title: "结论".into(),
                blocks: vec![
                    Block::Para(vec![text("总的来看就业在好转，但"), Inline::Strong("灵活就业".into()), text("的口径不一样，"), Inline::Tag("可信度：中".into()), text("。")]),
                    Block::Quote("“青年就业形势总体稳定。”\n——示例市统计公报".into()),
                ],
            },
            Section {
                title: "事实表".into(),
                blocks: vec![Block::Table {
                    head: vec!["编号".into(), "来源".into(), "摘录".into()],
                    rows: vec![
                        Row { anchor: Some("F1".into()), cells: vec![vec![text("F1")], vec![link("2024 年公报", "https://stats.example.invalid/2024")], vec![text("16–24 岁\t12.3%")]] },
                        Row { anchor: Some("F2".into()), cells: vec![vec![text("F2")], vec![link("2023 年公报", "https://stats.example.invalid/2023")], vec![text("16–24 岁 13.4%")]] },
                        Row { anchor: Some("F3".into()), cells: vec![vec![text("F3")], vec![text("统计年鉴（扫描件）")], vec![text("新增就业 2.1 万人")]] },
                        Row { anchor: Some("F4".into()), cells: vec![vec![text("F4")], vec![link("通知", "https://gov.example.invalid/notice?id=7&lang=zh")], vec![text("最低工资 2,450 元")]] },
                    ],
                }],
            },
            Section {
                title: "计算".into(),
                blocks: vec![
                    Block::Table {
                        head: vec!["编号".into(), "算式".into(), "结果".into()],
                        rows: vec![Row { anchor: Some("C1".into()), cells: vec![vec![text("C1")], vec![text("13.4 − 12.3")], vec![Inline::Strong("1.1".into())]] }],
                    },
                    Block::Para(vec![text("差值见 "), r("C1", "C1"), text("。")]),
                ],
            },
            Section {
                title: "来源".into(),
                blocks: vec![Block::Bullets(vec![
                    vec![link("示例市统计局", "https://stats.example.invalid/")],
                    vec![link("示例市人社局", "https://hr.example.invalid/")],
                ])],
            },
        ],
    }
}

// ---------- Pomelo 的回复 ----------

fn pomelo_replies() -> Vec<(&'static str, String, Vec<String>)> {
    let mut long = String::from("# 客户服务手册\n\n");
    for i in 1..=90 {
        long.push_str(&format!("第 {i} 条：客户来电时，先确认客户的姓名和订单号；{}。\n\n", ["客户情绪激动时先道歉", "客户要求退款时按流程登记", "客户投诉物流时联系仓库", "客户询问发票时转财务"][i % 4]));
    }
    vec![
        // youzi/word.rs 的 a_report_opens_with_its_structure
        ("report", "# 租房调研\n\n结论：选朝阳那套 [1]。\n第二行。\n\n## 比较\n\n| 房子 | 月租 |\n|---|---|\n| 朝阳 | 6500 |\n| 海淀 | 5200 |\n\n- 采光好\n  - 朝南\n- 通勤 35 分钟\n\n1. 先签合同\n2. 再搬家\n\n> 中介说可以再谈。\n\n```\nrent = 6500\n```\n".into(), vec!["[1] 看房记录.md · 结论".into()]),
        // youzi/chat.rs 的几份（简历、求职信、长文、计划表）
        ("resume", "# 张小柚\n\n三年产品经验，负责过两个 App 从零到上线。我擅长和工程师一起把模糊的需求拆成能做的小步。\n\n## 工作经历\n\n**柚子科技** · 产品经理 · 2023–2026\n\n- 负责记账 App 的会员体系，付费转化提升 30%。\n- 带三个人的小组做用户访谈。\n\n## 技能\n\n熟悉数据分析，会用一点 SQL。\n\n| 技能 | 程度 |\n|---|---|\n| SQL | 熟练 |\n| Figma | 一般 |\n\n## 其他\n\n爱好：跑步、做饭。\n\n以上信息真实有效。".into(), vec![]),
        ("letter", "# 求职信\n\n您好：\n\n我在招聘网站上看到贵公司招聘产品经理，很感兴趣。我有三年产品经验，做过记账和健身两个 App。\n\n我希望能加入贵公司，和团队一起把产品做好。期待您的回复。\n\n张小柚\n\n2026 年 10 月 19 日".into(), vec![]),
        ("manual", long, vec![]),
        ("plan", "# 十月计划\n\n| 项目 | 负责人 | 截止 |\n|---|---|---|\n| 官网改版 |  |  |\n| 年度总结 | 小王 | 10 月 25 日 |\n| 招聘 |  |  |\n\n有问题找小王。".into(), vec![]),
        // 写法多一点的：三级标题、两层的编号列表、行内代码和斜体、带粗体的表格、两行的引用、带 <>& 的代码
        ("rich", "# 周报 <第 47 周>\n\n本周 *主要* 做了三件事，见 [看板](https://board.example.invalid/w47?a=1&b=2)。\n\n## 进度\n\n1. 知识库\n   1. 导入 `EPUB`\n   2. 段落编号\n2. 排版\n\n### 细节\n\n| 模块 | 状态 |\n|---|---|\n| **读** | 完成 |\n| 写 | 进行中 |\n\n> 第一行引用\n> 第二行引用\n\n```\nif a < b && c > d {\n    run();\n}\n```\n\n最后一段 & 结尾。\n".into(), vec!["[1] 看板 · 第 47 周".into(), "[2] 会议记录.md".into()]),
    ]
}

// ---------- 见字如面 ----------

fn article_doc() -> Value {
    // modules/articles/docx.rs 的 an_article_as_word
    json!({
        "title": "东京的第三天", "date": "2026 年 11 月 6 日 · 周四", "tags": ["旅行/2026东京"],
        "theme": {"ink": "#2b2a26", "soft": "#6d6a60", "link": "#3a4a8a", "pen": "#555555", "line": "#c9c9c2", "paper": "#fbf7ee", "code": "#eeeeea", "hl": {"def": "#f3e7a3", "mint": "#d8f0e4"}, "tint": {"mint": "#e6f5ee"}},
        "blocks": [
            {"k": "p", "runs": [{"t": "早上 "}, {"t": "谷中", "b": true}, {"t": "高亮", "hl": "mint"}, {"t": "链接", "href": "https://example.com"}, {"t": "1", "sup": true}]},
            {"k": "h", "level": 2, "runs": [{"t": "上午 · 谷中银座"}]},
            {"k": "li", "level": 0, "mark": "☑", "done": true, "runs": [{"t": "明信片 × 3"}]},
            {"k": "li", "level": 1, "mark": "1.", "runs": [{"t": "第二层"}]},
            {"k": "quote", "tint": "mint", "label": "提示", "runs": [{"t": "周四一半的店休息"}]},
            {"k": "code", "lines": ["fn main() {", "\tprintln!(\"<hi>\");", "}"]},
            {"k": "table", "rows": [[[{"t": "什么"}], [{"t": "日元"}]], [[{"t": "地铁"}], [{"t": "¥600"}]]]},
            {"k": "hr"},
            {"k": "pic", "pic": 0, "w": 900, "h": 300},
            {"k": "p", "runs": [{"t": "公式 "}, {"pic": 0, "w": 30, "h": 12}]},
            {"k": "note", "runs": [{"t": "1. 后来查了"}]}
        ]
    })
}

fn article_options(style: &str, on: bool) -> Value {
    json!({ "format": "docx", "style": style, "toc": on, "header": on, "meta": on, "dest": "/tmp" })
}

// ---------- 润色写回 ----------

fn items(data: &[u8]) -> Value {
    let doc = pomelo_word::read_docx(data).unwrap();
    json!(doc.items.iter().enumerate().map(|(i, it)| json!({
        "item": i, "text": it.text, "fixed": it.fixed, "table": it.is_table(),
    })).collect::<Vec<_>>())
}

/// Pomelo 的项里第一个以 `starts` 开头的（编号从 0 起）
fn item_of(data: &[u8], starts: &str) -> usize {
    pomelo_word::read_docx(data).unwrap().items.iter().position(|i| i.text.starts_with(starts)).unwrap_or_else(|| panic!("没有以「{starts}」开头的项"))
}

struct Case {
    name: &'static str,
    /// 输入：`edit/` 里的文档名，或 `case:<用例>`（接着改另一个用例改出的文件）
    input: &'static str,
    edits: Vec<(usize, String)>,
}

fn cases(inputs: &HashMap<String, Vec<u8>>) -> Vec<Case> {
    let e = |list: &[(usize, &str)]| list.iter().map(|(i, t)| (*i, t.to_string())).collect::<Vec<_>>();
    let table_new = "| 技能 | 程度 |\n| SQL | **精通** |\n| Figma | 一般 |\n| Go （在学） |  |";
    let resume = &inputs["reply-resume"];
    let plan = &inputs["reply-plan"];
    let letter = &inputs["reply-letter"];
    let manual = &inputs["reply-manual"];
    let manual_edits: Vec<(usize, String)> = pomelo_word::read_docx(manual).unwrap().items.iter().enumerate().filter(|(_, i)| i.text.contains("客户")).map(|(n, i)| (n, i.text.replace("客户", "用户"))).collect();
    vec![
        // youzi/word.rs 的测试
        Case { name: "sample-bold-kept", input: "pomelo-sample", edits: e(&[(1, "我对贵公司的 高级**产品负责人** 岗位非常感兴趣。")]) },
        Case { name: "sample-tab-kept", input: "pomelo-sample", edits: e(&[(3, "手机\t+86 123")]) },
        Case { name: "sample-tab-removed", input: "pomelo-sample", edits: e(&[(3, "手机 123")]) },
        Case { name: "sample-table-as-text", input: "pomelo-sample", edits: e(&[(2, "x")]) },
        Case { name: "sample-table-deleted", input: "pomelo-sample", edits: e(&[(2, "")]) },
        Case { name: "sample-field", input: "pomelo-sample", edits: e(&[(4, "2")]) },
        Case { name: "sample-escaped", input: "pomelo-sample", edits: e(&[(0, "#  求职信 <草稿> & 2\\*3")]) },
        Case { name: "table-cells", input: "pomelo-table", edits: e(&[(1, table_new)]) },
        Case { name: "table-marks", input: "pomelo-table", edits: e(&[(1, "| 技能 | 程度 |\n|---|---|\n| SQL | 熟练 |\n| Figma | **一般** |\n| Go （在学） |  |")]) },
        Case { name: "table-row-added", input: "pomelo-table", edits: vec![(1, format!("{table_new}\n| Rust | 一般 |"))] },
        Case { name: "table-two-paras", input: "pomelo-table", edits: vec![(1, table_new.replace("Go （在学）", "Go"))] },
        Case { name: "table-merged", input: "pomelo-table", edits: vec![(1, table_new.replace("Go （在学） |  |", "Go （在学） | 入门 |"))] },
        Case { name: "styled-bold-split", input: "pomelo-styled", edits: e(&[(1, "这周做完了**知识库**。")]) },
        Case { name: "styled-marks-again", input: "case:styled-bold-split", edits: e(&[(1, "这周*做完*了<u>知识库</u>。")]) },
        Case { name: "styled-headings", input: "pomelo-styled", edits: e(&[(5, "## 下周计划"), (0, "周报")]) },
        Case { name: "styled-no-heading-3", input: "pomelo-styled", edits: e(&[(5, "### 下周计划")]) },
        Case { name: "styled-lists", input: "pomelo-styled", edits: e(&[(5, "- 下周计划"), (3, "第一步")]) },
        Case { name: "styled-new-paras", input: "pomelo-styled", edits: e(&[(1, "这周做完了知识库。\n\n还修了两个 bug。\n\n## 小结")]) },
        Case { name: "styled-deleted", input: "pomelo-styled", edits: e(&[(5, "")]) },
        Case { name: "styled-bookmark-kept", input: "pomelo-styled", edits: e(&[(4, "")]) },
        // youzi/chat.rs 的几个场景（改动照问的话写成固定的）
        Case { name: "resume-format", input: "reply-resume", edits: vec![
            (item_of(resume, "三年产品经验"), "**三年产品经验，负责过两个 App 从零到上线。**我擅长和工程师一起把模糊的需求拆成能做的小步。".into()),
            (item_of(resume, "## 其他"), "## 兴趣爱好".into()),
            (item_of(resume, "熟悉数据分析"), "熟悉数据分析，会用一点 SQL。\n\n英语：CET-6，能读英文文档".into()),
            (item_of(resume, "以上信息"), String::new()),
        ] },
        Case { name: "resume-table", input: "reply-resume", edits: vec![(item_of(resume, "| **技能**"), "| **技能** | **程度** |\n| SQL | 熟练 |\n| Figma | 熟练 |".into())] },
        Case { name: "plan-fill", input: "reply-plan", edits: vec![(item_of(plan, "| **项目**"), "| **项目** | **负责人** | **截止** |\n| 官网改版 | 张小柚 | 10 月 31 日 |\n| 年度总结 | 小王 | 10 月 25 日 |\n| 招聘 | 张小柚 | 10 月 31 日 |".into())] },
        Case { name: "letter-greeting", input: "reply-letter", edits: vec![(item_of(letter, "您好"), "尊敬的招聘经理：".into())] },
        Case { name: "manual-every-item", input: "reply-manual", edits: manual_edits },
    ]
}

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("用法：old-baseline <输出目录>"));
    let gen_dir = out.join("gen");
    let edit_dir = out.join("edit");
    let mut inputs: HashMap<String, Vec<u8>> = HashMap::new();

    // Pith 的报告
    for (name, doc, lead, rest) in [
        ("pith-report-sample", pith_sample(), "短答", Some("全过程")),
        ("pith-report-concept", pith_sample(), "概要", None),
        ("pith-report-full", pith_full(), "短答", Some("全过程")),
    ] {
        let bytes = pith_report::write_with(&doc, lead, rest).unwrap();
        put_json(&gen_dir.join(format!("{name}.json")), &doc_json(&doc, lead, rest));
        put(&gen_dir.join(format!("{name}.docx")), &bytes);
        put_json(&gen_dir.join(format!("{name}.out.json")), &gen_out(&bytes));
    }

    // Pomelo 的回复
    for (name, md, sources) in pomelo_replies() {
        let bytes = pomelo_word::markdown_to_docx(&md, &sources).unwrap();
        let name = format!("pomelo-reply-{name}");
        put_json(&gen_dir.join(format!("{name}.json")), &json!({ "markdown": md, "sources": sources }));
        put(&gen_dir.join(format!("{name}.docx")), &bytes);
        put_json(&gen_dir.join(format!("{name}.out.json")), &gen_out(&bytes));
        inputs.insert(name.replace("pomelo-", ""), bytes);
    }

    // 见字如面
    put(&gen_dir.join("pic.png"), PNG);
    for (name, style, on) in [("pomelo", "pomelo", true), ("print", "print", false), ("print-full", "print", true)] {
        let doc: articles::docx::Doc = serde_json::from_value(article_doc()).unwrap();
        let o = article_options(style, on);
        let opts = articles::export::Options {
            format: "docx".into(),
            style: style.into(),
            toc: on,
            header: on,
            meta: on,
            dest: "/tmp".into(),
        };
        let pic = articles::docx::Picture { bytes: PNG.to_vec(), ext: "png".into() };
        let bytes = articles::docx::write(&doc, &opts, &[pic], &HashMap::new()).unwrap();
        let name = format!("pomelo-article-{name}");
        put_json(&gen_dir.join(format!("{name}.json")), &json!({ "doc": article_doc(), "options": o, "pictures": ["pic.png"] }));
        put(&gen_dir.join(format!("{name}.docx")), &bytes);
        put_json(&gen_dir.join(format!("{name}.out.json")), &gen_out(&bytes));
    }

    // 润色写回
    inputs.insert("pomelo-sample".into(), pomelo_samples::sample_docx());
    inputs.insert("pomelo-styled".into(), pomelo_samples::styled_docx());
    inputs.insert("pomelo-table".into(), pomelo_samples::table_docx());
    let mut names: Vec<&String> = inputs.keys().collect();
    names.sort();
    for name in names {
        put(&edit_dir.join(format!("{name}.docx")), &inputs[name]);
        put_json(&edit_dir.join(format!("{name}.items.json")), &items(&inputs[name]));
    }
    let mut results = Vec::new();
    let mut made: HashMap<&str, Vec<u8>> = HashMap::new();
    for c in cases(&inputs) {
        let input = match c.input.strip_prefix("case:") {
            Some(prev) => made[prev].clone(),
            None => inputs[c.input].clone(),
        };
        let result = match pomelo_word::edit_docx(&input, &c.edits) {
            Ok(bytes) => {
                let doc = parts(&bytes).into_iter().find(|(n, _)| n == "word/document.xml").unwrap().1;
                put(&edit_dir.join(format!("{}.document.xml", c.name)), &doc);
                let r = json!({ "ok": { "parts": part_hashes(&bytes), "items": items(&bytes) } });
                made.insert(c.name, bytes);
                r
            }
            Err(e) => json!({ "err": e }),
        };
        results.push(json!({
            "name": c.name,
            "input": c.input,
            "edits": c.edits.iter().map(|(i, t)| json!([i, t])).collect::<Vec<_>>(),
            "result": result,
        }));
    }
    put_json(&edit_dir.join("cases.json"), &json!(results));
}
