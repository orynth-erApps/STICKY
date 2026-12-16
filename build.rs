fn main() {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=assets/sticky.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut resource = winres::WindowsResource::new();
    resource.set_icon("assets/sticky.ico");
    resource
        .set("ProductName", "Sticky")
        .set("FileDescription", "Sticky desktop application")
        .set("InternalName", "sticky")
        .set("OriginalFilename", "Sticky.exe");
    resource
        .compile()
        .expect("failed to compile Windows application icon resource");
}
