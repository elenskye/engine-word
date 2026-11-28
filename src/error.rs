//! 错误。App 按种类分辨（`kind()`，和工具清单里的错误种类同名）；`Display` 是一句简短中文，不带文件路径。

use std::fmt;

/// 认出来的文件格式（`sniff`）。只看文件头和压缩包里的部件名，不保证文件完好。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// Word 2007 起的格式：.docx，也包括 .docm、.dotx、.dotm
    Docx,
    /// 加了打开密码的 Word 文件（加密后是 OLE 复合文档，里面是 `EncryptedPackage`）
    Encrypted,
    /// Word 97–2003 的 .doc
    Doc,
    Rtf,
    /// OpenDocument 文字（.odt）
    Odt,
    /// Pages 文稿（单个文件的那种）
    Pages,
    /// 别的压缩包（Excel、PowerPoint、EPUB……）
    OtherZip,
    /// 认不出，包括坏得认不出的压缩包
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// 不是 Word 文件（.docx）；`found` 是认出来的格式，旧格式只能读文字
    NotDocx { found: Format },
    /// 压缩包或其中的 XML 坏了。`part` 是包里的部件名（不是文件路径），`detail` 是解析器的原话，只进日志
    Damaged {
        part: Option<String>,
        detail: String,
    },
    /// 加了打开密码
    Locked,
    /// 读不了 App 给的本机文件（不存在、没权限）；内容是系统的原话，只进日志
    File(String),
    /// 文档缺少要用的部件（包内路径）
    Missing(String),
    /// 排版计划或规范不合格；内容是一句中文说明
    BadSpec(String),
    /// 这个版本或这台机器做不到；内容是一句中文说明
    Unsupported(String),
    /// 要借的 App 这台 Mac 没装（如读 Pages 文稿要 Pages）
    AppMissing(&'static str),
    /// 用户没给控制那个 App 的权限（系统设置 → 隐私与安全性 → 自动化）
    AutomationDenied(&'static str),
    /// 借系统或别的 App 做的事没在时限内做完；内容是做的什么
    Timeout(&'static str),
    /// 引擎自己的错（写内存里的压缩包失败之类），不该出现
    Internal(String),
}

impl Error {
    /// 错误种类，和工具清单里 `errors[].kind` 同名
    pub fn kind(&self) -> &'static str {
        match self {
            Error::NotDocx { .. } => "not_docx",
            Error::Damaged { .. } | Error::Missing(_) => "damaged",
            Error::Locked => "locked",
            Error::File(_) => "file",
            Error::BadSpec(_) => "bad_spec",
            Error::Unsupported(_) => "unsupported",
            Error::AppMissing(_) => "app_missing",
            Error::AutomationDenied(_) => "automation_denied",
            Error::Timeout(_) => "timeout",
            Error::Internal(_) => "internal",
        }
    }

    /// 解析器或系统的原话（`Damaged`、`File`、`Internal` 有），写日志用，不给用户看
    pub fn detail(&self) -> Option<&str> {
        match self {
            Error::Damaged { detail, .. } | Error::Internal(detail) | Error::File(detail) => {
                Some(detail)
            }
            _ => None,
        }
    }

    pub(crate) fn damaged(detail: impl fmt::Display) -> Self {
        Error::Damaged {
            part: None,
            detail: detail.to_string(),
        }
    }

    /// 给还没写部件名的 `Damaged` 补上部件名
    pub fn in_part(self, name: &str) -> Self {
        match self {
            Error::Damaged { part: None, detail } => Error::Damaged {
                part: Some(name.to_string()),
                detail,
            },
            e => e,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotDocx { found } => f.write_str(match found {
                Format::Doc => "这是旧版 Word 文件（.doc），只能读文字",
                Format::Rtf => "这是 RTF 文件，只能读文字",
                Format::Odt => "这是 OpenDocument 文字文件（.odt），只能读文字",
                Format::Pages => "这是 Pages 文稿，只能读文字",
                Format::OtherZip => "不是 Word 文件：压缩包里没有 Word 正文",
                _ => "不是 Word 文件（.docx）",
            }),
            Error::Damaged { part: Some(p), .. } => write!(f, "文件损坏：{p} 读不出来"),
            Error::Damaged { part: None, .. } => f.write_str("文件损坏：压缩包读不出来"),
            Error::Locked => f.write_str("这份 Word 文件加了打开密码，打不开"),
            Error::File(_) => f.write_str("读不了这个文件：不存在，或者没有权限"),
            Error::Missing(p) => write!(f, "文档缺少部件：{p}"),
            Error::BadSpec(why) => write!(f, "排版计划有误：{why}"),
            Error::Unsupported(why) => f.write_str(why),
            Error::AppMissing(app) => write!(f, "这台 Mac 没装 {app}"),
            Error::AutomationDenied(app) => write!(
                f,
                "没有控制 {app} 的权限：请在「系统设置 → 隐私与安全性 → 自动化」里允许"
            ),
            Error::Timeout(what) => write!(f, "{what}没在时限内做完"),
            Error::Internal(_) => f.write_str("引擎内部出错"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
