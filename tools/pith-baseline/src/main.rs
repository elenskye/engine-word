//! 用 Pith 的 docx-engine 生成对照（engine-word v0.2.0 Phase 1、v0.4.0 Phase 1）。
//!
//!   pith-baseline samples <输出目录>            样本：fixture 的三种，写 <名字>.json
//!   pith-baseline real <输入目录> <输出目录>     真实副本：目录下所有 .docx（递归），按相对路径写 <路径>.json
//!   pith-baseline format <cases.json> <输出目录> 排版（v0.4）：每个用例写 <名字>.json、.docx（排出的文件）、.md（报告）
//!
//! 每份对照：整份文件和各部件（解压后）的 SHA-256、读进来不改直接写回的 SHA-256、
//! outline 的 JSON、doc_text、verify 的 snapshot、写回前后 compare 的结果，
//! 以及用 Pith `tests/outline.rs` 里那份计划（`PLAN`）跑的 `outline::preview`。

use std::path::{Path, PathBuf};

use docx_engine::package::Package;
use docx_engine::plan::Plan;
use docx_engine::spec::Spec;
use docx_engine::{checks, fixture, format, outline, report, verify};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Pith `tests/outline.rs` 里的计划
const PLAN: &str = r#"{
  "style_map": { "Normal (Web)": "Normal", "p1": "Normal" },
  "paragraph_rules": [ { "pattern": "^(图|表)\\s*\\d+(\\s|：)", "max_chars": 40, "style": "caption" } ],
  "protect_sections": [1]
}"#;

fn hex(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

fn baseline(bytes: &[u8]) -> Value {
    let pkg = match Package::read(bytes) {
        Ok(p) => p,
        Err(e) => return json!({ "sha256": hex(bytes), "error": e.to_string() }),
    };
    let parts: Vec<Value> = pkg
        .entries
        .iter()
        .map(|e| json!([e.name, hex(&e.data)]))
        .collect();
    let written = pkg.write().expect("写回");
    let again = Package::read(&written).expect("读回");
    let same_parts = again.entries.len() == pkg.entries.len()
        && again
            .entries
            .iter()
            .zip(&pkg.entries)
            .all(|(a, b)| a.name == b.name && a.data == b.data);
    let ok_or_err = |r: Result<Value, docx_engine::Error>| {
        r.unwrap_or_else(|e| json!({ "error": e.to_string() }))
    };
    let snap_before = verify::snapshot(&pkg);
    let compare = match (&snap_before, verify::snapshot(&again)) {
        (Ok(a), Ok(b)) => serde_json::to_value(verify::compare(a, &b)).unwrap(),
        _ => json!({ "error": "snapshot 失败" }),
    };
    json!({
        "sha256": hex(bytes),
        "parts": parts,
        "roundtrip": { "sha256": hex(&written), "same_parts": same_parts },
        "doc_text": ok_or_err(outline::doc_text(&pkg).map(Value::String)),
        "outline": ok_or_err(outline::read(&pkg).map(|o| serde_json::to_value(o).unwrap())),
        "preview": ok_or_err(outline::read(&pkg).map(|o| serde_json::to_value(outline::preview(&o, &Plan::from_json(PLAN).unwrap())).unwrap())),
        "snapshot": ok_or_err(snap_before.map(|s| serde_json::to_value(s).unwrap())),
        "compare_roundtrip": compare,
    })
}

fn write_json(path: &Path, v: &Value) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        path,
        format!("{}\n", serde_json::to_string_pretty(v).unwrap()),
    )
    .unwrap();
    println!("{}", path.display());
}

fn docx_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            docx_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "docx")
            && !p.file_name().unwrap().to_string_lossy().starts_with("~$")
        {
            out.push(p);
        }
    }
}

/// 排版一份：照 Pith 排版 Agent（`src-tauri/src/agent/apply.rs`）的顺序：排格式和结构 → 写出 → 读回 →
/// 保真和规范核对（`verify_all`）→ 在排好的文件上跑「只检查」的项 → 报告。核对不过照样存下排出的文件，好对照。
fn format_case(
    input: &[u8],
    spec: &str,
    plan: Option<&str>,
    only: &[(checks::Kind, Option<f64>, Option<f64>)],
) -> (Value, Option<Vec<u8>>, Option<String>) {
    let mut v = json!({ "input_sha256": hex(input) });
    let spec = match Spec::from_json(spec) {
        Ok(s) => s,
        Err(e) => {
            v["error"] = json!(format!("规范：{e}"));
            return (v, None, None);
        }
    };
    let plan = match plan
        .map(Plan::from_json)
        .unwrap_or_else(|| Ok(Plan::default()))
    {
        Ok(p) => p,
        Err(e) => {
            v["error"] = json!(format!("计划：{e}"));
            return (v, None, None);
        }
    };
    let original = Package::read(input).expect("输入读得出");
    let mut pkg = original.clone();
    let rep = match format::apply_with_plan(&mut pkg, &spec, &plan) {
        Ok(r) => r,
        Err(e) => {
            v["error"] = json!(format!("排版：{e}"));
            return (v, None, None);
        }
    };
    let bytes = pkg.write().expect("写出");
    let after = Package::read(&bytes).expect("读回");
    let (problems, spec_checks) =
        verify::verify_all(&original, &after, &spec, &plan).expect("核对");
    let o = outline::read(&after).expect("outline");
    let outcomes: Vec<checks::Outcome> = only
        .iter()
        .map(|(k, min, max)| checks::run(&o, *k, *min, *max))
        .collect();
    let md = report::markdown(Some(&rep), &problems, &spec_checks);
    v["output"] = json!({
        "sha256": hex(&bytes),
        "parts": after.entries.iter().map(|e| json!([e.name, hex(&e.data)])).collect::<Vec<_>>(),
    });
    v["report"] = serde_json::to_value(&rep).unwrap();
    v["delivered"] = json!(problems.is_empty());
    v["problems"] = serde_json::to_value(&problems).unwrap();
    v["checks"] = serde_json::to_value(&spec_checks).unwrap();
    v["only_checks"] = serde_json::to_value(&outcomes).unwrap();
    (v, Some(bytes), Some(md))
}

fn format_all(cases_path: &Path, out: &Path) {
    let cases: Value = serde_json::from_slice(&std::fs::read(cases_path).expect("读 cases.json"))
        .expect("cases.json 是 JSON");
    let root = cases_path
        .parent()
        .unwrap()
        .join(cases["root"].as_str().unwrap_or("."));
    let read = |rel: &str| std::fs::read(root.join(rel)).unwrap_or_else(|e| panic!("{rel}：{e}"));
    let check_list: Value = match cases["checks_file"].as_str() {
        Some(f) => serde_json::from_slice(&read(f)).unwrap(),
        None => cases["checks"].clone(),
    };
    let only: Vec<(checks::Kind, Option<f64>, Option<f64>)> = check_list
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                serde_json::from_value(c["kind"].clone()).unwrap(),
                c["min"].as_f64(),
                c["max"].as_f64(),
            )
        })
        .collect();
    for c in cases["cases"].as_array().unwrap() {
        let name = c["name"].as_str().unwrap();
        let input = match (c["doc"].as_str(), c["file"].as_str()) {
            (Some("sample"), _) => fixture::build().write().unwrap(),
            (Some("real-like"), _) => fixture::build_real_like().write().unwrap(),
            (Some("thesis-like"), _) => fixture::build_thesis_like().write().unwrap(),
            (None, Some(f)) => read(f),
            _ => panic!("{name}：doc 或 file 写得不对"),
        };
        let text = |k: &str| c[k].as_str().map(|f| String::from_utf8(read(f)).unwrap());
        let (mut v, bytes, md) = format_case(
            &input,
            &text("spec").unwrap(),
            text("plan").as_deref(),
            &only,
        );
        v["name"] = json!(name);
        v["spec"] = c["spec"].clone();
        v["plan"] = c["plan"].clone();
        write_json(&out.join(format!("{name}.json")), &v);
        if let Some(b) = bytes {
            std::fs::write(out.join(format!("{name}.docx")), b).unwrap();
        }
        if let Some(m) = md {
            std::fs::write(out.join(format!("{name}.md")), m).unwrap();
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("samples") => {
            let out = Path::new(&args[1]);
            for (name, pkg) in [
                ("sample", fixture::build()),
                ("real-like", fixture::build_real_like()),
                ("thesis-like", fixture::build_thesis_like()),
            ] {
                let bytes = pkg.write().unwrap();
                write_json(&out.join(format!("{name}.json")), &baseline(&bytes));
            }
        }
        Some("real") => {
            let (input, out) = (Path::new(&args[1]), Path::new(&args[2]));
            let mut files = Vec::new();
            docx_files(input, &mut files);
            for f in files {
                let rel = f.strip_prefix(input).unwrap();
                let bytes = std::fs::read(&f).unwrap();
                let mut v = baseline(&bytes);
                v["file"] = json!(rel.to_string_lossy());
                write_json(&out.join(format!("{}.json", rel.display())), &v);
            }
        }
        Some("format") => format_all(Path::new(&args[1]), Path::new(&args[2])),
        _ => {
            eprintln!("用法见 src/main.rs 文件头");
            std::process::exit(2);
        }
    }
}
