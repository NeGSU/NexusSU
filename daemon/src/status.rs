use crate::kernel_iface::{self, KernelStatus};
use crate::modules;

/// Ringkasan status satu baris untuk ditampilkan di aplikasi manager.
///
/// Format: "<state>|<versi>|<detail>" supaya mudah di-parse sisi Kotlin
/// tanpa dependency JSON tambahan. state salah satu dari: active, inactive.
pub fn report() -> String {
    match kernel_iface::probe() {
        KernelStatus::Available {
            version,
            uapi_version,
            is_lkm,
        } => {
            let count = modules::list_modules().len();
            let kind = if is_lkm { "LKM" } else { "built-in" };
            format!("active|v{version} (uapi {uapi_version}, {kind})|{count} modul terpasang")
        }
        KernelStatus::Unavailable => {
            "inactive|-|Modul kernel tidak terdeteksi (belum terpasang, atau APK ini bukan manager yang terdaftar di kernel)".to_string()
        }
    }
}
