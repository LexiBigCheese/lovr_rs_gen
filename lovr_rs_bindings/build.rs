use std::env;

fn main() {
    let out_dir = env::var_os("OUT_DIR").unwrap();
    let init_lua = include_str!("lovr-docs/api/init.lua");
    lovr_rs_bindings_codegen::lovr_rs_bindings_main(out_dir.into_string().unwrap(), init_lua)
        .unwrap();
    println!("cargo::rerun-if-changed=build.rs");
}
