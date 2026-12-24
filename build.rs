use std::{env, path::PathBuf, process::Command};
fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("probel.o");
    assert!(Command::new("windres")
        .args(["-i", "app.rc", "-O", "coff", "-o"])
        .arg(&out)
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-arg={}", out.display());
    for name in ["Probel.ico", "app.rc"] {
        println!("cargo:rerun-if-changed={name}");
    }
}
