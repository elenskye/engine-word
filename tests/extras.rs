//! v0.4 新补的几样（Phase 5：目录、公式编号）：排版对不对、独立核对查不查得出改坏的。只用合成文档。

#![cfg(feature = "samples")]

use engine_word::package::Package;
use engine_word::plan::Plan;
use engine_word::spec::Spec;
use engine_word::{format, outline, samples, verify};

const SPEC: &str = r#"{
  "name": "新补几样",
  "page": { "paper": "A4", "margins_cm": { "top": 3.0, "bottom": 2.5, "left": 2.5, "right": 2.5 }, "gutter_cm": 1.0 },
  "body": { "font_east_asia": "宋体", "size_pt": 12, "line_spacing_exact_pt": 20, "first_line_indent_chars": 2 },
  "headings": [
    { "level": 1, "size_pt": 16, "align": "center", "page_break_before": true, "first_line_indent_chars": 0 },
    { "level": 2, "size_pt": 15, "align": "left", "first_line_indent_chars": 0 }
  ],
  "toc": [
    { "level": 1, "font_east_asia": "黑体", "size_pt": 14, "line_spacing_exact_pt": 20 },
    { "level": 2, "font_east_asia": "黑体", "size_pt": 10.5, "line_spacing_exact_pt": 20 }
  ],
  "structure": {
    "page_numbers": { "align": "center", "front_format": "upper_roman", "body_format": "decimal" },
    "toc": {},
    "equation_numbers": true
  }
}"#;

fn read(pkg: Package) -> Package {
    Package::read(&pkg.write().unwrap()).unwrap()
}

fn anchor(o: &outline::Outline, text: &str) -> String {
    let p = o
        .paragraphs
        .iter()
        .find(|p| p.text == text)
        .unwrap_or_else(|| panic!("没有段落「{text}」"));
    format!(r#"{{ "paragraph": {}, "text": "{}" }}"#, p.index, text)
}

fn para_of(o: &outline::Outline, start: &str) -> usize {
    o.paragraphs
        .iter()
        .find(|p| p.text.trim_start().starts_with(start) || p.text.contains(start))
        .unwrap_or_else(|| panic!("没有段落「{start}」"))
        .index
}

fn extras_plan(extra: &str) -> Plan {
    let o = outline::read(&read(samples::build_extras())).unwrap();
    let skip = para_of(&o, "（1.4）");
    Plan::from_json(&format!(
        r#"{{ "layout": {{ "front_start": {}, "body_start": {}, "toc_at": {}, "skip_equations": [{skip}]{extra} }} }}"#,
        anchor(&o, "摘  要"),
        anchor(&o, "1 引言"),
        anchor(&o, "1 引言"),
    ))
    .unwrap()
}

fn run(before: &Package, spec: &Spec, plan: &Plan) -> (Package, format::Report) {
    let mut pkg = before.clone();
    let rep = format::apply_with_plan(&mut pkg, spec, plan).unwrap();
    (read(pkg), rep)
}

fn assert_clean(before: &Package, after: &Package, spec: &Spec, plan: &Plan) {
    let (problems, checks) = verify::verify_all(before, after, spec, plan).unwrap();
    assert!(problems.is_empty(), "保真：{problems:#?}");
    let bad: Vec<_> = checks.iter().filter(|c| !c.ok).collect();
    assert!(bad.is_empty(), "规范：{bad:#?}");
}

fn texts(pkg: &Package) -> Vec<(String, String)> {
    outline::read(pkg)
        .unwrap()
        .paragraphs
        .into_iter()
        .map(|p| (p.style, p.text))
        .collect()
}

#[test]
fn toc_is_generated_where_the_plan_says() {
    let spec = Spec::from_json(SPEC).unwrap();
    let plan = extras_plan("");
    let before = read(samples::build_extras());
    let (after, rep) = run(&before, &spec, &plan);
    assert_clean(&before, &after, &spec, &plan);
    let st = rep.structure.as_ref().unwrap();
    let toc = st.toc.as_ref().unwrap();
    assert_eq!(toc.action, "generated");
    assert_eq!(toc.depth, 3);
    // 摘要、1 引言、1.1、1.2、2 结论、2.1、致谢
    assert_eq!(toc.entries, 7);
    assert_eq!(toc.bookmarks_added, 7);
    assert_eq!(toc.title.as_deref(), Some("目  录"));
    let t = texts(&after);
    let at = t.iter().position(|(_, x)| x == "目  录").unwrap();
    assert_eq!(t[at].0, "TOC Heading");
    assert_eq!(t[at - 1].1, "关键词：合成；排版；测试");
    assert_eq!(
        t[at + 1..at + 8]
            .iter()
            .map(|(s, x)| format!("{s}|{x}"))
            .collect::<Vec<_>>(),
        [
            "toc 1|摘  要\t",
            "toc 1|1 引言\t",
            "toc 2|1.1 模型\t",
            "toc 2|1.2 数据\t",
            "toc 1|2 结论\t",
            "toc 2|2.1 小结\t",
            "toc 1|致  谢\t"
        ]
    );
    assert_eq!(t[at + 8].1, "1 引言");
    // 分区按挪过的编号切：正文从「1 引言」起，目录在前置部分
    assert!(st.breaks_inserted.iter().any(|b| b.contains("1 引言")));
    let doc = after.get_str("word/document.xml").unwrap();
    assert!(
        doc.contains(r#"<w:instrText xml:space="preserve"> TOC \o "1-3" \h \z \u </w:instrText>"#)
    );
    assert_eq!(doc.matches("PAGEREF _Toc9").count(), 7);
    let settings = after.get_str("word/settings.xml").unwrap();
    assert!(settings.contains(r#"<w:updateFields w:val="true"/>"#));
    // 分级写的目录样式
    let styles = after.get_str("word/styles.xml").unwrap();
    assert!(styles.contains(r#"<w:name w:val="TOC Heading"/>"#));
}

#[test]
fn existing_toc_is_updated_in_place() {
    // build() 原来的目录只有三条，标题有六个（「合成论文」的标题样式大纲级别 1，\u 收进来）
    let spec = Spec::from_json(
        r#"{ "name": "只更新目录", "structure": { "toc": { "title": "不该用上" } } }"#,
    )
    .unwrap();
    let before = read(samples::build());
    let (after, rep) = run(&before, &spec, &Plan::default());
    assert_clean(&before, &after, &spec, &Plan::default());
    let toc = rep.structure.unwrap().toc.unwrap();
    assert_eq!(toc.action, "updated");
    assert_eq!(toc.title, None);
    assert_eq!(toc.entries, 6);
    // 只有「合成论文」原来没有 _Toc 书签
    assert_eq!(toc.bookmarks_added, 1);
    let t = texts(&after);
    let at = t.iter().position(|(_, x)| x == "目录").unwrap();
    let entries: Vec<String> = t[at + 1..at + 7].iter().map(|(_, x)| x.clone()).collect();
    assert_eq!(
        entries,
        [
            "合成论文：政治效能感测量方法比较（排版测试）\t",
            "第一章 绪论\t",
            "1.1 研究背景\t",
            "1.1.1 数据来源\t",
            "第二章 方法\t",
            "参考文献\t"
        ]
    );
    // 原来的书签照用
    let doc = after.get_str("word/document.xml").unwrap();
    assert!(doc.contains(r#"w:anchor="_Toc100004""#));
}

#[test]
fn depth_can_be_changed() {
    let spec =
        Spec::from_json(r#"{ "name": "两级", "structure": { "toc": { "depth": 2 } } }"#).unwrap();
    let before = read(samples::build());
    let (after, rep) = run(&before, &spec, &Plan::default());
    assert_clean(&before, &after, &spec, &Plan::default());
    let toc = rep.structure.unwrap().toc.unwrap();
    assert_eq!((toc.depth, toc.entries), (2, 5));
    assert!(
        after
            .get_str("word/document.xml")
            .unwrap()
            .contains(r#" TOC \o "1-2" \h \z \u "#)
    );
}

#[test]
fn equations_are_centered_and_numbers_pushed_right() {
    let spec = Spec::from_json(SPEC).unwrap();
    let plan = extras_plan("");
    let before = read(samples::build_extras());
    let o = outline::read(&before).unwrap();
    let (after, rep) = run(&before, &spec, &plan);
    let st = rep.structure.as_ref().unwrap();
    let want: Vec<usize> = ["（1.1）", "1.2", "(1.3)"]
        .iter()
        .map(|n| para_of(&o, n))
        .collect();
    assert_eq!(st.equations, want);
    assert_eq!(st.equations_skipped, vec![para_of(&o, "（1.4）")]);
    let t = texts(&after);
    let got: Vec<&str> = t
        .iter()
        .filter(|(_, x)| x.starts_with("\t\t"))
        .map(|(_, x)| x.as_str())
        .collect();
    assert_eq!(got, ["\t\t（1.1）", "\t\t(1.2)", "\t\t(1.3)"]);
    // 排除的、前后有字的不动
    assert!(t.iter().any(|(_, x)| x == "    （1.4）"));
    assert!(t.iter().any(|(_, x)| x == "设 ，则（1.5）"));
    // A4、左右 2.5 cm、装订线 1 cm：版心 11906 − 1417 − 1417 − 567 = 8505
    let doc = after.get_str("word/document.xml").unwrap();
    assert_eq!(
        doc.matches(r#"<w:tab w:val="center" w:pos="4252"/><w:tab w:val="right" w:pos="8505"/>"#)
            .count(),
        3
    );
}

#[test]
fn running_twice_changes_nothing() {
    let spec = Spec::from_json(SPEC).unwrap();
    let plan = extras_plan("");
    let before = read(samples::build_extras());
    let (once, _) = run(&before, &spec, &plan);
    // 第二遍：目录已经有了（按原位置更新），分区的起点在挪过的编号上
    let o = outline::read(&once).unwrap();
    let plan2 = Plan::from_json(&format!(
        r#"{{ "layout": {{ "front_start": {}, "body_start": {}, "skip_equations": [{}] }} }}"#,
        anchor(&o, "摘  要"),
        anchor(&o, "1 引言"),
        para_of(&o, "（1.4）"),
    ))
    .unwrap();
    let (twice, rep) = run(&once, &spec, &plan2);
    assert_clean(&once, &twice, &spec, &plan2);
    assert_eq!(rep.structure.unwrap().toc.unwrap().action, "updated");
    // 页脚部件会再建一份（分区那一步原来就这样），段落、文字、目录一样
    assert_eq!(texts(&once), texts(&twice));
    let toc = |pkg: &Package| {
        let d = pkg.get_str("word/document.xml").unwrap();
        let a = d.find(" TOC ").unwrap();
        let b = d[a..].find("1 引言</w:t>").unwrap();
        d[a..a + b].replace("rIdPith2", "rIdPith1")
    };
    assert_eq!(toc(&once), toc(&twice));
}

#[test]
fn missing_position_is_reported_not_guessed() {
    let spec = Spec::from_json(r#"{ "name": "x", "structure": { "toc": {} } }"#).unwrap();
    let before = read(samples::build_thesis_like());
    let (after, rep) = run(&before, &spec, &Plan::default());
    let st = rep.structure.unwrap();
    assert!(st.toc.is_none());
    assert!(st.notes.iter().any(|n| n.contains("toc_at")));
    let (problems, checks) = verify::verify_all(&before, &after, &spec, &Plan::default()).unwrap();
    assert!(problems.is_empty(), "{problems:#?}");
    let bad: Vec<_> = checks.iter().filter(|c| !c.ok).map(|c| &c.item).collect();
    assert_eq!(bad, ["目录"]);
}

#[test]
fn positions_in_protected_or_stale_places_are_refused() {
    let spec = Spec::from_json(r#"{ "name": "x", "structure": { "toc": {} } }"#).unwrap();
    let before = read(samples::build_extras());
    let mut pkg = before.clone();
    let stale =
        Plan::from_json(r#"{ "layout": { "toc_at": { "paragraph": 5, "text": "不对" } } }"#)
            .unwrap();
    assert!(format::apply_with_plan(&mut pkg, &spec, &stale).is_err());
    let protected = Plan::from_json(
        r#"{ "protect_sections": [1], "layout": { "toc_at": { "paragraph": 5, "text": "1 引言" } } }"#,
    )
    .unwrap();
    let mut pkg = before.clone();
    let e = format::apply_with_plan(&mut pkg, &spec, &protected).unwrap_err();
    assert!(e.to_string().contains("受保护"), "{e}");
}

/// 排好的文件改坏一处，核对得查出来
fn broken(after: &Package, from: &str, to: &str) -> Package {
    let doc = after.get_str("word/document.xml").unwrap();
    assert!(doc.contains(from), "排好的文件里没有「{from}」");
    let mut pkg = after.clone();
    pkg.set("word/document.xml", doc.replacen(from, to, 1).into_bytes());
    read(pkg)
}

fn failed(
    before: &Package,
    after: &Package,
    spec: &Spec,
    plan: &Plan,
) -> (Vec<String>, Vec<String>) {
    let (problems, checks) = verify::verify_all(before, after, spec, plan).unwrap();
    (
        problems.iter().map(|p| p.kind.clone()).collect(),
        checks
            .iter()
            .filter(|c| !c.ok)
            .map(|c| c.item.clone())
            .collect(),
    )
}

#[test]
fn verifier_catches_broken_toc_and_equations() {
    let spec = Spec::from_json(SPEC).unwrap();
    let plan = extras_plan("");
    let before = read(samples::build_extras());
    let (after, _) = run(&before, &spec, &plan);
    let doc = after.get_str("word/document.xml").unwrap();

    // 条目的字改了
    let bad = broken(
        &after,
        ">1.1 模型</w:t></w:r><w:r><w:tab/>",
        ">1.1 模形</w:t></w:r><w:r><w:tab/>",
    );
    assert_eq!(
        failed(&before, &bad, &spec, &plan).1,
        ["目录：条目和标题对得上"]
    );
    // 条目的级别改了
    let toc2 = doc.find(">1.2 数据</w:t></w:r><w:r><w:tab/>").unwrap();
    let style_at = doc[..toc2].rfind("<w:pStyle w:val=\"").unwrap();
    let old = &doc[style_at..doc[style_at..].find("/>").unwrap() + style_at + 2];
    let mut pkg = after.clone();
    let mut d = doc.clone();
    d.replace_range(
        style_at..style_at + old.len(),
        r#"<w:pStyle w:val="TOC1"/>"#,
    );
    pkg.set("word/document.xml", d.into_bytes());
    assert_eq!(
        failed(&before, &read(pkg), &spec, &plan).1,
        ["目录：条目和标题对得上"]
    );
    // 链接指错了
    let mark = doc.find(r#"w:anchor="_Toc9"#).unwrap();
    let name = &doc[mark + 10..mark + 10 + 13];
    let bad = broken(
        &after,
        &format!(r#"w:anchor="{name}""#),
        r#"w:anchor="_TocX""#,
    );
    assert_eq!(
        failed(&before, &bad, &spec, &plan).1,
        ["目录：链接和页码域"]
    );
    // 域代码收的级数不对
    let bad = broken(&after, r#"TOC \o "1-3""#, r#"TOC \o "1-2""#);
    assert!(
        failed(&before, &bad, &spec, &plan)
            .1
            .contains(&"目录：域代码".to_string())
    );
    // 少了一条（整段删掉）
    let p0 = doc[..toc2].rfind("<w:p>").unwrap();
    let p1 = p0 + doc[p0..].find("</w:p>").unwrap() + 6;
    let mut d = doc.clone();
    d.replace_range(p0..p1, "");
    let mut pkg = after.clone();
    pkg.set("word/document.xml", d.into_bytes());
    let (p, c) = failed(&before, &read(pkg), &spec, &plan);
    assert!(p.is_empty(), "{p:?}");
    assert!(c.contains(&"目录：条目和标题对得上".to_string()), "{c:?}");
    // 目录外面的字变了：保真查得出
    let bad = broken(&after, "模型写成下面几个式子。", "模型写成下面几个公式。");
    assert_eq!(failed(&before, &bad, &spec, &plan).0, ["正文文字变化"]);
    // 打开时更新域关了
    let mut pkg = after.clone();
    let s = after.get_str("word/settings.xml").unwrap();
    pkg.set(
        "word/settings.xml",
        s.replace(r#"<w:updateFields w:val="true"/>"#, "")
            .into_bytes(),
    );
    assert_eq!(
        failed(&before, &read(pkg), &spec, &plan).1,
        ["目录：打开时更新域"]
    );

    // 公式：靠右的制表位没了
    let bad = broken(
        &after,
        r#"<w:tab w:val="center" w:pos="4252"/><w:tab w:val="right" w:pos="8505"/>"#,
        r#"<w:tab w:val="center" w:pos="4252"/>"#,
    );
    assert_eq!(
        failed(&before, &bad, &spec, &plan).1,
        ["编号公式：公式居中、编号靠右"]
    );
    // 公式：编号前的制表符没了（空白不算字，保真不报；生效查得出）
    let bad = broken(
        &after,
        "<w:r><w:tab/></w:r><w:r><w:t xml:space=\"preserve\">（1.1）",
        "<w:r><w:t xml:space=\"preserve\">（1.1）",
    );
    assert_eq!(
        failed(&before, &bad, &spec, &plan).1,
        ["编号公式：公式居中、编号靠右"]
    );
    // 公式：编号的字改了
    let bad = broken(&after, "（1.1）", "（1.9）");
    let (p, c) = failed(&before, &bad, &spec, &plan);
    assert_eq!(p, ["正文文字变化"]);
    assert_eq!(c, ["编号公式：公式居中、编号靠右"]);
    // 公式：还是居中
    let at = doc.find("（1.1）").unwrap();
    let jc = doc[..at].rfind(r#"<w:jc w:val="left"/>"#).unwrap();
    let mut d = doc.clone();
    d.replace_range(jc..jc + 20, r#"<w:jc w:val="center"/>"#);
    let mut pkg = after.clone();
    pkg.set("word/document.xml", d.into_bytes());
    assert_eq!(
        failed(&before, &read(pkg), &spec, &plan).1,
        ["编号公式：公式居中、编号靠右"]
    );
}

#[test]
fn specs_without_the_new_items_read_and_write_as_before() {
    // 旧写法的 toc 照收，写回来还是对象
    let spec = Spec::from_json(r#"{ "name": "x", "toc": { "size_pt": 12 } }"#).unwrap();
    let v = serde_json::to_value(&spec).unwrap();
    assert_eq!(v["toc"]["size_pt"], 12.0);
    assert!(v["structure"].is_null() || v.get("structure").is_none());
    // 分级写的级别要在 1–9
    assert!(Spec::from_json(r#"{ "name": "x", "toc": [ { "level": 0 } ] }"#).is_err());
    assert!(
        Spec::from_json(r#"{ "name": "x", "structure": { "toc": { "depth": 10 } } }"#).is_err()
    );
}
