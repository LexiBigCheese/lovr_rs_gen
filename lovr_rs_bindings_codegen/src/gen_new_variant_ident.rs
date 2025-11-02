use std::collections::HashSet;

use heck::{ToSnakeCase, ToUpperCamelCase};
use proc_macro2::Ident;
use quote::format_ident;

///Returns: `(Module Level Identifier, Impl Level Identifier)`
fn new_variant_idents(
    module_idents: &mut HashSet<String>,
    impl_idents: &mut HashSet<String>,
    fname_mod: &str,
    fname_impl: &str,
) -> (Ident, Ident) {
    if module_idents.contains(fname_mod) || impl_idents.contains(fname_impl) {
        let mut append_n = 0usize;
        loop {
            let new_fname = format_ident!("{}{}", fname_impl, append_n);
            let new_fname_string = new_fname.to_string();
            let new_fname_mod = format_ident!("{}{}", fname_mod, append_n);
            let new_fname_mod_string = new_fname_mod.to_string();
            if !module_idents.contains(&new_fname_mod_string)
                && !impl_idents.contains(&new_fname_string)
            {
                module_idents.insert(new_fname_mod_string);
                impl_idents.insert(new_fname_string);
                return (new_fname_mod, new_fname);
            }
            append_n += 1;
        }
    } else {
        module_idents.insert(fname_mod.to_string());
        impl_idents.insert(fname_impl.to_string());
        let new_fname = format_ident!("{}", fname_impl);
        let new_fname_mod = format_ident!("{}", fname_mod);
        (new_fname_mod, new_fname)
    }
}

fn renamer(fname: &str) -> String {
    match fname {
        "type" => "ty".to_owned(),
        "loop" => "repeat".to_owned(),
        "box" => "cuboid".to_owned(),
        other => other.to_owned(),
    }
}

///Example: `"newVec3" -> ("NewVec3","new_vec3")`
fn gen_fn_fnames_initial(fname: &str) -> (String, String) {
    let fname = renamer(fname);
    (fname.to_upper_camel_case(), fname.to_snake_case())
}

///Example: `("Pass","setColor") -> ("PassSetColor","set_color")`
fn gen_method_fnames_initial(objname: &str, fname: &str) -> (String, String) {
    let fname = renamer(fname);
    (
        objname.to_string() + &fname.to_upper_camel_case(),
        fname.to_snake_case(),
    )
}

///Returns: `(Module Level Identifier, Impl Level Identifier)`
pub fn new_obj_fn_variant_idents(
    module_idents: &mut HashSet<String>,
    impl_idents: &mut HashSet<String>,
    objname: &str,
    fname: &str,
) -> (Ident, Ident) {
    let (fname_mod, fname_snake) = gen_method_fnames_initial(objname, fname);
    new_variant_idents(module_idents, impl_idents, &fname_mod, &fname_snake)
}

///Returns: `(Module Level Identifier, Impl Level Identifier)`
pub fn new_mod_fn_variant_idents(
    module_idents: &mut HashSet<String>,
    impl_idents: &mut HashSet<String>,
    fname: &str,
) -> (Ident, Ident) {
    let (fname_mod, fname_snake) = gen_fn_fnames_initial(fname);
    new_variant_idents(module_idents, impl_idents, &fname_mod, &fname_snake)
}
