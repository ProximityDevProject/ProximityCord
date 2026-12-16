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
        // Put the static runtime before LLVM-MinGW's import library.
        let out = std::env::var("OUT_DIR").unwrap();
        let runtime = std::process::Command::new("x86_64-w64-mingw32-gcc")
            .arg("-print-file-name=libunwind.a")
            .output()
            .unwrap();
        assert!(runtime.status.success());
        let path = String::from_utf8(runtime.stdout).unwrap();
        std::fs::copy(path.trim(), format!("{out}/libunwind.a")).unwrap();
        println!("cargo:rustc-link-search=native={out}");
    }
}
