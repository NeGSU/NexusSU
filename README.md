# NexusSU

Root manager baru, dibangun dari nol, paket aplikasi `com.nexussu.user`.
Kernel yang dipakai adalah kernel berbasis **KernelSU/SukiSU** (GPL-2.0, lihat
`kernel/LICENSE`) — vendored di folder `kernel/`.

## Status saat ini (Tahap 2)

- **manager/** — aplikasi Android (Kotlin + Jetpack Compose). Menampilkan
  status root, versi kernel, dan daftar modul, lewat `nexusd` yang dibawa di
  dalam APK (jniLibs).
- **daemon/** — `nexusd`, daemon Rust. Berbicara ke kernel lewat protokol
  **supercall** KernelSU yang sebenarnya (bukan device file fiktif seperti
  versi Tahap 1): `status`, `module list`, `module remove <id>` sudah
  berfungsi. `module install <zip>` masih placeholder.
- **kernel/** — sumber kernel KernelSU/SukiSU-derived yang dikirim user,
  dipakai apa adanya (GPL-2.0). CI membangun `kernelsu.ko` untuk 8 KMI,
  dikompail dengan `KSU_PACKAGE_NAME=com.nexussu.user` dan sertifikat
  tanda tangan APK NexusSU sendiri (lihat job `keys` di
  `.github/workflows/build.yml`) — **bukan** memakai modul kernel NeGSU,
  karena kernel memvalidasi manager lewat sertifikatnya.

## Protokol kernel (supercall, bukan /dev/nexussu)

Kontrak di Tahap 1 (`/dev/nexussu` character device) salah dan sudah
dibuang. Protokol sebenarnya, diambil langsung dari header kernel asli
(`kernel/include/uapi/*.h`) lewat `bindgen` (lihat `daemon/build.rs` dan
`daemon/src/ksu_uapi.rs` — hasil generate, jangan diedit manual):

1. `nexusd` memanggil syscall `reboot` dengan dua magic number
   (`KSU_INSTALL_MAGIC1`/`2`). Kernel yang sudah dipatch mengembalikan file
   descriptor "driver" lewat argumen keempat alih-alih benar-benar reboot.
2. Perintah dikirim lewat `ioctl()` di atas fd itu — tahap ini baru memakai
   `KSU_IOCTL_GET_INFO` (versi kernel, versi protokol uapi, flag LKM/dsb).
3. Kernel menolak proses yang sertifikat tanda tangannya tidak cocok dengan
   `KSU_EXPECTED_SIZE`/`KSU_EXPECTED_HASH` yang dikompail ke modul.

`daemon/src/kernel_iface.rs` adalah satu-satunya tempat logika ini hidup;
bagian lain nexusd dan manager tidak perlu tahu detailnya.

## Build & uji coba

GitHub Actions (`.github/workflows/build.yml`):

- `keys` — membuat/membaca kunci tanda tangan, dipakai bersama oleh `lkm`
  dan `manager` supaya kernel dan APK saling cocok.
- `lkm` — membangun `kernelsu.ko` per KMI (matrix 8 KMI, image
  `ghcr.io/ylarod/ddk-min`).
- `daemon` — membangun `nexusd` (arm64), butuh `libclang-dev` untuk
  `bindgen`.
- `manager` — menanam `nexusd` ke APK dan build dengan Gradle.

Untuk menguji di perangkat sebelum ada UI pasang modul di aplikasi: ambil
artifact `lkm-<kmi>` yang sesuai kernel perangkatmu (X6882 pakai
`android12-5.10`), lalu lewat Termux (root):

```
su -c "insmod /sdcard/Download/android12-5.10_kernelsu.ko"
```

Install `NexusSU.apk`, buka, dan layar beranda akan memanggil `nexusd
status` — kalau modul berhasil dimuat dan APK ini tanda tangannya cocok
dengan yang dikompail ke `.ko`, status akan menunjukkan "Aktif" beserta
versi kernelnya.

Tanpa secret `KEYSTORE`/`KEYSTORE_PASSWORD`/`KEY_ALIAS`/`KEY_PASSWORD` di
repo, setiap run memakai kunci sementara yang berbeda-beda — cukup untuk
tes `kernel_iface`, tapi modul `.ko` dari satu run tidak akan cocok dengan
APK dari run lain. Isi secret itu begitu siap untuk pemakaian yang stabil.

## Roadmap

1. ~~Manager + daemon dasar (status, daftar modul)~~ — selesai.
2. ~~Sambungkan ke protokol kernel asli (supercall, bukan device fiktif)~~
   — selesai, menunggu uji coba di perangkat.
3. `module install` dari zip + validasi `module.prop`.
4. UI "Pasang" di aplikasi (flash `.ko` ke boot/vendor_boot, bukan `insmod`
   manual lewat Termux).
5. Manajemen akses per-aplikasi (allow/deny su) lewat ioctl allowlist.
