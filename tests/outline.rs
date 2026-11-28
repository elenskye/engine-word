//! 结构摘要、纯文字、快照、计划预览：和 Pith docx-engine 的对照逐字段一样（`tests/fixtures/baseline/`）；
//! 另搬了 Pith `tests/outline.rs` 里不靠排版器的两个测试。只用合成文档。

#![cfg(feature = "samples")]

use engine_word::package::Package;
use engine_word::plan::Plan;
use engine_word::{Document, Error, outline, samples, verify};
use serde_json::{Value, json};

/// Pith `tests/outline.rs` 里的计划，对照也是用它生成的
const PLAN: &str = r#"{
  "style_map": { "Normal (Web)": "Normal", "p1": "Normal" },
  "paragraph_rules": [ { "pattern": "^(图|表)\\s*\\d+(\\s|：)", "max_chars": 40, "style": "caption" } ],
  "protect_sections": [1]
}"#;

fn baseline(name: &str) -> Value {
    let text = match name {
        "sample" => include_str!("fixtures/baseline/sample.json"),
        "real-like" => include_str!("fixtures/baseline/real-like.json"),
        "thesis-like" => include_str!("fixtures/baseline/thesis-like.json"),
        _ => panic!("没有 {name} 的对照"),
    };
    serde_json::from_str(text).unwrap()
}

fn read_back(pkg: &Package) -> Package {
    Package::read(&pkg.write().unwrap()).unwrap()
}

#[test]
fn outline_text_snapshot_and_preview_match_pith() {
    let plan = Plan::from_json(PLAN).unwrap();
    for (name, pkg) in samples::all() {
        let base = baseline(name);
        let pkg = read_back(&pkg);
        let o = outline::read(&pkg).unwrap();
        assert_eq!(
            serde_json::to_value(&o).unwrap(),
            base["outline"],
            "{name}：outline"
        );
        assert_eq!(
            json!(outline::doc_text(&pkg).unwrap()),
            base["doc_text"],
            "{name}：doc_text"
        );
        let snap = verify::snapshot(&pkg).unwrap();
        assert_eq!(
            serde_json::to_value(&snap).unwrap(),
            base["snapshot"],
            "{name}：snapshot"
        );
        assert_eq!(
            serde_json::to_value(outline::preview(&o, &plan)).unwrap(),
            base["preview"],
            "{name}：preview"
        );
        let again = verify::snapshot(&read_back(&pkg)).unwrap();
        assert_eq!(
            serde_json::to_value(verify::compare(&snap, &again)).unwrap(),
            base["compare_roundtrip"],
            "{name}：compare"
        );
    }
}

#[test]
fn document_methods_are_the_same_functions() {
    let bytes = samples::build().write().unwrap();
    let doc = Document::open(&bytes).unwrap();
    let pkg = Package::read(&bytes).unwrap();
    assert_eq!(
        serde_json::to_value(doc.outline().unwrap()).unwrap(),
        serde_json::to_value(outline::read(&pkg).unwrap()).unwrap()
    );
    assert_eq!(doc.text().unwrap(), outline::doc_text(&pkg).unwrap());
    assert_eq!(
        serde_json::to_value(doc.snapshot().unwrap()).unwrap(),
        serde_json::to_value(verify::snapshot(&pkg).unwrap()).unwrap()
    );
}

#[test]
fn compare_names_what_changed() {
    let before = read_back(&samples::build());
    let mut after = before.clone();
    let xml = after
        .get_str("word/document.xml")
        .unwrap()
        .replace("三种测量方法", "四种测量方法");
    after.set("word/document.xml", xml.into_bytes());
    after.set("word/media/image1.png", vec![1, 2, 3]);
    let problems = verify::compare(
        &verify::snapshot(&before).unwrap(),
        &verify::snapshot(&after).unwrap(),
    );
    let kinds: Vec<(&str, &str)> = problems
        .iter()
        .map(|p| (p.part.as_str(), p.kind.as_str()))
        .collect();
    assert!(
        kinds.contains(&("word/document.xml", "正文文字变化")),
        "{kinds:?}"
    );
    assert!(
        kinds.contains(&("word/media/image1.png", "部件被改动")),
        "{kinds:?}"
    );
    // document.xml 本身可以改（排版会改它），只报文字
    assert!(!kinds.contains(&("word/document.xml", "部件被改动")));
    assert!(verify::may_change("word/header3.xml") && !verify::may_change("word/media/image1.png"));
}

/// 搬自 Pith `tests/outline.rs::outline_of_real_like_document`
#[test]
fn outline_of_real_like_document() {
    let o = outline::read(&read_back(&samples::build_real_like())).unwrap();
    assert_eq!(o.sections.len(), 2);
    assert_eq!(o.default_style.to_lowercase(), "normal");
    // 封面在第 1 节，分节符所在的段落也算第 1 节
    assert_eq!(o.paragraphs.iter().filter(|p| p.section == 1).count(), 4);
    assert!(o.sections[0].opening[0].starts_with("某某大学"));
    let web = o
        .styles
        .iter()
        .find(|s| s.name == "Normal (Web)")
        .expect("Normal (Web)");
    assert_eq!(web.count, 3);
    assert!(web.samples.iter().any(|s| s.starts_with("图1")));
    let h1 = o.paragraphs.iter().find(|p| p.text == "1 引言").unwrap();
    assert_eq!(h1.outline_level, Some(1));
    let caption = o
        .paragraphs
        .iter()
        .find(|p| p.text.starts_with("图1"))
        .unwrap();
    assert_eq!(caption.align.as_deref(), Some("center"));
    // Letter 纸
    assert_eq!(
        (o.sections[1].width_twips, o.sections[1].height_twips),
        (12240, 15840)
    );
}

/// 搬自 Pith `tests/outline.rs::requirement_document_text`
#[test]
fn requirement_document_text() {
    let text = outline::doc_text(&read_back(&samples::build())).unwrap();
    assert!(text.lines().count() > 10);
    assert!(text.contains(" | "), "表格按行、单元格用竖线隔开：{text}");
}

#[test]
fn bad_plans_are_bad_spec() {
    for bad in [
        r#"{ "protect_sections": [0] }"#,
        r#"{ "paragraph_rules": [ { "pattern": "(", "style": "caption" } ] }"#,
        r#"{ "nope": 1 }"#,
    ] {
        let e = Plan::from_json(bad).unwrap_err();
        assert!(matches!(e, Error::BadSpec(_)), "{e:?}");
        assert_eq!(e.kind(), "bad_spec");
        assert!(e.to_string().starts_with("排版计划有误："), "{e}");
    }
}
