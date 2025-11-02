use crate::{LovrArgument, LovrVariant};
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

pub fn gen_mod_fn_variant(variant_ident: &Ident, fkey: &str, variant: &LovrVariant) -> TokenStream {
    let argument_idents = gen_argument_idents(&variant.arguments);
    let variant_members = gen_variant_struct_members(&argument_idents);
    let variant_constructor = gen_fn_variant_constructor(&argument_idents);
    let variant_execute = gen_fn_execute(fkey, &argument_idents);
    let variant_setters = gen_variant_setters(&variant.arguments, &argument_idents);
    quote! {
        pub struct #variant_ident<'a> {
            lua_itself: &'a mlua::Lua,
            #variant_members
        }

        impl<'a> #variant_ident<'a> {
            #variant_constructor
            #variant_execute
            #variant_setters
        }
    }
}

pub fn gen_obj_fn_variant(
    variant_ident: &Ident,
    self_ident: &Ident,
    fname: &str,
    variant: &LovrVariant,
) -> TokenStream {
    let argument_idents = gen_argument_idents(&variant.arguments);
    let variant_members = gen_variant_struct_members(&argument_idents);
    let variant_constructor = gen_method_variant_constructor(&argument_idents, &self_ident);
    let variant_execute = gen_method_execute(fname, &argument_idents);
    let variant_setters = gen_variant_setters(&variant.arguments, &argument_idents);
    quote! {
        pub struct #variant_ident<'a,'b> {
            lua_itself: &'a mlua::Lua,
            lovr_self: &'b #self_ident,
            #variant_members
        }

        impl<'a,'b> #variant_ident<'a,'b> {
            #variant_constructor
            #variant_execute
            #variant_setters
        }
    }
}

fn gen_argument_idents(args: &[LovrArgument]) -> Vec<Ident> {
    use heck::ToSnakeCase;
    let mut args_idents = vec![];
    for arg in args {
        let arg_name = {
            let arg_name = arg.name.to_snake_case();
            if arg_name.is_empty() {
                arg.name.clone()
            } else {
                arg_name
            }
        };
        let arg_name = &arg_name;
        if arg_name == "..." {
            args_idents.push(format_ident!("arg")); //TODO: make it actually work using impl IntoLuaMulti
        } else if arg_name.starts_with("...") {
            let arg_name = &arg.name[3..];
            args_idents.push(format_ident!("{}", arg_name)); //TODO: make this also actually work
        } else if arg_name == "type" {
            args_idents.push(format_ident!("ty"));
        } else if arg_name == "loop" {
            args_idents.push(format_ident!("repeat"));
        } else {
            args_idents.push(format_ident!("{}", arg_name));
        }
    }
    args_idents
}

fn gen_variant_struct_members(idents: &[Ident]) -> TokenStream {
    quote! {
        #(#idents: mlua::Value),*
    }
}

fn gen_variant_struct_defaults(idents: &[Ident]) -> TokenStream {
    quote! {
        #(#idents: mlua::Value::Nil),*
    }
}

fn gen_variant_setters(args: &[LovrArgument], idents: &[Ident]) -> TokenStream {
    let mut docs: Vec<String> = vec![];
    for arg in args {
        docs.push(
            format!("Type: `{}`\n\n", arg.ty)
                + &(if let Some(default) = &arg.default {
                    arg.description.clone() + "\n\nDefault Value: `" + &default + "`"
                } else {
                    arg.description.clone()
                }),
        );
    }
    quote! {
        #(
            #[doc = #docs]
            pub fn #idents(self, value: impl mlua::IntoLua) -> mlua::Result<Self> {
                let lovr_value = mlua::IntoLua::into_lua(value,self.lua_itself)?;
                Ok(Self {#idents: lovr_value, ..self})
            }
        )*
    }
}

fn gen_method_execute(fname: &str, idents: &[Ident]) -> TokenStream {
    quote! {
        #[doc = "Executes this method using `self` as the arguments"]
        pub fn execute<R: mlua::FromLuaMulti>(self) -> mlua::Result<R> {
            self.lovr_self.call_method(#fname, (
                #(self.#idents),*
            ))
        }
        #[doc = "Executes this method using the provided arguments instead of `self`"]
        pub fn execute_direct<R: mlua::FromLuaMulti>(self,args: impl mlua::IntoLuaMulti) -> mlua::Result<R> {
            self.lovr_self.call_method(#fname, args)
        }
    }
}

fn gen_fn_execute(fkey: &str, idents: &[Ident]) -> TokenStream {
    quote! {
        #[doc = "Executes this function using `self` as the arguments"]
        pub fn execute<R: mlua::FromLuaMulti>(self) -> mlua::Result<R> {
            use mlua::ObjectLike;
            self.lua_itself.globals().get_path::<crate::LovrCallable>(#fkey)?.call((#(self.#idents),*))
        }
        #[doc = "Executes this function using the provided arguments instead of `self`"]
        pub fn execute_direct<R: mlua::FromLuaMulti>(self,args: impl mlua::IntoLuaMulti) -> mlua::Result<R> {
            use mlua::ObjectLike;
            self.lua_itself.globals().get_path::<crate::LovrCallable>(#fkey)?.call(args)
        }
    }
}

fn gen_method_variant_constructor(idents: &[Ident], self_ident: &Ident) -> TokenStream {
    let variant_struct_defaults = gen_variant_struct_defaults(idents);
    quote! {
        pub fn lovr_new(lua_itself: &'a mlua::Lua, lovr_self: &'b #self_ident) -> Self {
            Self {
                lua_itself,
                lovr_self,
                #variant_struct_defaults
            }
        }
    }
}

fn gen_fn_variant_constructor(idents: &[Ident]) -> TokenStream {
    let variant_struct_defaults = gen_variant_struct_defaults(idents);
    quote! {
        pub fn lovr_new(lua_itself: &'a mlua::Lua) -> Self {
            Self {
                lua_itself,
                #variant_struct_defaults
            }
        }
    }
}
