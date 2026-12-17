mod kernel_iface;
mod ksu_uapi;
mod modules;
mod status;

use std::env;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_usage() {
    println!("nexusd {VERSION}");
    println!("Pemakaian:");
    println!("  nexusd status");
    println!("  nexusd version");
    println!("  nexusd module list");
    println!("  nexusd module remove <id>");
    println!("  nexusd module install <zip-path>   (belum diimplementasikan)");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("status") => println!("{}", status::report()),
        Some("version") => println!("{VERSION}"),
        Some("module") => match args.get(2).map(String::as_str) {
            Some("list") => {
                let list = modules::list_modules();
                if list.is_empty() {
                    println!("(tidak ada modul terpasang)");
                } else {
                    for m in list {
                        println!("{m}");
                    }
                }
            }
            Some("remove") => match args.get(3) {
                Some(id) => match modules::remove_module(id) {
                    Ok(_) => println!("Dihapus: {id}"),
                    Err(e) => {
                        eprintln!("Gagal: {e}");
                        std::process::exit(1);
                    }
                },
                None => {
                    eprintln!("Pemakaian: nexusd module remove <id>");
                    std::process::exit(2);
                }
            },
            Some("install") => match args.get(3) {
                Some(zip) => match modules::install_module(zip) {
                    Ok(_) => println!("Terpasang"),
                    Err(e) => {
                        eprintln!("{e}");
                        std::process::exit(1);
                    }
                },
                None => {
                    eprintln!("Pemakaian: nexusd module install <zip-path>");
                    std::process::exit(2);
                }
            },
            _ => print_usage(),
        },
        _ => print_usage(),
    }
}
