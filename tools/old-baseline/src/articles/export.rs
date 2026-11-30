//! 垫片：Pomelo `modules/articles/export.rs` 里 `docx.rs` 用到的 `Options`（字段照抄）。

#[derive(Debug, Clone)]
pub struct Options {
    /// md | pdf | docx
    pub format: String,
    /// pomelo (柚儿园) | print (印刷)
    pub style: String,
    /// 目录
    pub toc: bool,
    /// 页眉和页码
    pub header: bool,
    /// 标签和日期
    pub meta: bool,
    /// The folder chosen.
    pub dest: String,
}
