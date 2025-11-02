pub trait LovrEnum: Sized {
    fn to_str(&self) -> &'static str;
    fn from_str(string: &str) -> Option<Self>;
}

pub enum LovrCallable {
    Table(mlua::Table),
    UserData(mlua::AnyUserData),
    Func(mlua::Function),
}

impl mlua::FromLua for LovrCallable {
    fn from_lua(value: mlua::Value, lua: &mlua::Lua) -> mlua::Result<Self> {
        let from = value.type_name();
        match value {
            mlua::Value::Table(t) => Ok(LovrCallable::Table(t)),
            mlua::Value::UserData(u) => Ok(LovrCallable::UserData(u)),
            mlua::Value::Function(f) => Ok(LovrCallable::Func(f)),
            _ => Err(mlua::Error::FromLuaConversionError {
                from,
                to: "LovrCallable".to_string(),
                message: None,
            }),
        }
    }
}

impl LovrCallable {
    pub fn call<R: mlua::FromLuaMulti>(self, args: impl mlua::IntoLuaMulti) -> mlua::Result<R> {
        use mlua::ObjectLike;
        match self {
            LovrCallable::Table(table) => table.call(args),
            LovrCallable::UserData(any_user_data) => any_user_data.call(args),
            LovrCallable::Func(function) => function.call(args),
        }
    }
}

pub trait LovrModule {
    fn lovr_lua(&self) -> &mlua::Lua;
}

pub enum LovrObjectLike {
    Table(mlua::Table),
    UserData(mlua::AnyUserData),
}

impl mlua::FromLua for LovrObjectLike {
    fn from_lua(value: mlua::Value, lua: &mlua::Lua) -> mlua::Result<Self> {
        let from = value.type_name();
        match value {
            mlua::Value::Table(t) => Ok(LovrObjectLike::Table(t)),
            mlua::Value::UserData(u) => Ok(LovrObjectLike::UserData(u)),
            _ => Err(mlua::Error::FromLuaConversionError {
                from,
                to: "LovrObjectLike".to_string(),
                message: None,
            }),
        }
    }
}

impl mlua::IntoLua for LovrObjectLike {
    fn into_lua(self, lua: &mlua::Lua) -> mlua::Result<mlua::Value> {
        match self {
            LovrObjectLike::Table(table) => Ok(mlua::Value::Table(table)),
            LovrObjectLike::UserData(any_user_data) => Ok(mlua::Value::UserData(any_user_data)),
        }
    }
}

impl LovrObjectLike {
    pub fn call_method<R: mlua::FromLuaMulti>(
        &self,
        path: &str,
        args: impl mlua::IntoLuaMulti,
    ) -> mlua::Result<R> {
        use mlua::ObjectLike;
        match self {
            LovrObjectLike::Table(table) => table.call_method(path, args),
            LovrObjectLike::UserData(any_user_data) => any_user_data.call_method(path, args),
        }
    }
}

include!(concat!(env!("OUT_DIR"), "/lovrbindings.rs"));
