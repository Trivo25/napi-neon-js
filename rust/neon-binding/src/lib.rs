use neon::prelude::*;
use shared::{fibonacci, greet};

fn js_greet(mut cx: FunctionContext) -> JsResult<JsString> {
    let name_arg = cx.argument::<JsString>(0)?.value(&mut cx);
    let message = greet(&name_arg, "Neon");
    Ok(cx.string(message))
}

fn js_fibonacci(mut cx: FunctionContext) -> JsResult<JsNumber> {
    let n = cx.argument::<JsNumber>(0)?.value(&mut cx);
    let n = n as u32;
    let value = fibonacci(n);
    Ok(cx.number(value as f64))
}

#[neon::main]
fn main(mut cx: ModuleContext) -> NeonResult<()> {
    cx.export_function("greet", js_greet)?;
    cx.export_function("fibonacci", js_fibonacci)?;
    Ok(())
}
