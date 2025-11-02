# Generated LÖVR Rust Bindings

You probably want to use https://github.com/LexiBigCheese/lovr_rs instead, but if you don't want to do that:

## Using as a dependency in your own crates

```toml
[dependencies]
lovr_rs_bindings = {git = "https://github.com/LexiBigCheese/lovr_rs_gen"}
```

Or

```bash
cargo add lovr_rs_bindings --git "https://github.com/LexiBigCheese/lovr_rs_gen"
```

## Generating and reading the documentation

```bash
git clone https://github.com/LexiBigCheese/lovr_rs_gen
cd lovr_rs_gen/lovr_rs_bindings
cargo doc
cd ../target/doc
python -m http.server 8080
```

then navigate to http://localhost:8080/lovr_rs_bindings/index.html and have a look around.

## Example Usage

```rust
use mlua::prelude::*;
struct State {
    x: f32,
    y: f32
}
pub fn do_something_with_headset(lua: &Lua, dt: f32,state: &mut State) -> LuaResult<()> {
    use lovr_rs_bindings::headset;
    let headset = headset::Headset::lovr_new(lua);
    let (x,y): (f32,f32) = headset.get_axis().device(headset::Device::Left)?.axis(headset::DeviceAxis::Thumbstick)?.execute()?;
    state.x += x * dt;
    state.y += y * dt;
    Ok(())
}
pub fn do_something_with_pass(lua: &Lua, pass: lovr_rs_bindings::graphics::Pass) -> LuaResult<()> {
    pass.cube().x(1)?.y(1)?.z(1)?.size(2)?.execute::<()>()?;
    Ok(())
}
```

## Notes

> [!CAUTION]
> Do not expect to use many functions in `lovr_rs_bindings::math::[Math Types]`
> This is because functions such as `lovr_rs_bindings::math::Math::vec30()` return `LightUserData`, which cannot be converted into `LovrObjectLike`.
> What this means is you cannot call methods on types such as lovr's `Vec3` and `Quat`, but you shouldn't need to as no functions other than those in `math` return those types.
