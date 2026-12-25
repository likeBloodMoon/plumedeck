//! Puts the icon, the version details and the manifest into the program.
//! Writes the resource file itself, so no resource compiler is needed.

use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = entry(0, 0, &[]);
    let ico = fs::read("assets/icon.ico").unwrap();
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let mut group = ico[..6].to_vec();
    for i in 0..count {
        let e = &ico[6 + 16 * i as usize..][..16];
        let size = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
        let at = u32::from_le_bytes(e[12..].try_into().unwrap()) as usize;
        res.extend(entry(3, i + 1, &ico[at..at + size]));
        group.extend(&e[..12]);
        group.extend((i + 1).to_le_bytes());
    }
    res.extend(entry(14, 1, &group));
    res.extend(entry(16, 1, &version()));
    res.extend(entry(24, 1, MANIFEST.as_bytes()));
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("plumedeck.res");
    fs::write(&out, res).unwrap();
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

fn pad(v: &mut Vec<u8>) {
    while !v.len().is_multiple_of(4) {
        v.push(0);
    }
}

fn entry(kind: u16, id: u16, data: &[u8]) -> Vec<u8> {
    let mut v = (data.len() as u32).to_le_bytes().to_vec();
    v.extend(32u32.to_le_bytes());
    for n in [0xFFFF, kind, 0xFFFF, id] {
        v.extend(n.to_le_bytes());
    }
    // Data version, flags, language (English), version, characteristics.
    v.extend([0; 4]);
    v.extend(0x1030u16.to_le_bytes());
    v.extend(if kind == 0 { 0u16 } else { 0x0409 }.to_le_bytes());
    v.extend([0; 8]);
    v.extend(data);
    pad(&mut v);
    v
}

fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

/// A node of the version tree: its length, name, value and children.
fn node(key: &str, text: bool, count: u16, value: &[u8], kids: &[Vec<u8>]) -> Vec<u8> {
    let mut v = vec![0; 2];
    v.extend(count.to_le_bytes());
    v.extend((text as u16).to_le_bytes());
    v.extend(wide(key));
    pad(&mut v);
    v.extend(value);
    for k in kids {
        pad(&mut v);
        v.extend(k);
    }
    let len = v.len() as u16;
    v[..2].copy_from_slice(&len.to_le_bytes());
    v
}

fn version() -> Vec<u8> {
    let n = |k: &str| env::var(format!("CARGO_PKG_VERSION_{k}")).unwrap().parse::<u32>().unwrap();
    let (hi, lo) = (n("MAJOR") << 16 | n("MINOR"), n("PATCH") << 16);
    let fixed: Vec<u8> = [0xFEEF_04BD, 0x1_0000, hi, lo, hi, lo, 0x3F, 0, 0x4_0004, 1, 0, 0, 0]
        .iter()
        .flat_map(|v: &u32| v.to_le_bytes())
        .collect();
    let v = env::var("CARGO_PKG_VERSION").unwrap();
    let text = |k: &str, s: &str| node(k, true, s.encode_utf16().count() as u16 + 1, &wide(s), &[]);
    let strings = [
        text("CompanyName", "likeBloodMoon"),
        text("FileDescription", "Plumedeck"),
        text("FileVersion", &v),
        text("InternalName", "plumedeck"),
        text("LegalCopyright", "MIT licence"),
        text("OriginalFilename", "plumedeck.exe"),
        text("ProductName", "Plumedeck"),
        text("ProductVersion", &v),
    ];
    let table = node("040904B0", true, 0, &[], &strings);
    let lang = node("Translation", false, 4, &[0x09, 0x04, 0xB0, 0x04], &[]);
    node(
        "VS_VERSION_INFO",
        false,
        fixed.len() as u16,
        &fixed,
        &[
            node("StringFileInfo", true, 0, &[], &[table]),
            node("VarFileInfo", true, 0, &[], &[lang]),
        ],
    )
}

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
    <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
  </application></compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
    <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
  </windowsSettings></application>
</assembly>
"#;
