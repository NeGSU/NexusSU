//! Binding mentah hasil bindgen dari ../kernel/include/uapi/ksu.h.
//! Jangan diedit manual — isinya mengikuti header kernel asli (lihat build.rs).
#![allow(nonstandard_style, unused, unsafe_op_in_unsafe_fn)]
#![allow(clippy::all, clippy::pedantic, clippy::nursery)]
include!(concat!(env!("OUT_DIR"), "/ksu_uapi_bindings.rs"));
