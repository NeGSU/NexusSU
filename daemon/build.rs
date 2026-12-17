use std::env;
use std::path::PathBuf;

/// Sumber kebenaran untuk protokol kernel NexusSU adalah header kernel yang
/// sebenarnya (../kernel/include/uapi/ksu.h), bukan struct yang ditulis
/// ulang dengan tangan di sisi Rust. bindgen membaca header itu langsung
/// supaya layout struct/ioctl selalu cocok dengan kernel yang betulan
/// dipakai, mengikuti pola yang sama dengan userspace/ksud milik NeGSU.
fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let kernel_include = manifest_dir.join("../kernel/include");
    let header = kernel_include.join("uapi/ksu.h");

    println!("cargo:rerun-if-changed={}", header.display());

    let bindings = bindgen::Builder::default()
        .header(header.to_string_lossy())
        .clang_args(["-x", "c++", "-I", &kernel_include.to_string_lossy()])
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect(
            "Gagal membuat bindings dari header kernel NexusSU (../kernel/include/uapi/ksu.h). \
             Pastikan folder kernel/ ikut ter-checkout.",
        );

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("ksu_uapi_bindings.rs"))
        .expect("Gagal menulis ksu_uapi_bindings.rs");
}
