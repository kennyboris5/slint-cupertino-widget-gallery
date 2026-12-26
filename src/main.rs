//! Slint Cupertino 组件画廊：无后端，纯界面。
//! 运行：cargo run --bin widget-gallery

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = GalleryWindow::new()?;
    ui.run()
}
