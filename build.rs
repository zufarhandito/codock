use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/codock.rc");
    println!("cargo:rerun-if-changed=assets/app_icon.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let ico_path = manifest_dir.join("assets").join("app_icon.ico");
    if !ico_path.exists() {
        return;
    }

    // Generate versioned .rc inside OUT_DIR synced with Cargo.toml version so bump never drifts!
    let pkg_ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());
    let parts: Vec<u16> = pkg_ver
        .split('.')
        .map(|p| p.parse::<u16>().unwrap_or(0))
        .collect();
    let maj = parts.first().copied().unwrap_or(0);
    let min = parts.get(1).copied().unwrap_or(1);
    let pat = parts.get(2).copied().unwrap_or(0);

    let rc_content = format!(
        "1 ICON \"{}\"\n\
1 VERSIONINFO\n\
FILEVERSION     {maj},{min},{pat},0\n\
PRODUCTVERSION  {maj},{min},{pat},0\n\
FILEFLAGSMASK   0x3fL\n\
FILEFLAGS       0x0L\n\
FILEOS          0x40004L\n\
FILETYPE        0x1L\n\
FILESUBTYPE     0x0L\n\
BEGIN\n\
    BLOCK \"StringFileInfo\"\n\
    BEGIN\n\
        BLOCK \"040904b0\"\n\
        BEGIN\n\
            VALUE \"CompanyName\",      \"Codock\"\n\
            VALUE \"FileDescription\",  \"Codock - Cozy Pixel-Art Fishing & Focus Companion\"\n\
            VALUE \"FileVersion\",      \"{maj}.{min}.{pat}.0\"\n\
            VALUE \"InternalName\",     \"codock\"\n\
            VALUE \"OriginalFilename\", \"codock.exe\"\n\
            VALUE \"ProductName\",      \"Codock\"\n\
            VALUE \"ProductVersion\",   \"{pkg_ver}\"\n\
        END\n\
    END\n\
    BLOCK \"VarFileInfo\"\n\
    BEGIN\n\
        VALUE \"Translation\", 0x0409, 1200\n\
    END\n\
END\n",
        ico_path.to_string_lossy().replace('\\', "\\\\")
    );

    let rc_file = out_dir.join("codock_gen.rc");
    let res_file = out_dir.join("codock.res");
    if std::fs::write(&rc_file, rc_content).is_err() {
        return;
    }

    let status = Command::new("rc.exe")
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_file)
        .arg(&rc_file)
        .status();

    match status {
        Ok(s) if s.success() && res_file.exists() => {
            println!("cargo:rustc-link-arg-bins={}", res_file.display());
        }
        _ => {
            println!("cargo:warning=rc.exe unavailable; skipping Win32 app icon resource embedding");
        }
    }
}
