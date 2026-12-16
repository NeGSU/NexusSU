//! Manajemen modul NexusSU.
//!
//! Setiap modul adalah satu folder di bawah `MODULES_DIR`, berisi
//! `module.prop` (format sama seperti Magisk/KernelSU: id, name, version,
//! versionCode, author, description).
//!
//! Tahap ini baru mendukung daftar dan hapus. Pasang modul dari zip
//! (ekstrak + validasi module.prop) menyusul di tahap berikutnya.

use std::fs;
use std::io;
use std::path::PathBuf;

const MODULES_DIR: &str = "/data/adb/nexussu/modules";

pub fn modules_dir() -> PathBuf {
    PathBuf::from(MODULES_DIR)
}

/// Daftar id modul yang terpasang (nama folder di MODULES_DIR).
pub fn list_modules() -> Vec<String> {
    let Ok(entries) = fs::read_dir(modules_dir()) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

/// Baca module.prop satu modul sebagai pasangan key=value mentah.
pub fn read_prop(id: &str) -> Option<String> {
    fs::read_to_string(modules_dir().join(id).join("module.prop")).ok()
}

/// Hapus satu modul (seluruh foldernya).
pub fn remove_module(id: &str) -> io::Result<()> {
    let path = modules_dir().join(id);
    if !path.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "modul tidak ditemukan"));
    }
    fs::remove_dir_all(path)
}

/// Pasang modul dari berkas zip.
///
/// Belum diimplementasikan: menunggu tahap berikutnya (perlu ekstraksi zip
/// dan validasi module.prop).
pub fn install_module(_zip_path: &str) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "belum diimplementasikan: pasang modul dari zip (tahap berikutnya)",
    ))
}
