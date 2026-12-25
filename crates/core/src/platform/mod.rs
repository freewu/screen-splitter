use crate::model::{Monitor, Rect, WindowInfo};

pub const PERM_OK: &str = "ok";
pub const PERM_NEEDS_ACCESSIBILITY: &str = "needs-accessibility";
pub const PERM_UNSUPPORTED: &str = "unsupported";

#[derive(Clone, Debug)]
pub struct DragEvent {
    pub window_id: String,
    /// Visible frame rectangle of the window (excluding invisible DWM borders on Windows).
    pub rect: Rect,
    /// Pointer position at drag release, if the platform provides it.
    pub cursor: Option<(i32, i32)>,
}

pub trait Backend: Send + Sync {
    fn name(&self) -> &'static str;
    fn monitors(&self) -> Result<Vec<Monitor>, String>;
    fn windows(&self) -> Result<Vec<WindowInfo>, String>;
    fn snap(&self, window_id: &str, rect: Rect) -> Result<(), String>;
    fn watch_drag(&self, cb: Box<dyn Fn(DragEvent) + Send + Sync>);
    fn permission(&self) -> &'static str;
    fn request_permission(&self);
    fn notice(&self) -> String;
    fn can_drag_snap(&self) -> bool;
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::WindowsBackend as PlatformBackend;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::LinuxBackend as PlatformBackend;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::MacosBackend as PlatformBackend;

pub fn create_backend() -> Box<dyn Backend> {
    Box::new(PlatformBackend::new())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
compile_error!("screen-splitter supports Windows, Linux and macOS");

pub(crate) fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut buf, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(rgba).ok()?;
    }
    Some(buf)
}

pub(crate) fn png_data_url(width: u32, height: u32, rgba: &[u8]) -> String {
    use base64::Engine as _;
    match encode_png(width, height, rgba) {
        Some(bytes) => format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        ),
        None => String::new(),
    }
}
