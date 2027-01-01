#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--self-test") {
        println!("{}", arch_sweep_lib::self_test_json());
        return;
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("arch-sweep {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    arch_sweep_lib::run();
}
