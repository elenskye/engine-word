//! 独立校验器：用 roxmltree（与排版器不同的解析器）抽取文档内容与结构，比较排版前后。
//! 「只改格式」意味着：各故事部件的文字、删除文字、域代码、公式文字逐字相同；结构计数与 ID 相同；
//! 不该动的部件（图片、数据部件、关系、内容类型等）逐字节相同。
//!
//! 从 Pith docx-engine 搬来（v0.2.0）：这一版只有抽取和比对（`snapshot`、`compare`、`may_change`）；
//! 核对规范是否生效（`check_spec` 等）跟排版一起在 v0.4 搬。

use std::collections::BTreeMap;

use roxmltree::{Document, Node, ParsingOptions};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::package::{Package, relationships, story_parts};
use crate::{Error, NS_A, NS_M, NS_V, NS_W, Result};

const NS_MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";

/// 统计的结构：(命名空间, 元素名, 报告用中文名)
const COUNTED: &[(&str, &str, &str)] = &[
    (NS_W, "p", "段落"),
    (NS_W, "tbl", "表格"),
    (NS_W, "tr", "表格行"),
    (NS_W, "tc", "单元格"),
    (NS_W, "drawing", "DrawingML 对象"),
    (NS_W, "pict", "VML 对象"),
    (NS_A, "blip", "图片引用"),
    (NS_V, "imagedata", "VML 图片"),
    (NS_M, "oMath", "公式"),
    (NS_M, "oMathPara", "独立公式段"),
    (NS_W, "fldSimple", "简单域"),
    (NS_W, "footnoteReference", "脚注引用"),
    (NS_W, "endnoteReference", "尾注引用"),
    (NS_W, "footnote", "脚注"),
    (NS_W, "endnote", "尾注"),
    (NS_W, "comment", "批注"),
    (NS_W, "commentReference", "批注引用"),
    (NS_W, "commentRangeStart", "批注范围"),
    (NS_W, "bookmarkStart", "书签"),
    (NS_W, "hyperlink", "超链接"),
    (NS_W, "sdt", "内容控件"),
    (NS_W, "ins", "修订：插入"),
    (NS_W, "del", "修订：删除"),
    (NS_W, "moveFrom", "修订：移出"),
    (NS_W, "moveTo", "修订：移入"),
    (NS_W, "sectPr", "分节"),
    (NS_W, "txbxContent", "文本框"),
    (NS_W, "numPr", "列表编号"),
    (NS_W, "object", "嵌入对象"),
    (NS_W, "altChunk", "外部内容块"),
    (NS_MC, "AlternateContent", "兼容替代内容"),
];

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Story {
    pub text: String,
    pub deleted: String,
    pub field_codes: Vec<String>,
    pub math: String,
    pub counts: BTreeMap<String, usize>,
    pub ids: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Snapshot {
    pub stories: BTreeMap<String, Story>,
    /// 部件名 → SHA-256
    pub parts: BTreeMap<String, String>,
    pub rels: BTreeMap<String, Vec<(String, String, String, String)>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Problem {
    pub part: String,
    pub kind: String,
    pub detail: String,
}

fn parse(s: &str) -> Result<Document<'_>> {
    Document::parse_with_options(
        s,
        ParsingOptions {
            allow_dtd: true,
            ..ParsingOptions::default()
        },
    )
    .map_err(Error::damaged)
}

fn is(n: &Node, ns: &str, name: &str) -> bool {
    n.is_element() && n.tag_name().name() == name && n.tag_name().namespace() == Some(ns)
}

fn wattr<'a>(n: &Node<'a, 'a>, name: &str) -> Option<&'a str> {
    n.attribute((NS_W, name))
}

struct Walk {
    story: Story,
    fields: Vec<String>,
}

impl Walk {
    fn id(&mut self, key: &str, v: impl Into<String>) {
        self.story
            .ids
            .entry(key.to_string())
            .or_default()
            .push(v.into());
    }

    fn node(&mut self, n: Node) {
        for c in n.children().filter(|c| c.is_element()) {
            let name = c.tag_name().name();
            let ns = c.tag_name().namespace().unwrap_or("");
            for (cns, cname, label) in COUNTED {
                if ns == *cns && name == *cname {
                    *self.story.counts.entry(label.to_string()).or_default() += 1;
                }
            }
            let parent_is_run = is(&n, NS_W, "r");
            match (ns, name) {
                (NS_W, "t") => self.story.text.push_str(c.text().unwrap_or("")),
                (NS_W, "delText") => self.story.deleted.push_str(c.text().unwrap_or("")),
                (NS_W, "instrText") => {
                    if let Some(top) = self.fields.last_mut() {
                        top.push_str(c.text().unwrap_or(""));
                    }
                }
                (NS_W, "tab") if parent_is_run => self.story.text.push('\t'),
                (NS_W, "br") | (NS_W, "cr") if parent_is_run => self.story.text.push('\n'),
                (NS_W, "noBreakHyphen") => self.story.text.push('\u{2011}'),
                (NS_W, "softHyphen") => self.story.text.push('\u{ad}'),
                (NS_W, "sym") => self
                    .story
                    .text
                    .push_str(&format!("[sym {}]", wattr(&c, "char").unwrap_or(""))),
                (NS_M, "t") => self.story.math.push_str(c.text().unwrap_or("")),
                (NS_W, "fldChar") => match wattr(&c, "fldCharType") {
                    Some("begin") => {
                        self.fields.push(String::new());
                        *self.story.counts.entry("复杂域".into()).or_default() += 1;
                    }
                    Some("end") => {
                        if let Some(code) = self.fields.pop() {
                            self.story.field_codes.push(code.trim().to_string());
                        }
                    }
                    _ => {}
                },
                (NS_W, "fldSimple") => self
                    .story
                    .field_codes
                    .push(wattr(&c, "instr").unwrap_or("").trim().to_string()),
                (NS_W, "bookmarkStart") => self.id("书签", wattr(&c, "name").unwrap_or("")),
                (NS_W, "tag") => self.id("内容控件 tag", wattr(&c, "val").unwrap_or("")),
                (NS_W, "hyperlink") => {
                    let target = c
                        .attribute((
                            "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                            "id",
                        ))
                        .map(|s| format!("rel:{s}"));
                    self.id(
                        "超链接",
                        target
                            .or_else(|| wattr(&c, "anchor").map(|a| format!("#{a}")))
                            .unwrap_or_default(),
                    );
                }
                (NS_A, "blip") => self.id(
                    "图片",
                    c.attribute((
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                        "embed",
                    ))
                    .unwrap_or(""),
                ),
                (NS_W, "footnoteReference")
                | (NS_W, "endnoteReference")
                | (NS_W, "commentReference") => self.id(name, wattr(&c, "id").unwrap_or("")),
                (NS_W, "numPr") => {
                    let get = |k: &str| {
                        c.children()
                            .find(|x| is(x, NS_W, k))
                            .and_then(|x| wattr(&x, "val"))
                            .unwrap_or("")
                            .to_string()
                    };
                    self.id("列表", format!("{}:{}", get("numId"), get("ilvl")));
                }
                _ => {}
            }
            self.node(c);
            if ns == NS_W && name == "p" {
                self.story.text.push('\n');
            }
        }
    }
}

pub fn story_of(xml: &str) -> Result<Story> {
    let doc = parse(xml)?;
    let mut w = Walk {
        story: Story::default(),
        fields: Vec::new(),
    };
    w.node(doc.root());
    Ok(w.story)
}

pub fn snapshot(pkg: &Package) -> Result<Snapshot> {
    let mut snap = Snapshot::default();
    for name in pkg.names() {
        let bytes = pkg.get(name).unwrap_or(&[]);
        snap.parts
            .insert(name.to_string(), hex(&Sha256::digest(bytes)));
        if name.ends_with(".rels") {
            snap.rels.insert(name.to_string(), relationships(pkg, name));
        }
    }
    for part in story_parts(pkg) {
        snap.stories
            .insert(part.clone(), story_of(&pkg.get_str(&part)?)?);
    }
    Ok(snap)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// 排版可以改的部件；其余部件必须逐字节不变。
pub fn may_change(part: &str) -> bool {
    matches!(
        part,
        "word/document.xml"
            | "word/styles.xml"
            | "word/settings.xml"
            | "word/footnotes.xml"
            | "word/endnotes.xml"
            | "word/stylesWithEffects.xml"
    ) || (part.starts_with("word/header") && part.ends_with(".xml"))
        || (part.starts_with("word/footer") && part.ends_with(".xml"))
}

fn first_diff(a: &str, b: &str) -> String {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    let i = ac
        .iter()
        .zip(&bc)
        .position(|(x, y)| x != y)
        .unwrap_or(ac.len().min(bc.len()));
    let from = i.saturating_sub(12);
    let snip = |v: &[char]| {
        v[from.min(v.len())..(i + 12).min(v.len())]
            .iter()
            .collect::<String>()
            .replace('\n', "⏎")
    };
    format!(
        "第 {i} 个字符起不同：原「{}」→ 现「{}」",
        snip(&ac),
        snip(&bc)
    )
}

pub fn compare(before: &Snapshot, after: &Snapshot) -> Vec<Problem> {
    let mut out = Vec::new();
    let mut push = |part: &str, kind: &str, detail: String| {
        out.push(Problem {
            part: part.to_string(),
            kind: kind.to_string(),
            detail,
        })
    };
    for (name, hash) in &before.parts {
        match after.parts.get(name) {
            None => push(name, "部件丢失", "排版后的文档里没有这个部件".into()),
            Some(h) if h != hash && !may_change(name) => {
                push(name, "部件被改动", "这个部件不该被排版改动".into())
            }
            _ => {}
        }
    }
    for name in after
        .parts
        .keys()
        .filter(|n| !before.parts.contains_key(*n))
    {
        push(name, "新增部件", "排版前没有这个部件".into());
    }
    for (name, rels) in &before.rels {
        if after.rels.get(name) != Some(rels) {
            push(name, "关系变化", "部件之间的引用关系变了".into());
        }
    }
    for (part, b) in &before.stories {
        let Some(a) = after.stories.get(part) else {
            push(part, "故事丢失", "正文 / 脚注 / 页眉等部件不见了".into());
            continue;
        };
        if a.text != b.text {
            push(part, "正文文字变化", first_diff(&b.text, &a.text));
        }
        if a.deleted != b.deleted {
            push(part, "修订删除文字变化", first_diff(&b.deleted, &a.deleted));
        }
        if a.math != b.math {
            push(part, "公式文字变化", first_diff(&b.math, &a.math));
        }
        if a.field_codes != b.field_codes {
            push(
                part,
                "域代码变化",
                format!(
                    "原 {} 个 → 现 {} 个",
                    b.field_codes.len(),
                    a.field_codes.len()
                ),
            );
        }
        for (k, v) in &b.counts {
            let n = a.counts.get(k).copied().unwrap_or(0);
            if n != *v {
                push(part, "结构数量变化", format!("{k}：{v} → {n}"));
            }
        }
        for (k, v) in &a.counts {
            if !b.counts.contains_key(k) {
                push(part, "结构数量变化", format!("{k}：0 → {v}"));
            }
        }
        for (k, v) in &b.ids {
            if a.ids.get(k) != Some(v) {
                push(part, "标识变化", format!("{k} 不一致"));
            }
        }
    }
    out
}
