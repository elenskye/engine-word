//! 「Word 认不认」（v0.3 Phase 2，本机、默认不跑）：生成的文件放进一个固定的文件夹，借本机装的 Word
//! 逐个打开、导出成 PDF、不存就关。Word 要「修复」的文件会弹对话框，导不出来，算不过。
//!
//!   cargo test --features samples --test word_app -- --ignored --nocapture
//!
//! 文件夹默认 `local/word-check/`（`ENGINE_WORD_CHECK_DIR` 可另指）。Word 有沙盒：每个新路径第一次打开都弹
//! 「Grant File Access」，只能站主一份一份点。所以文件名固定（`SLOTS`，已经授权过的五个路径），要核对更多的文件时
//! 轮流放进这五个路径（`word_opens_the_converted_files`），导出的 PDF 另存一份到 `local/runs/v0.3.0/word-check/`。

#![cfg(all(feature = "samples", target_os = "macos"))]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use engine_word::create::{self, Options};
use engine_word::samples;

mod convert;

/// 站主在 Word 里授权过的文件名（同一个路径以后不用再点）
const SLOTS: [&str; 5] = [
    "created-plain",
    "created-look",
    "created-template",
    "created-template-polish",
    "polish",
];

fn dir() -> PathBuf {
    std::env::var_os("ENGINE_WORD_CHECK_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("local/word-check"))
}

/// 借 Word 打开、导出 PDF、关掉；`limit` 秒内没做完算不过
fn through_word(docx: &Path, pdf: &Path, limit: u64) -> Result<(), String> {
    let _ = std::fs::remove_file(pdf);
    let script = format!(
        r#"set out to (POSIX file "{}") as text
tell application "Microsoft Word"
  open file name "{}"
  save as active document file name out file format format PDF
  close active document saving no
end tell"#,
        pdf.display(),
        docx.display()
    );
    let mut child = Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg(&script)
        .spawn()
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            if !status.success() {
                return Err(format!("osascript 退出 {status}"));
            }
            break;
        }
        if start.elapsed() > Duration::from_secs(limit) {
            let _ = child.kill();
            return Err(format!(
                "Word {limit} 秒内没做完：看 Word 是不是在等「Grant File Access」，或者弹了要修复的对话框"
            ));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    match std::fs::metadata(pdf) {
        Ok(m) if m.len() > 1000 => Ok(()),
        _ => Err("没导出 PDF".into()),
    }
}

#[test]
#[ignore = "要本机装的 Word；第一次要站主在 Word 里授权这个文件夹"]
fn word_opens_what_we_make() {
    let dir = dir();
    std::fs::create_dir_all(&dir).unwrap();
    let doc = samples::neutral_doc();
    let media = samples::neutral_media();
    let make = |look: Option<engine_word::neutral::Look>, template: Option<Vec<u8>>| {
        let mut d = doc.clone();
        if let Some(l) = look {
            d.look = l;
        }
        create::docx(
            &d,
            &Options {
                media: media.clone(),
                template,
            },
        )
        .unwrap()
        .bytes
    };
    let files: Vec<(&str, Vec<u8>)> = vec![
        ("created-plain", make(None, None)),
        ("created-look", make(Some(samples::neutral_look()), None)),
        (
            "created-template",
            make(None, Some(samples::build().write().unwrap())),
        ),
        (
            "created-template-polish",
            make(None, Some(samples::build_polish().write().unwrap())),
        ),
        ("polish", samples::build_polish().write().unwrap()),
    ];
    let mut failed = 0;
    for (name, bytes) in &files {
        let docx = dir.join(format!("{name}.docx"));
        let pdf = dir.join(format!("{name}.pdf"));
        std::fs::write(&docx, bytes).unwrap();
        match through_word(&docx, &pdf, 90) {
            Ok(()) => println!("✓ {name}：{}", pdf.display()),
            Err(e) => {
                failed += 1;
                println!("✗ {name}：{e}");
            }
        }
    }
    println!("共 {} 份，不过 {failed} 份", files.len());
    assert_eq!(failed, 0);
}

/// 一批文件轮流放进授权过的路径，借 Word 打开、导出 PDF；PDF 另存到 `keep` 下，名字用文件自己的
fn through_slots(files: &[(String, Vec<u8>)], keep: &Path) -> usize {
    let dir = dir();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(keep).unwrap();
    let mut failed = 0;
    for (k, (name, bytes)) in files.iter().enumerate() {
        let slot = SLOTS[k % SLOTS.len()];
        let docx = dir.join(format!("{slot}.docx"));
        let pdf = dir.join(format!("{slot}.pdf"));
        std::fs::write(&docx, bytes).unwrap();
        match through_word(&docx, &pdf, 90) {
            Ok(()) => {
                let kept = keep.join(format!("{name}.pdf"));
                std::fs::copy(&pdf, &kept).unwrap();
                println!("✓ {name}：{}", kept.display());
            }
            Err(e) => {
                failed += 1;
                println!("✗ {name}：{e}");
            }
        }
    }
    println!("共 {} 份，不过 {failed} 份", files.len());
    failed
}

#[test]
#[ignore = "要本机装的 Word；用已经授权过的五个路径"]
fn word_opens_the_converted_files() {
    // Phase 3：三处旧生成的输入换成中性文档、由引擎写出的 12 份
    let files: Vec<(String, Vec<u8>)> = convert::pairs()
        .into_iter()
        .map(|p| (p.name, p.new.bytes))
        .collect();
    let keep = Path::new(env!("CARGO_MANIFEST_DIR")).join("local/runs/v0.3.0/word-check");
    assert_eq!(through_slots(&files, &keep), 0);
}
