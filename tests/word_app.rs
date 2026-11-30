//! 「Word 认不认」（v0.3 Phase 2，本机、默认不跑）：生成的文件放进一个固定的文件夹，借本机装的 Word
//! 逐个打开、导出成 PDF、不存就关。Word 要「修复」的文件会弹对话框，导不出来，算不过。
//!
//!   cargo test --features samples --test word_app -- --ignored --nocapture
//!
//! 文件夹默认 `local/word-check/`（`ENGINE_WORD_CHECK_DIR` 可另指）。Word 有沙盒：第一次打开这个文件夹里的
//! 文件会弹「Grant File Access」，请站主选整个文件夹授权一次，之后不用再点。导出的 PDF 留在同一处，可以打开看样子。

#![cfg(all(feature = "samples", target_os = "macos"))]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use engine_word::create::{self, Options};
use engine_word::samples;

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
