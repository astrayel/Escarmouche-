use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    for root in [
        r"C:\Program Files (x86)\Windows Kits\10\bin",
        r"C:\Program Files\Windows Kits\10\bin",
    ] {
        let Ok(entries) = fs::read_dir(root) else { continue };
        let mut versions: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        versions.sort();
        versions.reverse();
        for v in versions {
            let cand = v.join("x64").join("rc.exe");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn find_windres() -> Option<PathBuf> {
    for bin in ["windres", "x86_64-w64-mingw32-windres", "llvm-windres"] {
        if Command::new(bin).arg("--version").output().is_ok() {
            return Some(PathBuf::from(bin));
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=../game/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon = manifest_dir.join("..").join("game").join("icon.ico");
    if !icon.is_file() {
        println!("cargo:warning=Icône introuvable : {}", icon.display());
        return;
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_path = out_dir.join("icon.rc");
    let icon_escaped = icon.to_string_lossy().replace('\\', "\\\\");
    fs::write(&rc_path, format!("1 ICON \"{icon_escaped}\"\n"))
        .expect("Impossible d'écrire icon.rc");

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        if let Some(rc) = find_rc() {
            let res_path = out_dir.join("icon.res");
            let status = Command::new(&rc)
                .args(["/nologo", "/fo"])
                .arg(&res_path)
                .arg(&rc_path)
                .status();
            if matches!(status, Ok(s) if s.success()) && Path::new(&res_path).is_file() {
                println!("cargo:rustc-link-arg-bins={}", res_path.display());
                return;
            }
        }
        println!("cargo:warning=rc.exe introuvable : EscarmoucheUnitEditor.exe compilé sans icône");
    } else if let Some(wr) = find_windres() {
        let obj_path = out_dir.join("icon.o");
        let status = Command::new(&wr)
            .arg(&rc_path)
            .arg("-O")
            .arg("coff")
            .arg("-o")
            .arg(&obj_path)
            .status();
        if matches!(status, Ok(s) if s.success()) && Path::new(&obj_path).is_file() {
            println!("cargo:rustc-link-arg-bins={}", obj_path.display());
            return;
        }
        println!("cargo:warning=windres a échoué : EscarmoucheUnitEditor.exe compilé sans icône");
    }
}
