use quote::{format_ident, quote};

use super::LovrEnum;

pub fn lovr_rs_gen_enum(m_enum: &LovrEnum) -> anyhow::Result<proc_macro2::TokenStream> {
    let enum_name = format_ident!("{}", m_enum.name);
    let enum_doc = &m_enum.description;
    let mut enum_vals_ucc = vec![];
    let mut enum_vals = vec![];
    let mut enum_docs = vec![];
    for val in &m_enum.values {
        use heck::ToUpperCamelCase;
        eprintln!("Identifier: {}", val.name);
        let new_identifier = convert_string(&val.name).to_upper_camel_case();
        eprintln!("Converted: {}", new_identifier);
        enum_vals_ucc.push(format_ident!("{}", new_identifier));
        enum_vals.push(val.name.clone());
        enum_docs.push(val.description.clone());
    }
    Ok(quote! {
        #[doc = #enum_doc]
        pub enum #enum_name {
            #(
                #[doc = #enum_docs]
                #enum_vals_ucc
            ),*
        }
        impl LovrEnum for #enum_name {
            fn to_str(&self) -> &'static str {
                match self {
                    #(#enum_name::#enum_vals_ucc => #enum_vals),*
                }
            }
            fn from_str(string: &str) -> Option<Self> {
                match string {
                    #(#enum_vals => Some(#enum_name::#enum_vals_ucc)),*
                    ,_ => None
                }
            }
        }
        impl IntoLua for #enum_name {
            fn into_lua(self, lua: &mlua::Lua) -> mlua::Result<mlua::Value> {
                Self::to_str(&self).into_lua(lua)
            }
        }
        impl FromLua for #enum_name {
            fn from_lua(value: mlua::Value, lua: &mlua::Lua) -> mlua::Result<Self> {
                let string_value = <String as mlua::FromLua>::from_lua(value,lua)?;
                let maybe_me = Self::from_str(&string_value);
                maybe_me.ok_or_else(||mlua::Error::FromLuaConversionError {
                    from: "string",
                    to: stringify!(#enum_name).to_string(),
                    message: Some(format!("{} not accepted as enum value of {}",string_value,stringify!(#enum_name)))
                })
            }
        }
    })
}

pub(crate) fn convert_string(string: &str) -> String {
    let mut new_string = String::new();
    let mut chars_iterator = string.chars();
    let Some(first_chara) = chars_iterator.next() else {
        return "Empty".to_string();
    };
    new_string.push_str(&convert_start_chara(first_chara));
    for chara in chars_iterator {
        new_string.push_str(&convert_non_start_chara(chara));
    }
    new_string
}

pub(crate) fn convert_start_chara(chara: char) -> String {
    if chara.is_numeric() {
        format!("N{}", chara)
    } else if chara.is_alphabetic() {
        format!("{}", chara)
    } else {
        format!("{}", unicode_names2::name(chara).unwrap())
    }
}

pub(crate) fn convert_non_start_chara(chara: char) -> String {
    if chara.is_numeric() {
        format!("{}", chara)
    } else if chara.is_alphabetic() {
        format!("{}", chara)
    } else {
        format!("{}", unicode_names2::name(chara).unwrap())
    }
}
