//! 垫片：Pomelo `print.rs` 的 `jpeg_of_image` 借 macOS 把 HEIC 等转成 JPEG；对照只用 PNG、JPEG，走不到这里。
pub fn jpeg_of_image(_data: &[u8]) -> Option<Vec<u8>> {
    None
}
