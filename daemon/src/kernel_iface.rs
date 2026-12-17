//! Antarmuka nexusd ke modul kernel berbasis KernelSU/SukiSU.
//!
//! Versi awal file ini (sebelum kernel dikirim) mengira-ngira protokolnya
//! sebagai character device sederhana (`/dev/nexussu`). Itu salah: kernel
//! yang dikirim memakai mekanisme **supercall** KernelSU yang sebenarnya:
//!
//!   1. Proses memanggil syscall `reboot` dengan dua magic number khusus
//!      (`KSU_INSTALL_MAGIC1`/`2`). Kernel yang sudah dipatch mengenali
//!      kombinasi ini dan, alih-alih reboot, mengembalikan file descriptor
//!      "driver" lewat argumen keempat.
//!   2. Perintah-perintah berikutnya dikirim lewat `ioctl()` di atas fd itu
//!      (`KSU_IOCTL_GET_INFO`, dst). Struct dan nomor ioctl-nya di-generate
//!      langsung dari header kernel asli lewat bindgen (lihat build.rs dan
//!      src/ksu_uapi.rs), supaya layout-nya dijamin cocok, bukan hasil
//!      transkrip manual yang rawan salah.
//!
//! Penting: kernel memvalidasi aplikasi pemanggil lewat sertifikat tanda
//! tangannya (`KSU_PACKAGE_NAME`, `KSU_EXPECTED_SIZE`/`HASH`, dikompail ke
//! modul kernel saat build — lihat job `lkm` di .github/workflows/build.yml).
//! Modul kernel yang dibangun untuk manager lain (mis. NeGSU) TIDAK akan
//! mengenali NexusSU sebagai manager yang sah, dan sebaliknya. Tahap ini
//! baru mengimplementasikan `get_info` (cek status + versi); perintah lain
//! (grant_root, allowlist, sepolicy, dst) menyusul di tahap berikutnya.

use crate::ksu_uapi;
use std::cell::Cell;
use std::io;
use std::os::fd::RawFd;
use std::sync::OnceLock;

std::thread_local! {
    #[allow(clippy::missing_const_for_thread_local)]
    static SVC_IN_FLIGHT: Cell<bool> = const { Cell::new(false) };
    #[allow(clippy::missing_const_for_thread_local)]
    static SIGSYS_OCCURRED: Cell<bool> = const { Cell::new(false) };
}

const SYS_SECCOMP: libc::c_int = 1;
const DRIVER_FD_NAME: &str = "anon_inode:[ksu_driver]";
const SU_DRIVER_FD_NAME: &str = "anon_inode:[ksu_driver_su]";

static DRIVER_FD: OnceLock<RawFd> = OnceLock::new();

fn with_svc_call<F: FnOnce() -> R, R>(call: F) -> R {
    SVC_IN_FLIGHT.with(|f| f.set(true));
    let result = call();
    SVC_IN_FLIGHT.with(|f| f.set(false));
    result
}

fn take_sigsys_occurred() -> bool {
    SIGSYS_OCCURRED.with(|o| o.replace(false))
}

/// Pada beberapa perangkat, filter seccomp membuat syscall `reboot` yang
/// "nyasar" (bukan reboot sungguhan) berakhir dengan sinyal SIGSYS alih-alih
/// error biasa. Tanpa handler ini proses akan mati; handler ini membuatnya
/// kembali sebagai -EPERM seperti syscall gagal normal, lalu kita baca lewat
/// `take_sigsys_occurred()`.
extern "C" fn sigsys_handler(_sig: libc::c_int, info: *mut libc::siginfo_t, ctx: *mut libc::c_void) {
    unsafe {
        if info.is_null() || ctx.is_null() || (*info).si_code != SYS_SECCOMP {
            return;
        }
        if SVC_IN_FLIGHT.with(Cell::get) {
            SIGSYS_OCCURRED.with(|o| o.set(true));
        }
        #[cfg(target_arch = "aarch64")]
        {
            let ucontext = ctx.cast::<libc::ucontext_t>();
            (*ucontext).uc_mcontext.regs[0] = (-libc::EPERM) as u64;
        }
        #[cfg(target_arch = "x86_64")]
        {
            let ucontext = ctx.cast::<libc::ucontext_t>();
            let rax = libc::REG_RAX as usize;
            (*ucontext).uc_mcontext.gregs[rax] = i64::from(-libc::EPERM);
        }
    }
}

fn setup_sigsys_handler() {
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_flags = libc::SA_SIGINFO;
        sa.sa_sigaction = sigsys_handler as *const () as usize;
        libc::sigemptyset(std::ptr::addr_of_mut!(sa.sa_mask));
        libc::sigaction(libc::SIGSYS, std::ptr::addr_of!(sa), std::ptr::null_mut());
    }
}

/// Modul kernel mendaftarkan fd driver yang terus kita pegang (ia tampak di
/// /proc/self/fd sebagai anon_inode bernama khusus) — ini dicek dulu
/// sebelum mencoba memanggil syscall lagi, supaya tidak membuat fd baru
/// setiap kali.
fn scan_driver_fd() -> io::Result<Option<RawFd>> {
    let fd_dir = std::fs::read_dir("/proc/self/fd")?;
    let mut driver_fd = None;
    for entry in fd_dir.flatten() {
        if let Ok(fd_num) = entry.file_name().to_string_lossy().parse::<i32>() {
            let link_path = format!("/proc/self/fd/{fd_num}");
            if let Ok(target) = std::fs::read_link(&link_path) {
                let target_str = target.to_string_lossy();
                if target_str == SU_DRIVER_FD_NAME {
                    return Ok(Some(fd_num));
                }
                if target_str == DRIVER_FD_NAME {
                    driver_fd = Some(fd_num);
                }
            }
        }
    }
    Ok(driver_fd)
}

fn init_driver_fd() -> Option<RawFd> {
    if let Ok(Some(fd)) = scan_driver_fd() {
        return Some(fd);
    }
    setup_sigsys_handler();
    let mut fd: i32 = -1;
    with_svc_call(|| unsafe {
        libc::syscall(
            libc::SYS_reboot,
            ksu_uapi::KSU_INSTALL_MAGIC1,
            ksu_uapi::KSU_INSTALL_MAGIC2,
            0,
            &mut fd,
        )
    });
    let _ = take_sigsys_occurred();
    if fd >= 0 {
        Some(fd)
    } else {
        None
    }
}

fn ksuctl<T>(request: u32, arg: *mut T) -> io::Result<i32> {
    let fd = *DRIVER_FD.get_or_init(|| init_driver_fd().unwrap_or(-1));
    if fd < 0 {
        return Err(io::Error::from_raw_os_error(libc::ENODEV));
    }
    let ret = unsafe { libc::ioctl(fd, request as i32, arg) };
    if ret < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(ret)
    }
}

#[derive(Debug, Clone)]
pub enum KernelStatus {
    Available {
        /// Nomor versi KernelSU dari kernel (KSU_VERSION).
        version: i32,
        /// Versi protokol uapi, supaya bisa mendeteksi kernel yang
        /// protokolnya lebih baru/lama dari yang dipahami nexusd versi ini.
        uapi_version: u32,
        is_lkm: bool,
    },
    /// Fd driver tidak bisa didapat: modul kernel NexusSU tidak terpasang,
    /// atau terpasang tapi tidak mengenali aplikasi ini sebagai manager
    /// yang sah (sertifikat/KSU_PACKAGE_NAME tidak cocok).
    Unavailable,
}

pub fn probe() -> KernelStatus {
    let mut cmd = ksu_uapi::ksu_get_info_cmd {
        version: 0,
        flags: 0,
        features: 0,
        uapi_version: 0,
    };
    match ksuctl(ksu_uapi::KSU_IOCTL_GET_INFO, std::ptr::addr_of_mut!(cmd)) {
        Ok(_) => KernelStatus::Available {
            version: cmd.version as i32,
            uapi_version: cmd.uapi_version,
            is_lkm: cmd.flags & ksu_uapi::KSU_GET_INFO_FLAG_LKM != 0,
        },
        Err(_) => KernelStatus::Unavailable,
    }
}
