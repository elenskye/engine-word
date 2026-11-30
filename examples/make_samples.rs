//! 写出样本文档，拿去 Word 里看或给别的工具用。
//!
//!   cargo run --example make_samples --features samples [输出目录]
//!
//! 输出目录默认是本仓库的 `samples/out/`（不进 Git）。写出 `sample.docx`、`real-like.docx`、
//! `thesis-like.docx`、`polish.docx`（润色样本）和合成规范 `thesis-sample.spec.json`；同名文件直接覆盖。

use std::path::PathBuf;

use engine_word::samples;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = match std::env::args().nth(1) {
        Some(d) => PathBuf::from(d),
        None => std::env::var_os("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join("samples/out"),
    };
    std::fs::create_dir_all(&dir)?;
    for (name, pkg) in samples::all().into_iter().chain(samples::more()) {
        let path = dir.join(format!("{name}.docx"));
        std::fs::write(&path, pkg.write()?)?;
        println!("{}", path.display());
    }
    let spec = dir.join("thesis-sample.spec.json");
    std::fs::write(&spec, samples::THESIS_SPEC)?;
    println!("{}", spec.display());
    Ok(())
}
