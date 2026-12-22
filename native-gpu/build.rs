//! Gives the exe its icon, which the Start menu shortcut and the installer show.
fn main() {
    println!("cargo:rerun-if-changed=assets/robot.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/robot.ico")
        .set("ProductName", "AWESOM-O 3000")
        .set("FileDescription", "AWESOM-O 3000")
        .compile()
        .unwrap();
}
