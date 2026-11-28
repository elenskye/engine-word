//! 用 Pith 的 docx-engine 生成对照（engine-word v0.2.0 Phase 1）。
//!
//!   pith-baseline samples <输出目录>            样本：fixture 的三种，写 <名字>.json
//!   pith-baseline real <输入目录> <输出目录>     真实副本：目录下所有 .docx（递归），按相对路径写 <路径>.json
//!
//! 每份对照：整份文件和各部件（解压后）的 SHA-256、读进来不改直接写回的 SHA-256、
//! outline 的 JSON、doc_text、verify 的 snapshot、写回前后 compare 的结果，
//! 以及用 Pith `tests/outline.rs` 里那份计划（`PLAN`）跑的 `outline::preview`。

use std::path::{Path, PathBuf};

use docx_engine::package::Package;
use docx_engine::plan::Plan;
use docx_engine::{fixture, outline, verify};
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
        _ => {
            eprintln!("用法见 src/main.rs 文件头");
            std::process::exit(2);
        }
    }
}
