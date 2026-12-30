fn main() {
    // One classic script in the executable, in the same order as the UI tests.
    println!("cargo:rerun-if-changed=ui/scripts.txt");
    let mut script = String::new();
    for name in include_str!("ui/scripts.txt").split_whitespace() {
        let path = format!("ui/{name}");
        println!("cargo:rerun-if-changed={path}");
        script.push_str(&std::fs::read_to_string(&path).expect(&path));
        script.push('\n');
    }
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("app.js"), script).expect("embed application script");
    println!("cargo:rerun-if-changed=ui/KPAU.ico");
    println!("cargo:rerun-if-changed=ui/tray.ico");
    let mut r = winresource::WindowsResource::new();
    r.set("FileDescription", "KeePass Auto Update")
        .set("ProductName", "KPAU")
        .set_icon("ui/KPAU.ico")
        .set_icon_with_id("ui/tray.ico", "2");
    r.compile().expect("Windows resource compiler required");
}
