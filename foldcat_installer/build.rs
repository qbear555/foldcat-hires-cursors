use std::env;
use std::path::PathBuf;
use std::process::Command;

fn find_rc_exe() -> PathBuf {
    if let Ok(p) = env::var("RC_EXE") {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return pb;
        }
    }
    let kits_root = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(&kits_root) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path().join("x64").join("rc.exe")))
            .filter(|p| p.exists())
            .collect();
        versions.sort();
        if let Some(latest) = versions.pop() {
            return latest;
        }
    }
    PathBuf::from("rc.exe")
}

fn main() {
    let is_small = env::var_os("CARGO_FEATURE_SMALL").is_some();
    let rc_file = if is_small {
        "assets_small/app.rc"
    } else {
        "assets/app.rc"
    };

    println!("cargo:rerun-if-changed={}", rc_file);
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets_small/app.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let res_path = out_dir.join("app.res");
    let rc_exe = find_rc_exe();

    let status = Command::new(&rc_exe)
        .args(["/nologo", "/fo"])
        .arg(&res_path)
        .arg(rc_file)
        .status()
        .unwrap_or_else(|e| panic!("無法執行 rc.exe ({}): {}", rc_exe.display(), e));

    if !status.success() {
        panic!("rc.exe 編譯資源檔失敗 (exit code: {:?})", status.code());
    }

    println!("cargo:rustc-link-arg-bins={}", res_path.display());
}
