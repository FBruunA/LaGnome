//! Embed the Windows icon and version resource with LLVM MinGW or the Windows SDK.
fn main() {
    println!("cargo:rerun-if-changed=assets/LaGnome.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    let target = std::env::var("TARGET").unwrap();
    if !target.contains("windows") {
        return;
    }
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let msvc = target.ends_with("msvc");
    let obj = out.join(if msvc { "LaGnome.res" } else { "LaGnome.o" });
    let tool = if msvc {
        "rc.exe"
    } else if cfg!(windows) {
        "windres"
    } else {
        "x86_64-w64-mingw32-windres"
    };
    let mut command = std::process::Command::new(tool);
    command.current_dir("assets");
    if msvc {
        command.arg("/fo").arg(&obj).arg("LaGnome.rc");
    } else {
        command
            .args(["-i", "LaGnome.rc", "-O", "coff", "-o"])
            .arg(&obj);
    }
    match command.status() {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg-bin=lagnome={}", obj.display()),
        _ => println!(
            "cargo:warning=No resource compiler. The Windows executable will use a generic icon."
        ),
    }
}
