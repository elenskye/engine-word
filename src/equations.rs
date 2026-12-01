//! 公式编号（v0.4.0 Phase 5，`docs/decisions/0011`）：规范要求「公式居中、编号靠右」（`structure.equation_numbers`）时，
//! 单独一行的公式后面带「（3.5）」这类编号的段，加居中、靠右两个制表位，公式居中、编号靠到行最右。
//!
//! - 认哪些段：正文里（不在表格、文本框里）的一段，看得见的只有：公式（Word 公式、MathType 这类嵌入对象、图片），
//!   后面跟括号里的编号（「（3.5）」「(2-1)」「（公式 4.1）」，编号可以是域），中间、前后只隔着空白。
//!   独立公式段（`m:oMathPara`，Word 自己排）、编号在下一段的（隐藏段落标记）、表格排的都不算。计划能排除个别段。
//!   书签、批注的起止和批注标记不算看得见的东西。
//! - 改什么（站主 2026-12-01 定）：公式前面、公式和编号之间、编号后面的空白（空格、全角空格、原来的制表符）删掉，
//!   换成两个制表符；别的字一个不动，公式本身不动。段落上直接写：居中、靠右两个制表位（按这一节的版心宽度算，
//!   样式自带的别的制表位清掉）、左对齐、缩进都是 0。
//! - 认段落的办法排版器和核对器共用（`targets`，按排版前的文档）；改得对不对由 `verify_structure` 另外核对。

use regex::Regex;
use roxmltree::{Document, Node as RNode};

use crate::outline::Outline;
use crate::package::Package;
use crate::plan::Plan;
use crate::structure::{P_ORDER, StructReport};
use crate::toc::{at, at_mut, para_paths, text_of, width_at};
use crate::xml::{self, El, Node, escape_text};
use crate::{NS_M, NS_W, Result};

/// 编号：括号里的（可带「式」「公式」）数字，如 （3.5）、(2-1)、（公式4.17)、（A.1）
pub fn number_re() -> Regex {
    Regex::new(
        r"^[（(]\s*(?:公?式\s*)?(?:[A-Za-z]\s*[.．\-－–—]?\s*)?\d+(?:\s*[.．\-－–—]\s*\d+)*\s*[a-z]?\s*[)）]$",
    )
        .expect("正则")
}

/// 空白：空格、全角空格、不换行空格、制表符
pub fn is_blank(c: char) -> bool {
    c.is_whitespace() || c == '\u{3000}'
}

/// 一个编号公式段
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// 段落编号（排版前的）
    pub paragraph: usize,
    /// 编号（去掉前后空白）
    pub number: String,
}

/// 段落里的一样东西
#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Formula,
    Text(String),
    Tab,
    /// 段落里有别的看得见的东西（换行、符号、脚注引用……）：不是编号公式段
    Other,
}

fn is(n: &RNode, ns: &str, name: &str) -> bool {
    n.is_element() && n.tag_name().name() == name && n.tag_name().namespace() == Some(ns)
}

/// 段落拆成一串东西（只认简单的写法；有超链接、修订、内容控件这类包着的就是 Other）
pub fn tokens(p: RNode) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut depth = 0usize; // 域：开始以后、分隔符以前是代码
    let mut in_code = Vec::new();
    for c in p.children().filter(|c| c.is_element()) {
        let (ns, name) = (c.tag_name().namespace().unwrap_or(""), c.tag_name().name());
        match (ns, name) {
            (
                NS_W,
                "pPr" | "bookmarkStart" | "bookmarkEnd" | "proofErr" | "permStart" | "permEnd"
                | "commentRangeStart" | "commentRangeEnd",
            ) => {}
            (NS_M, "oMath") => out.push(Tok::Formula),
            (NS_W, "fldSimple") => {
                for r in c.children().filter(|r| is(r, NS_W, "r")) {
                    run_tokens(r, &mut out, &mut depth, &mut in_code);
                }
            }
            (NS_W, "r") => run_tokens(c, &mut out, &mut depth, &mut in_code),
            _ => out.push(Tok::Other),
        }
    }
    out
}

fn run_tokens(r: RNode, out: &mut Vec<Tok>, depth: &mut usize, in_code: &mut Vec<bool>) {
    for c in r.children().filter(|c| c.is_element()) {
        if c.tag_name().namespace() != Some(NS_W) {
            out.push(Tok::Other);
            continue;
        }
        match c.tag_name().name() {
            "rPr" | "instrText" | "lastRenderedPageBreak" | "softHyphen" | "commentReference" => {}
            "fldChar" => match c.attribute((NS_W, "fldCharType")) {
                Some("begin") => {
                    *depth += 1;
                    in_code.push(true);
                }
                Some("separate") => {
                    if let Some(x) = in_code.last_mut() {
                        *x = false;
                    }
                }
                Some("end") => {
                    *depth = depth.saturating_sub(1);
                    in_code.pop();
                }
                _ => {}
            },
            "t" if !in_code.last().copied().unwrap_or(false) => {
                out.push(Tok::Text(c.text().unwrap_or("").to_string()))
            }
            "t" => {}
            "tab" => out.push(Tok::Tab),
            "object" | "drawing" | "pict" => out.push(Tok::Formula),
            _ => out.push(Tok::Other),
        }
    }
}

fn blank_tok(t: &Tok) -> bool {
    match t {
        Tok::Tab => true,
        Tok::Text(s) => s.chars().all(is_blank),
        _ => false,
    }
}

/// 这串东西是不是「空白、公式、空白、编号、空白」：是就交回编号
pub fn number_of(toks: &[Tok]) -> Option<String> {
    let first = toks.iter().position(|t| *t == Tok::Formula)?;
    let last = toks.iter().rposition(|t| *t == Tok::Formula)?;
    if toks.contains(&Tok::Other)
        || !toks[..first].iter().all(blank_tok)
        || !toks[first..=last]
            .iter()
            .all(|t| *t == Tok::Formula || blank_tok(t))
    {
        return None;
    }
    let mut rest = String::new();
    for t in &toks[last + 1..] {
        match t {
            Tok::Text(s) => rest.push_str(s),
            Tok::Tab => rest.push('\t'),
            _ => return None,
        }
    }
    let number = rest.trim_matches(is_blank).to_string();
    (number_re().is_match(&number) && !number.contains('\t')).then_some(number)
}

/// 规范要排编号公式时，这份文档（排版前的）里要排哪些段、计划里说不排的有哪些。排版器和核对器共用。
pub fn targets(pkg: &Package, plan: &Plan, o: &Outline) -> Result<(Vec<Target>, Vec<usize>)> {
    let xml = pkg.get_str("word/document.xml")?;
    let doc = crate::verify::parse(&xml)?;
    let Some(body) = doc.descendants().find(|n| is(n, NS_W, "body")) else {
        return Ok((Vec::new(), Vec::new()));
    };
    let (mut yes, mut skipped) = (Vec::new(), Vec::new());
    for (i, p) in body.descendants().filter(|n| is(n, NS_W, "p")).enumerate() {
        let n = i + 1;
        let Some(info) = o.paragraphs.get(i) else {
            break;
        };
        if info.in_table || info.in_textbox || plan.is_protected(info.section) {
            continue;
        }
        let Some(number) = number_of(&tokens(p)) else {
            continue;
        };
        if plan.layout.skip_equations.contains(&n) {
            skipped.push(n);
        } else {
            yes.push(Target {
                paragraph: n,
                number,
            });
        }
    }
    Ok((yes, skipped))
}

/// 样式（连同它基于的）自带的制表位：要在段落上清掉，不然第一个制表符跳不到居中的位置
pub fn style_tabs(styles: &Document, id: Option<&str>) -> Vec<i64> {
    let mut out = Vec::new();
    let mut cur = id.map(String::from);
    for _ in 0..20 {
        let Some(sid) = cur else { break };
        let Some(st) = styles
            .descendants()
            .find(|n| is(n, NS_W, "style") && n.attribute((NS_W, "styleId")) == Some(sid.as_str()))
        else {
            break;
        };
        for t in st.descendants().filter(|n| is(n, NS_W, "tab")) {
            if t.attribute((NS_W, "val")) != Some("clear")
                && let Some(pos) = t.attribute((NS_W, "pos")).and_then(|v| v.parse().ok())
            {
                out.push(pos);
            }
        }
        cur = st
            .children()
            .find(|c| is(c, NS_W, "basedOn"))
            .and_then(|b| b.attribute((NS_W, "val")))
            .map(String::from);
    }
    out.sort();
    out.dedup();
    out
}

/// 默认段落样式的 ID
pub fn default_style(styles: &Document) -> Option<String> {
    styles
        .descendants()
        .find(|n| {
            is(n, NS_W, "style")
                && n.attribute((NS_W, "type")) == Some("paragraph")
                && n.attribute((NS_W, "default")) == Some("1")
        })
        .and_then(|n| n.attribute((NS_W, "styleId")).map(String::from))
}

// ---------- 改 ----------

fn q(w: &str, local: &str) -> String {
    format!("{w}:{local}")
}

/// 段落里一样东西在树里的位置：(段落的第几个子元素, 在 run 里的第几个子元素)
#[derive(Clone, Copy, Debug)]
struct Loc {
    child: usize,
    inner: Option<usize>,
}

/// 和 `tokens` 一样的拆法，在可编辑的树上，带位置
fn el_tokens(p: &El, w: &str, m: &str) -> Vec<(Tok, Loc)> {
    let mut out = Vec::new();
    let mut in_code: Vec<bool> = Vec::new();
    for (i, n) in p.children.iter().enumerate() {
        let Node::El(c) = n else { continue };
        let loc = |inner| Loc { child: i, inner };
        if c.prefix() == m && c.local() == "oMath" {
            out.push((Tok::Formula, loc(None)));
            continue;
        }
        if c.prefix() != w {
            out.push((Tok::Other, loc(None)));
            continue;
        }
        match c.local() {
            "pPr" | "bookmarkStart" | "bookmarkEnd" | "proofErr" | "permStart" | "permEnd"
            | "commentRangeStart" | "commentRangeEnd" => {}
            "r" => {
                for (j, x) in c.children.iter().enumerate() {
                    let Node::El(x) = x else { continue };
                    if x.prefix() != w {
                        out.push((Tok::Other, loc(Some(j))));
                        continue;
                    }
                    match x.local() {
                        "rPr"
                        | "instrText"
                        | "lastRenderedPageBreak"
                        | "softHyphen"
                        | "commentReference" => {}
                        "fldChar" => match x.attr(&q(w, "fldCharType")) {
                            Some("begin") => in_code.push(true),
                            Some("separate") => {
                                if let Some(v) = in_code.last_mut() {
                                    *v = false;
                                }
                            }
                            Some("end") => {
                                in_code.pop();
                            }
                            _ => {}
                        },
                        "t" if !in_code.last().copied().unwrap_or(false) => {
                            out.push((Tok::Text(text_of(x)), loc(Some(j))))
                        }
                        "t" => {}
                        "tab" => out.push((Tok::Tab, loc(Some(j)))),
                        "object" | "drawing" | "pict" => out.push((Tok::Formula, loc(Some(j)))),
                        _ => out.push((Tok::Other, loc(Some(j)))),
                    }
                }
            }
            // 简单域里的编号：不拆开改，前后的空白在外面
            "fldSimple" => {
                let mut t = String::new();
                for r in c.els().filter(|r| r.local() == "r") {
                    for x in r.els().filter(|x| x.local() == "t") {
                        t.push_str(&text_of(x));
                    }
                }
                out.push((
                    Tok::Text(t),
                    Loc {
                        child: i,
                        inner: None,
                    },
                ));
            }
            _ => out.push((Tok::Other, loc(None))),
        }
    }
    out
}

fn el_at(p: &mut El, loc: Loc) -> Option<&mut El> {
    let Node::El(c) = p.children.get_mut(loc.child)? else {
        return None;
    };
    match loc.inner {
        None => Some(c),
        Some(j) => match c.children.get_mut(j)? {
            Node::El(x) => Some(x),
            Node::Raw(_) => None,
        },
    }
}

fn set_text(t: &mut El, text: &str) {
    t.children = vec![Node::Raw(escape_text(text))];
}

/// 改一段：删掉空白、加两个制表符。交回 false 表示这段和认的时候对不上（没改）。
fn retab(p: &mut El, w: &str, m: &str) -> bool {
    let toks = el_tokens(p, w, m);
    let only: Vec<Tok> = toks.iter().map(|(t, _)| t.clone()).collect();
    if number_of(&only).is_none() {
        return false;
    }
    let first = only.iter().position(|t| *t == Tok::Formula).expect("公式");
    let last = only.iter().rposition(|t| *t == Tok::Formula).expect("公式");
    // 编号头尾在哪一样东西里
    let num_first = (last + 1..only.len())
        .find(|i| matches!(&only[*i], Tok::Text(s) if !s.chars().all(is_blank)))
        .expect("编号");
    let num_last = (last + 1..only.len())
        .rfind(|i| matches!(&only[*i], Tok::Text(s) if !s.chars().all(is_blank)))
        .expect("编号");
    // 从后往前删，位置不乱：编号后面的空白、编号前后的空白、公式和编号之间的、公式前面的
    let mut removals: Vec<Loc> = Vec::new();
    for (i, (t, loc)) in toks.iter().enumerate().rev() {
        let gap = i < first || (i > last && i < num_first) || i > num_last;
        if !gap {
            continue;
        }
        match t {
            Tok::Tab => removals.push(*loc),
            Tok::Text(s) if s.chars().all(is_blank) && loc.inner.is_some() => removals.push(*loc),
            _ => {}
        }
    }
    // 编号那几样自己头尾的空白
    for (i, trim_start) in [(num_last, false), (num_first, true)] {
        let (Tok::Text(s), loc) = &toks[i] else {
            continue;
        };
        if loc.inner.is_none() {
            continue; // 简单域里的不动（编号前后的空白在外面已经删了）
        }
        let new = if trim_start {
            s.trim_start_matches(is_blank)
        } else {
            s.trim_end_matches(is_blank)
        };
        let new = if num_first == num_last {
            new.trim_matches(is_blank)
        } else {
            new
        };
        if new != s
            && let Some(t) = el_at(p, *loc)
        {
            set_text(t, new);
        }
    }
    let mut emptied = Vec::new();
    for loc in removals {
        let Node::El(c) = &mut p.children[loc.child] else {
            continue;
        };
        if let Some(j) = loc.inner {
            c.children.remove(j);
            // 只剩 run 属性的 run 一起删掉
            if c.els().all(|x| x.local() == "rPr") && !emptied.contains(&loc.child) {
                emptied.push(loc.child);
            }
        }
    }
    emptied.sort_unstable();
    for i in emptied.into_iter().rev() {
        p.children.remove(i);
    }
    // 加制表符：公式后面、公式前面（先后面，前面的位置不变）
    let toks = el_tokens(p, w, m);
    let first = toks
        .iter()
        .position(|(t, _)| *t == Tok::Formula)
        .expect("公式");
    let last = toks
        .iter()
        .rposition(|(t, _)| *t == Tok::Formula)
        .expect("公式");
    let tab_run = || {
        let mut r = El::new(q(w, "r"));
        r.children.push(Node::El(El::new(q(w, "tab"))));
        Node::El(r)
    };
    for (loc, after) in [(toks[last].1, true), (toks[first].1, false)] {
        match loc.inner {
            Some(j) => {
                if let Node::El(c) = &mut p.children[loc.child] {
                    c.children
                        .insert(j + usize::from(after), Node::El(El::new(q(w, "tab"))));
                }
            }
            None => p.children.insert(loc.child + usize::from(after), tab_run()),
        }
    }
    true
}

/// 段落上直接写：居中、靠右两个制表位（样式自带的别的清掉）、左对齐、缩进 0
fn set_layout(p: &mut El, w: &str, width: i64, clear: &[i64]) {
    let (center, right) = (width / 2, width);
    let ppr = p.ensure_child(&q(w, "pPr"), w, &["pPr"]);
    let mut tabs = El::new(q(w, "tabs"));
    let mut stops: Vec<(i64, &str)> = clear
        .iter()
        .filter(|x| **x != center && **x != right)
        .map(|x| (*x, "clear"))
        .collect();
    stops.push((center, "center"));
    stops.push((right, "right"));
    stops.sort();
    for (pos, val) in stops {
        tabs.children.push(Node::El(
            El::new(q(w, "tab"))
                .with_attr(&q(w, "val"), val)
                .with_attr(&q(w, "pos"), &pos.to_string()),
        ));
    }
    ppr.put_child(tabs, w, P_ORDER);
    let mut ind = El::new(q(w, "ind"));
    for k in [
        "left",
        "leftChars",
        "right",
        "rightChars",
        "firstLine",
        "firstLineChars",
    ] {
        ind.set_attr(&q(w, k), "0");
    }
    ppr.put_child(ind, w, P_ORDER);
    ppr.put_child(
        El::new(q(w, "jc")).with_attr(&q(w, "val"), "left"),
        w,
        P_ORDER,
    );
}

/// 排编号公式（排版前的段落编号，目录插段落之前做）
pub(crate) fn apply(
    doc: &mut xml::XmlDoc,
    w: &str,
    pkg: &Package,
    plan: &Plan,
    o: &Outline,
    rep: &mut StructReport,
) -> Result<()> {
    let (list, skipped) = targets(pkg, plan, o)?;
    rep.equations_skipped = skipped;
    if list.is_empty() {
        rep.notes
            .push("规范要排编号公式，文档里没找到「公式 + 括号里的编号」单独一行的段".into());
        return Ok(());
    }
    let sx = pkg.get_str("word/styles.xml").unwrap_or_default();
    let sdoc = crate::verify::parse(&sx).ok();
    let default = sdoc.as_ref().and_then(default_style);
    let m = doc.prefix_of(NS_M).unwrap_or_else(|| "m".into());
    let pstyle = q(w, "pStyle");
    let body = doc
        .root
        .child_mut(&q(w, "body"))
        .ok_or_else(|| crate::Error::Missing("word/document.xml 的 body".into()))?;
    let paths = para_paths(body, w);
    for t in list {
        let path = &paths[t.paragraph - 1];
        let width = width_at(body, w, path[0]);
        let sid = at(body, path)
            .and_then(|p| p.child(&q(w, "pPr")))
            .and_then(|pp| pp.child(&pstyle))
            .and_then(|s| s.attr(&q(w, "val")))
            .map(String::from)
            .or(default.clone());
        let clear = sdoc
            .as_ref()
            .map(|d| style_tabs(d, sid.as_deref()))
            .unwrap_or_default();
        let p = at_mut(body, path).expect("段落");
        if retab(p, w, &m) {
            set_layout(p, w, width, &clear);
            rep.equations.push(t.paragraph);
        } else {
            rep.notes
                .push(format!("第 {} 段像编号公式，但拆不开，没有动", t.paragraph));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let re = number_re();
        for ok in [
            "（3.5）",
            "(2-1)",
            "（公式4.17)",
            "（ 3.5 ）",
            "(A.1)",
            "（式 2.3）",
            "(12)",
        ] {
            assert!(re.is_match(ok), "{ok}");
        }
        for bad in ["(a)", "（见表 3）", "3.5", "（3.5）。", "(x+1)"] {
            assert!(!re.is_match(bad), "{bad}");
        }
    }

    #[test]
    fn shapes() {
        use Tok::*;
        let t = |s: &str| Text(s.into());
        assert_eq!(
            number_of(&[t("   "), Formula, t("      （3.5）")]),
            Some("（3.5）".into())
        );
        assert_eq!(
            number_of(&[Tab, Formula, Tab, t("("), t("5.1"), t(")")]),
            Some("(5.1)".into())
        );
        assert_eq!(
            number_of(&[Formula, t(" 和 "), Formula, t("（4.8）")]),
            None
        );
        assert_eq!(number_of(&[t("设"), Formula, t("（4.8）")]), None);
        assert_eq!(number_of(&[Formula, t("（4.8）"), Other]), None);
        assert_eq!(number_of(&[t("（4.8）")]), None);
    }
}
