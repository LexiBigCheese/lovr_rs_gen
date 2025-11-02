use std::collections::HashSet;

use proc_macro2::Ident;

use crate::{LovrModule, LovrObject, LovrVariant};

pub fn gen_new_mod_variant_idents<'a>(
    module_idents: &mut HashSet<String>,
    impl_idents: &mut HashSet<String>,
    module: &'a LovrModule,
) -> Vec<(Ident, Ident, &'a LovrVariant, &'a String)> {
    let mut output = vec![];
    for func in &module.functions {
        let fname = &func.name;
        let fkey = &func.key;
        for variant in &func.variants {
            let (a, b) = crate::gen_new_variant_ident::new_mod_fn_variant_idents(
                module_idents,
                impl_idents,
                fname,
            );
            output.push((a, b, variant, fkey));
        }
    }
    output
}

pub fn gen_new_obj_variant_idents<'a>(
    module_idents: &mut HashSet<String>,
    impl_idents: &mut HashSet<String>,
    obj: &'a LovrObject,
) -> Vec<(Ident, Ident, &'a LovrVariant, &'a String)> {
    let mut output = vec![];
    let objname = &obj.name;
    for func in &obj.methods {
        let fname = &func.name;
        for variant in &func.variants {
            let (a, b) = crate::gen_new_variant_ident::new_obj_fn_variant_idents(
                module_idents,
                impl_idents,
                objname,
                fname,
            );
            output.push((a, b, variant, fname));
        }
    }
    output
}
