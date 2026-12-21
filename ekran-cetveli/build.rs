//! Küpü çizen aynı kod, program simgesini derleme sırasında üretir ve exe'ye gömer.

#[allow(dead_code)]
#[path = "../ortak/src/kup.rs"]
mod kup;

use std::{env, fs, path::PathBuf, process::Command};

// Türkçe harf \x ile yazılır; böylece dosyanın harf kodlaması sorun çıkarmaz.
const RC: &str = r#"1 ICON "kup.ico"
1 VERSIONINFO
FILEVERSION 1,0,0,0
PRODUCTVERSION 1,0,0,0
FILEOS 0x40004
FILETYPE 0x1
{
  BLOCK "StringFileInfo"
  {
    BLOCK "041f04b0"
    {
      VALUE "CompanyName", "Corseus"
      VALUE "FileDescription", L"Ekran Cetveli"
      VALUE "ProductName", L"Ekran Cetveli"
      VALUE "OriginalFilename", "EkranCetveli.exe"
      VALUE "FileVersion", "1.0.0"
      VALUE "ProductVersion", "1.0.0"
    }
  }
  BLOCK "VarFileInfo"
  {
    VALUE "Translation", 0x041f, 0x04b0
  }
}
"#;

fn main() {
    println!("cargo:rerun-if-changed=../ortak/src/kup.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let cikti = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(cikti.join("kup.ico"), kup::ico()).expect("simge yazılamadı");
    fs::write(cikti.join("kaynak.rc"), RC).expect("kaynak yazılamadı");
    // windres (simgeyi exe'ye gömen araç) PATH'te aranır; başka yerdeyse MINGW_BIN ile gösterilir.
    let windres = env::var("MINGW_BIN").map_or_else(|_| "windres".into(), |b| format!("{b}/windres.exe"));
    let s = Command::new(windres)
        .current_dir(&cikti)
        .args(["kaynak.rc", "-O", "coff", "-o", "kaynak.o"])
        .status()
        .expect("windres çalışmadı");
    assert!(s.success(), "simge gömülemedi");
    println!("cargo:rustc-link-arg-bins={}", cikti.join("kaynak.o").display());
}
