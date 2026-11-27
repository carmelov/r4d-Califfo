fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let out_dir = std::env::var("OUT_DIR").unwrap();
        let rc_path = format!("{}/califfo.rc", out_dir);
        let obj_path = format!("{}/califfo_res.o", out_dir);
        let ico_path = std::fs::canonicalize("assets/califfo.ico")
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");

        std::fs::write(&rc_path, format!("1 ICON \"{}\"\n", ico_path)).unwrap();

        let status = std::process::Command::new("x86_64-w64-mingw32-windres")
            .args([&rc_path, "-O", "coff", "-o", &obj_path])
            .status()
            .expect("x86_64-w64-mingw32-windres non trovato");

        if status.success() {
            println!("cargo:rustc-link-arg={}", obj_path);
        }
    }
}
