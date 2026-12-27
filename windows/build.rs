use std::{env,fs,path::{Path,PathBuf},process::Command};

fn rc_path() -> PathBuf {
    if let Some(rc) = env::var_os("RC") { return PathBuf::from(rc); }
    // A VS developer prompt already exposes rc.exe. GitHub's normal PowerShell may not;
    // find the Windows SDK installed by the runner without requiring a new crate.
    if let Ok(output)=Command::new("where.exe").arg("rc.exe").output() {
        if output.status.success() {
            if let Some(path)=String::from_utf8_lossy(&output.stdout).lines().next(){
                return PathBuf::from(path.trim());
            }
        }
    }
    let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_else(||"C:\\Program Files (x86)".into())).join("Windows Kits").join("10").join("bin");
    let mut candidates:Vec<PathBuf>=fs::read_dir(&kits).into_iter().flatten().filter_map(Result::ok)
        .map(|e|e.path().join("x64").join("rc.exe")).filter(|p|p.is_file()).collect();
    candidates.sort();
    candidates.pop().unwrap_or_else(|| PathBuf::from("rc.exe"))
}
fn main(){
    println!("cargo:rerun-if-changed=assets/rusty.ico");
    println!("cargo:rerun-if-changed=assets/rusty.rgba");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref()!=Ok("windows"){return}
    let root=PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out=PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let version=env! ("CARGO_PKG_VERSION");
    let sv:Vec<u16>=version.split('.').map(|x|x.parse().expect("numeric release version")).collect();
    assert_eq!(sv.len(),3);
    let version_n=format!("{},{},{},0",sv[0],sv[1],sv[2]);
    // Use an absolute icon path, with RC-escaped backslashes.
    let icon=root.join(Path::new("assets/rusty.ico")).to_string_lossy().replace('\\',"\\\\");
    let rc=out.join("rusty.rc");
    fs::write(&rc,format!(r#"
1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {version_n}
PRODUCTVERSION {version_n}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "FileDescription", "rusty browser\0"
   VALUE "ProductName", "rusty\0"
   VALUE "FileVersion", "{version}\0"
   VALUE "ProductVersion", "{version}\0"
   VALUE "OriginalFilename", "rusty.exe\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#)).expect("write resources");
    let msvc=env::var("CARGO_CFG_TARGET_ENV").as_deref()==Ok("msvc");
    let resource=out.join(if msvc{"rusty.res"}else{"rusty-icon.o"});
    let status=if msvc{
        Command::new(rc_path()).arg("/nologo").arg("/fo").arg(&resource).arg(&rc).current_dir(&root).status()
    }else{
        Command::new(env::var_os("WINDRES").unwrap_or_else(||"x86_64-w64-mingw32-windres".into()))
            .args(["-O","coff","-i"]).arg(&rc).arg("-o").arg(&resource).current_dir(&root).status()
    }.expect("launch Windows resource compiler");
    assert!(status.success(),"resource compilation failed");
    println!("cargo:rustc-link-arg-bins={}",resource.display());
}
