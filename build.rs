fn main() {
    println!("cargo:rerun-if-changed=ui/KPAU.ico");
    println!("cargo:rerun-if-changed=ui/tray.ico");
    let mut r = winresource::WindowsResource::new();
    r.set("FileDescription", "KeePass Auto Update")
        .set("ProductName", "KPAU")
        .set_icon("ui/KPAU.ico")
        .set_icon_with_id("ui/tray.ico", "2");
    r.compile().expect("Windows resource compiler required");
}
