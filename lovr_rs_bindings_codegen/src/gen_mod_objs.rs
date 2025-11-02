use std::collections::HashSet;

use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

use crate::{LovrModule, LovrObject};

pub fn gen_mod_objs(
    module_idents: &mut HashSet<String>,
    module: &LovrModule,
) -> proc_macro2::TokenStream {
    let mut mod_objs = vec![];
    for obj in &module.objects {
        mod_objs.push(gen_mod_obj(module_idents, obj));
    }
    quote! {#(#mod_objs)*}
}

fn gen_mod_obj(module_idents: &mut HashSet<String>, obj: &LovrObject) -> proc_macro2::TokenStream {
    let obj_ident = format_ident!("{}", obj.name);
    let obj_doc = &obj.description;
    let mut obj_impl_idents = Default::default();
    let obj_fns_idents = crate::gen_new_variant_idents::gen_new_obj_variant_idents(
        module_idents,
        &mut obj_impl_idents,
        obj,
    );
    let mut obj_fns_mod = vec![]; //pub struct FuncName {}
    let mut obj_fns_modidents = vec![];
    let mut obj_fns_implidents = vec![];
    for (mod_level_ident, impl_level_ident, variant, fkey) in &obj_fns_idents {
        obj_fns_mod.push(crate::gen_fn_variant::gen_obj_fn_variant(
            mod_level_ident,
            &obj_ident,
            fkey,
            variant,
        ));
        obj_fns_modidents.push(mod_level_ident.clone());
        obj_fns_implidents.push(impl_level_ident.clone());
    }
    let obj_fns_docs = crate::gen_fn_impls::gen_fn_impl_docs(&obj.methods);
    let obj_fns_impl = crate::gen_fn_impls::gen_obj_fn_impls(
        &obj_fns_modidents,
        &obj_fns_implidents,
        &obj_fns_docs,
    );
    quote! {
        #[doc=#obj_doc]
        pub struct #obj_ident(crate::LovrObjectLike);
        impl mlua::FromLua for #obj_ident {
            fn from_lua(value: mlua::Value,lua: &mlua::Lua) -> mlua::Result<Self> {
                Ok(Self(crate::LovrObjectLike::from_lua(value,lua)?))
            }
        }
        impl mlua::IntoLua for #obj_ident {
            fn into_lua(self, lua: &mlua::Lua) -> mlua::Result<mlua::Value> {
                self.0.into_lua(lua)
            }
        }
        impl #obj_ident {
            pub fn call_method<R: mlua::FromLuaMulti>(&self,path: &str,args: impl mlua::IntoLuaMulti) -> mlua::Result<R> {
                self.0.call_method(path,args)
            }
            #obj_fns_impl
        }
        #(#obj_fns_mod)*
    }
}
