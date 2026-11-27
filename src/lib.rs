//! engine-word：Peck、Pith、Pomelo 共用的 Word 引擎。
//!
//! v0.2.0 在做（「底子与读」）：现在有包和 XML 的底子（没改的部件、标签、文字按原字节写回）、
//! 打开时分开报不是 docx、损坏、加了密码，以及 `samples` feature 下的样本文档。
//! 设计见 `docs/design.md`，版本见 `ROADMAP.md`。
//!
//! - `document`：`Document::open`、`sniff`（认格式）
//! - `package`：.docx 的 OPC 压缩包，没改的部件按原压缩字节复制
//! - `xml`：可编辑的 XML 树，没改的标签和文字按原字节写回
//! - `samples`（feature `samples`）：代码生成的样本文档

pub mod document;
pub mod error;
pub mod package;
#[cfg(feature = "samples")]
pub mod samples;
pub mod xml;

pub use document::{Document, sniff};
pub use error::{Error, Format, Result};

/// 引擎版本，和 `Cargo.toml` 一致。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const NS_W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
pub const NS_M: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";
pub const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
pub const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
pub const NS_V: &str = "urn:schemas-microsoft-com:vml";

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_manifest() {
        assert_eq!(super::VERSION, "0.2.0");
    }
}
