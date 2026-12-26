fn main() {
    println!("cargo:rerun-if-changed=ui/gallery.slint");
    // 固定 cupertino 风格（Slint 内置 macOS 风），编译期选项。
    let config = slint_build::CompilerConfiguration::new().with_style("cupertino".to_string());
    slint_build::compile_with_config("ui/gallery.slint", config).expect("gallery build failed");
}
