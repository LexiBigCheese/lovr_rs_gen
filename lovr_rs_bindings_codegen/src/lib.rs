pub mod gen_enums;
pub mod gen_fn_impls;
pub mod gen_fn_variant;
pub mod gen_fn_variants;
pub mod gen_mod_objs;
pub mod gen_new_variant_ident;
pub mod gen_new_variant_idents;
pub mod get_mod_level_idents;

use std::path::Path;

use anyhow::Context;
use heck::ToUpperCamelCase;
use mlua::LuaSerdeExt;
use quote::{format_ident, quote};
use serde::Deserialize;

use crate::get_mod_level_idents::get_mod_level_idents;

#[derive(Deserialize, Debug)]
pub struct LovrApi {
    pub modules: Vec<LovrModule>,
}

#[derive(Deserialize, Debug)]
pub struct LovrModule {
    pub name: String,
    pub tag: Option<String>,
    pub summary: String,
    pub description: String,
    pub key: String,
    pub enums: Vec<LovrEnum>,
    pub functions: Vec<LovrFn>,
    pub objects: Vec<LovrObject>,
}

#[derive(Deserialize, Debug)]
pub struct LovrEnum {
    pub name: String,
    pub summary: String,
    pub description: String,
    pub key: String,
    pub module: String,
    pub values: Vec<LovrEnumValue>,
}

#[derive(Deserialize, Debug)]
pub struct LovrEnumValue {
    pub name: String,
    pub description: String,
}

#[derive(Deserialize, Debug)]
pub struct LovrObject {
    pub name: String,
    pub summary: String,
    #[serde(default)]
    pub description: String,
    pub key: String,
    pub module: String,
    #[serde(default)]
    pub constructors: Vec<String>,
    pub methods: Vec<LovrFn>,
}

#[derive(Deserialize, Debug)]
pub struct LovrFn {
    pub name: String,
    pub summary: String,
    #[serde(default)]
    pub description: String,
    pub key: String,
    pub module: String,
    #[serde(default)]
    pub related: Vec<String>,
    pub variants: Vec<LovrVariant>,
}

#[derive(Deserialize, Debug)]
pub struct LovrVariant {
    pub arguments: Vec<LovrArgument>,
    pub returns: Vec<LovrReturn>,
}

#[derive(Deserialize, Debug)]
pub struct LovrArgument {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(default)]
    pub description: String,
    pub default: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct LovrReturn {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(default)]
    pub description: String,
}

pub fn lovr_rs_bindings_main(out_dir: String, init_lua: &str) -> anyhow::Result<()> {
    let lua = mlua::Lua::new();
    let lovr_api = lua
        .load(init_lua)
        .eval::<mlua::Value>()
        .context("loading lua")?;
    let lovr_api = lua
        .from_value::<LovrApi>(lovr_api)
        .context("deserializing the table")?;
    let out_path = Path::new(&out_dir).join("out.debug");
    std::fs::write(&out_path, format!("Lovr Api\n{:#?}", lovr_api))?;
    let genned_ts = lovr_rs_modules_gen(&lovr_api).context("gen modules")?;
    let genned_ts_string = format!("{}", genned_ts);
    let out_path = Path::new(&out_dir).join("lovr_unformatted_bindings.rs");
    std::fs::write(&out_path, &genned_ts_string)?;
    let syn_tree = syn::parse_file(&genned_ts_string).context("parsing generated code")?;
    let formatted = prettyplease::unparse(&syn_tree);
    let out_path = Path::new(&out_dir).join("lovrbindings.rs");
    std::fs::write(&out_path, formatted)?;
    Ok(())
}

fn lovr_rs_modules_gen(api: &LovrApi) -> anyhow::Result<proc_macro2::TokenStream> {
    let mut mods_out = vec![];
    for module in &api.modules {
        let mod_out = lovr_rs_gen_module(module)?;
        mods_out.push(mod_out);
    }
    Ok(quote! {
        #(#mods_out)*
    })
}

fn lovr_rs_gen_module(module: &LovrModule) -> anyhow::Result<proc_macro2::TokenStream> {
    let mut enums_out = vec![];
    for m_enum in &module.enums {
        let enum_out = gen_enums::lovr_rs_gen_enum(m_enum)?;
        enums_out.push(enum_out);
    }
    let mod_name = module.name.replace(".", "_");
    let mut mod_struct_name = mod_name.to_upper_camel_case();
    let mut module_idents = get_mod_level_idents(module);
    if !module_idents.insert(mod_struct_name.clone()) {
        mod_struct_name = "Mod".to_string() + &mod_struct_name;
        if !module_idents.insert(mod_struct_name.clone()) {
            panic!(
                "Uh Oh! Couldn't insert {} into {}",
                mod_struct_name, mod_name
            );
        }
    }
    let mut mod_impl_idents = Default::default();
    let mod_name = format_ident!("{}", mod_name);
    let mod_struct_name = format_ident!("{}", mod_struct_name);
    let mod_doc = &module.description;
    let mod_fns_idents = gen_new_variant_idents::gen_new_mod_variant_idents(
        &mut module_idents,
        &mut mod_impl_idents,
        module,
    );
    let mut mod_fns_mod = vec![]; //pub struct FuncName {}
    let mut mod_fns_modidents = vec![];
    let mut mod_fns_implidents = vec![];
    for (mod_level_ident, impl_level_ident, variant, fkey) in &mod_fns_idents {
        mod_fns_mod.push(gen_fn_variant::gen_mod_fn_variant(
            mod_level_ident,
            fkey,
            variant,
        ));
        mod_fns_modidents.push(mod_level_ident.clone());
        mod_fns_implidents.push(impl_level_ident.clone());
    }
    let mod_fns_docs = gen_fn_impls::gen_fn_impl_docs(&module.functions);
    let mod_fns_impl =
        gen_fn_impls::gen_mod_fn_impls(&mod_fns_modidents, &mod_fns_implidents, &mod_fns_docs);
    let mod_objs = gen_mod_objs::gen_mod_objs(&mut module_idents, module);
    // let mod_objs = todo!("pub mod #mod_name {{..., #mod_objs}}");
    Ok(quote! {
        #[doc = #mod_doc]
        pub mod #mod_name {
            use super::LovrEnum;
            use super::LovrModule;
            use mlua::FromLua;
            use mlua::IntoLua;
            pub struct #mod_struct_name<'a>(&'a mlua::Lua);
            impl<'a> LovrModule for #mod_struct_name<'a> {
                fn lovr_lua(&self) -> &mlua::Lua {
                    &self.0
                }
            }
            impl<'a> #mod_struct_name<'a> {
                pub fn lovr_new(lua: &'a mlua::Lua) -> #mod_struct_name<'a> {
                    #mod_struct_name(lua)
                }
                #mod_fns_impl
            }
            #(#mod_fns_mod)*
            #mod_objs
            #(#enums_out)*
        }
    })
}
