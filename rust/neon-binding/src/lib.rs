use neon::prelude::*;
use shared::{fibonacci, greet, parallel_fibonacci_sequence, parallel_sum_squares};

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

fn js_parallel_sum_squares(mut cx: FunctionContext) -> JsResult<JsNumber> {
    let array = cx.argument::<JsArray>(0)?;
    let numbers: Vec<i32> = array
        .to_vec(&mut cx)?
        .into_iter()
        .map(|v| v.downcast::<JsNumber, _>(&mut cx).unwrap().value(&mut cx) as i32)
        .collect();

    let result = parallel_sum_squares(numbers);
    Ok(cx.number(result as f64))
}

fn js_parallel_fibonacci_sequence(mut cx: FunctionContext) -> JsResult<JsArray> {
    let count = cx.argument::<JsNumber>(0)?.value(&mut cx) as u32;
    let sequence = parallel_fibonacci_sequence(count);

    let js_array = cx.empty_array();
    for (i, value) in sequence.iter().enumerate() {
        let js_value = cx.number(*value as f64);
        js_array.set(&mut cx, i as u32, js_value)?;
    }

    Ok(js_array)
}

#[neon::main]
fn main(mut cx: ModuleContext) -> NeonResult<()> {
    cx.export_function("greet", js_greet)?;
    cx.export_function("fibonacci", js_fibonacci)?;
    cx.export_function("parallelSumSquares", js_parallel_sum_squares)?;
    cx.export_function("parallelFibonacciSequence", js_parallel_fibonacci_sequence)?;
    Ok(())
}
