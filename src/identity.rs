//! /etc/os-release yönetimi. /usr/lib/os-release hiçbir zaman değiştirilmez.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::osrelease;

const BASE: &str = "usr/lib/os-release";
const ACTIVE: &str = "etc/os-release";
const BACKUP: &str = "etc/os-release.nova-orig";
const TEMP: &str = "etc/os-release.nova-tmp";

fn is_ours(path: &Path) -> bool {
    let is_file = fs::symlink_metadata(path).is_ok_and(|m| m.is_file());
    is_file && fs::read_to_string(path).is_ok_and(|c| c.starts_with(osrelease::MARKER))
}

pub fn apply(root: &Path) -> io::Result<()> {
    let base = fs::read_to_string(root.join(BASE))?;
    let active = root.join(ACTIVE);
    let temp = root.join(TEMP);

    // Önce yeni dosyayı hazırla: yazma başarısız olursa sistem değişmez.
    fs::write(&temp, osrelease::brand(&base))?;
    fs::set_permissions(&temp, fs::Permissions::from_mode(0o644))?;

    // rename sembolik bağı izlemez; bağın kendisi yedeklenir.
    if fs::symlink_metadata(&active).is_ok() && !is_ours(&active) {
        fs::rename(&active, root.join(BACKUP))?;
    }
    fs::rename(&temp, &active)
}

pub fn revert(root: &Path) -> io::Result<()> {
    let active = root.join(ACTIVE);
    let backup = root.join(BACKUP);

    // Dosyayı başkası değiştirdiyse dokunma.
    if !is_ours(&active) {
        return Ok(());
    }
    if fs::symlink_metadata(&backup).is_ok() {
        fs::rename(backup, active)
    } else {
        fs::remove_file(&active)?;
        std::os::unix::fs::symlink("../usr/lib/os-release", active)
    }
}
