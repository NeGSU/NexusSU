use crate::kernel_iface::{self, KernelStatus};
use crate::modules;

/// Ringkasan status satu baris untuk ditampilkan di aplikasi manager.
///
/// Format: "<state>|<detail>" supaya mudah di-parse sisi Kotlin tanpa
/// dependency JSON tambahan. state salah satu dari: active, inactive,
/// error.
pub fn report() -> String {
    match kernel_iface::probe() {
        KernelStatus::Available(v) => {
            let count = modules::list_modules().len();
            format!("active|{v}|{count} modul terpasang")
        }
        KernelStatus::Unavailable => {
            "inactive|-|Modul kernel belum terpasang".to_string()
        }
        KernelStatus::Unreadable => {
            "error|-|Device /dev/nexussu ada tapi tidak bisa dibaca".to_string()
        }
    }
}
