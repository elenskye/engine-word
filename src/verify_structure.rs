//! 结构类排版的独立核对（v0.2 W4）：与 `structure`（quick-xml 的可编辑树）分开，用 roxmltree 重新读排版后的文档。
//!
//! 从 Pith docx-engine 搬，分两期：v0.4.0 Phase 2 先搬格式排版也要的（保真比对、子元素顺序），规范里有结构类要求时
//! 报 `Unsupported`；结构类改动的放行（新页眉页脚部件、分界处的分节符）和逐项生效核对在 Phase 3 搬。

use std::collections::BTreeMap;

use roxmltree::{Document, ParsingOptions};

use crate::package::Package;
use crate::plan::Plan;
use crate::spec::Spec;
use crate::structure;
use crate::verify::{self, Check, Problem};
use crate::{Error, NS_W, Result};

const DOC: &str = "word/document.xml";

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

fn unsupported() -> Error {
    Error::Unsupported("规范里有结构类要求（页眉、页码、三线表等），引擎这一版还核对不了".into())
}

/// 保真核对：结构类排版允许的那几种改动放行，其余照旧。
pub fn compare(
    before: &Package,
    after: &Package,
    spec: &Spec,
    _plan: &Plan,
) -> Result<Vec<Problem>> {
    let (sb, sa) = (verify::snapshot(before)?, verify::snapshot(after)?);
    let mut problems = verify::compare(&sb, &sa);
    problems.extend(order_problems(before, after));
    if spec.structure.is_empty() {
        return Ok(problems);
    }
    Err(unsupported())
}

// ---------- 子元素顺序 ----------

const BORDER_ORDER: &[&str] = &[
    "top", "left", "start", "bottom", "right", "end", "insideH", "insideV", "tl2br", "tr2bl",
];

/// 这些元素的子元素有规定的先后顺序，排错了 Word 会说文件损坏。数一数各类元素里顺序不对的有几个。
fn order_violations(pkg: &Package) -> BTreeMap<&'static str, usize> {
    let tables: [(&'static str, &[&str]); 7] = [
        ("sectPr", structure::SECT_ORDER),
        ("pPr", structure::P_ORDER),
        ("tblPr", structure::TBLPR_ORDER),
        ("tcPr", structure::TCPR_ORDER),
        ("tblBorders", BORDER_ORDER),
        ("tcBorders", BORDER_ORDER),
        ("footnotePr", structure::FTNPR_ORDER),
    ];
    let mut out = BTreeMap::new();
    let mut scan = |xml: &str, root_order: Option<(&'static str, &[&str])>| {
        let Ok(doc) = parse(xml) else { return };
        for n in doc
            .descendants()
            .filter(|n| n.is_element() && n.tag_name().namespace() == Some(NS_W))
        {
            let name = n.tag_name().name();
            let Some((label, order)) = tables
                .iter()
                .find(|(k, _)| *k == name)
                .copied()
                .or(root_order.filter(|(k, _)| *k == name))
            else {
                continue;
            };
            let ranks: Vec<usize> = n
                .children()
                .filter(|c| c.is_element() && c.tag_name().namespace() == Some(NS_W))
                .filter_map(|c| order.iter().position(|o| *o == c.tag_name().name()))
                .collect();
            if ranks.windows(2).any(|w| w[0] > w[1]) {
                *out.entry(label).or_default() += 1;
            }
        }
    };
    if let Ok(x) = pkg.get_str(DOC) {
        scan(&x, None);
    }
    if let Ok(x) = pkg.get_str("word/settings.xml") {
        scan(&x, Some(("settings", structure::SETTINGS_ORDER)));
    }
    out
}

/// 排版后子元素顺序不对的元素比排版前多了：是排版器写错了位置（原文档里本来就有的不算）
fn order_problems(before: &Package, after: &Package) -> Vec<Problem> {
    let (b, a) = (order_violations(before), order_violations(after));
    a.iter()
        .filter(|(k, n)| **n > b.get(*k).copied().unwrap_or(0))
        .map(|(k, n)| Problem {
            part: if *k == "settings" || *k == "footnotePr" {
                "word/settings.xml".into()
            } else {
                DOC.into()
            },
            kind: "元素顺序不对".into(),
            detail: format!(
                "{k} 里子元素顺序不合规定的有 {n} 处（排版前 {} 处），Word 可能打不开",
                b.get(k).copied().unwrap_or(0)
            ),
        })
        .collect()
}

/// 结构类要求逐项核对。`before` 用来推出预期（哪些表格该排），`after` 是排版结果。
pub fn check(_before: &Package, _after: &Package, spec: &Spec, _plan: &Plan) -> Result<Vec<Check>> {
    if spec.structure.is_empty() {
        return Ok(Vec::new());
    }
    Err(unsupported())
}
