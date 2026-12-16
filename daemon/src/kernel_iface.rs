//! Kontrak antarmuka kernel NexusSU.
//!
//! Ini SATU-SATUNYA tempat nexusd "berbicara" ke modul kernel. Saat ini belum
//! ada driver kernel asli: file ini hanya mendefinisikan kontraknya, supaya
//! begitu modul kernel datang, hanya file ini yang perlu diisi ulang —
//! bagian daemon dan manager yang lain tidak perlu tahu detail kernel.
//!
//! Kontrak yang diusulkan (masih bisa berubah menyesuaikan kernel yang nanti
//! dikirim):
//!
//!   - Kehadiran : character device `/dev/nexussu` ada dan bisa dibaca.
//!   - Versi     : membaca `/dev/nexussu` mengembalikan satu baris string,
//!                 format "NEXUSSU_V<n>" (contoh: "NEXUSSU_V1").
//!   - Perintah  : ditulis sebagai "<perintah> <argumen...>\n" ke
//!                 `/dev/nexussu`; balasan kernel dibaca kembali dari fd yang
//!                 sama.
//!
//! Selama belum ada driver nyata, setiap fungsi di sini mengembalikan
//! `KernelStatus::Unavailable` / error "belum tersedia".

use std::fs;
use std::io;
use std::path::Path;

/// Lokasi device node yang akan disediakan modul kernel.
const DEVICE_PATH: &str = "/dev/nexussu";

#[derive(Debug, Clone)]
pub enum KernelStatus {
    /// Modul kernel terpasang; membawa string versi apa adanya.
    Available(String),
    /// Device node tidak ada sama sekali (modul kernel belum terpasang).
    Unavailable,
    /// Device node ada, tapi tidak bisa dibaca (izin, atau format tak
    /// dikenal). Dibedakan dari Unavailable supaya pesan ke pengguna lebih
    /// jelas.
    Unreadable,
}

/// Cek apakah modul kernel NexusSU aktif.
pub fn probe() -> KernelStatus {
    if !Path::new(DEVICE_PATH).exists() {
        return KernelStatus::Unavailable;
    }
    match fs::read_to_string(DEVICE_PATH) {
        Ok(v) => KernelStatus::Available(v.trim().to_string()),
        Err(_) => KernelStatus::Unreadable,
    }
}

/// Kirim satu perintah ke kernel dan kembalikan balasannya.
///
/// Belum diimplementasikan: menunggu modul kernel supaya format perintah dan
/// balasannya bisa dipastikan dulu.
pub fn send_command(_cmd: &str, _args: &[&str]) -> io::Result<String> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "modul kernel belum terpasang: send_command belum diimplementasikan",
    ))
}
