# NexusSU

Root manager baru, dibangun dari nol, paket aplikasi `com.nexussu.user`.

## Status saat ini (Tahap 1)

- **manager/** — aplikasi Android (Kotlin + Jetpack Compose). Sudah bisa:
  menampilkan status, menjalankan `nexusd` lewat jniLibs, melihat daftar
  modul.
- **daemon/** — `nexusd`, daemon Rust (hanya `std`, tanpa dependency
  eksternal). Sudah bisa: `status`, `module list`, `module remove <id>`.
  `module install <zip>` masih placeholder, menyusul tahap berikutnya.
- **Kernel module** — belum ada. `daemon/src/kernel_iface.rs` adalah
  kontrak yang menunggu modul kernel; begitu kernelnya datang, hanya file
  itu yang perlu diisi ulang.

## Kontrak antarmuka kernel (sementara, bisa berubah)

- Kehadiran: character device `/dev/nexussu` ada dan bisa dibaca.
- Versi: membaca `/dev/nexussu` mengembalikan satu baris `NEXUSSU_V<n>`.
- Perintah: ditulis sebagai `<perintah> <argumen...>\n` ke `/dev/nexussu`;
  balasan dibaca dari fd yang sama.

## Build

GitHub Actions (`.github/workflows/build.yml`) membangun `nexusd` (arm64)
lalu menanamkannya ke APK sebagai `jniLibs/arm64-v8a/libnexusd.so`, lalu
build APK dengan Gradle. Tanpa secret `KEYSTORE`, build memakai kunci
sementara (ditandai di log sebagai warning).

## Roadmap

1. ~~Manager + daemon dasar (status, daftar modul)~~ — tahap ini.
2. `module install` dari zip + validasi `module.prop`.
3. Sambungkan `kernel_iface.rs` ke modul kernel asli begitu dikirim.
4. Manajemen akses per-aplikasi (allow/deny su), mengikuti kontrak kernel.
5. Boot patch / flashing, menyusul setelah kernel module stabil.
