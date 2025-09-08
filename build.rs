use std::env;

fn main() {
    unsafe { env::set_var("PKG_CONFIG_ALLOW_CROSS", "1"); }
    println!("cargo:rustc-link-search=/dp2/lib");
    println!("cargo:rustc-link-lib=lua53");
    println!("cargo:rerun-if-changed=build.rs");
}