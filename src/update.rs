use std::env::consts::{ARCH, OS};
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::owlet::{get, version_key};

fn asset_name(name: &str, os: &str, arch: &str) -> Option<String> {
    let target = match (os, arch) {
        ("linux", "x86_64") => "linux-x86_64",
        ("linux", "aarch64") => "linux-arm64",
        ("windows", "x86_64") => "windows-x86_64.exe",
        ("macos", "aarch64") => "macos-arm64",
        ("macos", "x86_64") => "macos-x86_64",
        _ => return None,
    };
    Some(format!("{name}-{target}"))
}

fn sibling(exe: &Path, suffix: &str) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

pub fn update(repo: &str, name: &str, current: &str) -> Result<String, String> {
    let exe = std::env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|e| format!("cannot find the executable: {e}"))?;
    let old = sibling(&exe, ".old");
    let _ = fs::remove_file(&old);
    let latest = format!("https://api.github.com/repos/{repo}/releases/latest");
    let release: Value = serde_json::from_slice(&get(&latest)?)
        .map_err(|e| format!("cannot read the latest release: {e}"))?;
    let tag = release["tag_name"]
        .as_str()
        .ok_or("cannot read the latest release's version")?;
    if version_key(tag) <= version_key(current) {
        return Ok(format!("{name} {current} is up to date"));
    }
    let asset = asset_name(name, OS, ARCH).ok_or(format!("no release binary for {OS}-{ARCH}"))?;
    eprintln!("downloading {name} {tag}");
    let data = get(&format!(
        "https://github.com/{repo}/releases/download/{tag}/{asset}"
    ))?;
    let part = sibling(&exe, ".part");
    let replace = || {
        fs::write(&part, &data)?;
        #[cfg(unix)]
        fs::set_permissions(&part, fs::Permissions::from_mode(0o755))?;
        #[cfg(windows)]
        fs::rename(&exe, &old)?;
        fs::rename(&part, &exe)
    };
    replace().map_err(|e: io::Error| format!("cannot replace {}: {e}", exe.display()))?;
    Ok(format!("updated {name} {current} -> {tag}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_names_match_release_targets() {
        assert_eq!(
            asset_name("wpilog2json", "linux", "x86_64").unwrap(),
            "wpilog2json-linux-x86_64"
        );
        assert_eq!(
            asset_name("wpilog2json", "linux", "aarch64").unwrap(),
            "wpilog2json-linux-arm64"
        );
        assert_eq!(
            asset_name("wpilog2json", "windows", "x86_64").unwrap(),
            "wpilog2json-windows-x86_64.exe"
        );
        assert_eq!(
            asset_name("wpilog2json", "macos", "aarch64").unwrap(),
            "wpilog2json-macos-arm64"
        );
        assert_eq!(
            asset_name("wpilog2json", "macos", "x86_64").unwrap(),
            "wpilog2json-macos-x86_64"
        );
        assert!(asset_name("wpilog2json", "windows", "aarch64").is_none());
    }
}
