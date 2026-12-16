fn main() {
    if std::env::var("TARGET").unwrap() == "x86_64-pc-windows-gnullvm" {
        println!("cargo:rerun-if-changed=assets/ProximityCord.ico");
        println!("cargo:rerun-if-changed=icon.rc");
        let obj = format!("{}/icon.o", std::env::var("OUT_DIR").unwrap());
        assert!(std::process::Command::new("x86_64-w64-mingw32-windres")
            .args(["icon.rc", "-O", "coff", "-o", &obj])
            .status()
            .unwrap()
            .success());
        println!("cargo:rustc-link-arg-bins={obj}");
    }
}
