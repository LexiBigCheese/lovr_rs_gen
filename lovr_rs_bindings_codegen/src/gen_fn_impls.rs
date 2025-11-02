use proc_macro2::{Ident, TokenStream};
use quote::quote;

use crate::LovrFn;

pub fn gen_mod_fn_impls(
    variant_idents: &[Ident],
    fn_idents: &[Ident],
    docs: &[String],
) -> TokenStream {
    quote! {
        #(
            #[doc=#docs]
            pub fn #fn_idents(&self) -> #variant_idents<'_> {
                #variant_idents::lovr_new(self.lovr_lua())
            }
        )*
    }
}

pub fn gen_obj_fn_impls(
    variant_idents: &[Ident],
    fn_idents: &[Ident],
    docs: &[String],
) -> TokenStream {
    quote! {
        #(
            #[doc=#docs]
            pub fn #fn_idents<'a,'b>(&'b self,lua: &'a mlua::Lua) -> #variant_idents<'a,'b> {
                #variant_idents::lovr_new(lua,self)
            }
        )*
    }
}

pub fn gen_fn_impl_docs(fns: &[LovrFn]) -> Vec<String> {
    fns.into_iter()
        .flat_map(|func| {
            let maindoc = format!("{}\n\n{}\n\n", func.summary, func.description);
            func.variants.iter().map(move |variant| {
                let subdoc = "Arguments:\n```\n".to_string()
                    + &variant
                        .arguments
                        .iter()
                        .map(|x| format!("{}: {} // {}", x.name, x.ty, x.description))
                        .collect::<Vec<_>>()
                        .join("\n")
                    + "\n```\nReturns:\n```\n"
                    + &variant
                        .returns
                        .iter()
                        .map(|x| format!("{}: {} // {}", x.name, x.ty, x.description))
                        .collect::<Vec<_>>()
                        .join("\n")
                    + "\n```";
                let thisdoc = maindoc.clone() + &subdoc;
                thisdoc
            })
        })
        .collect()
}
