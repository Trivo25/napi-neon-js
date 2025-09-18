use shared::{
    fibonacci as shared_fibonacci, greet as shared_greet,
    parallel_fibonacci_sequence as shared_parallel_fibonacci_sequence,
    parallel_sum_squares as shared_parallel_sum_squares,
};
use wasm_bindgen::prelude::*;
use js_sys::Array;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

// Note: In WASM, Rayon falls back to sequential execution
// True WASM parallelization requires wasm-bindgen-rayon + special browser setup
#[wasm_bindgen]
pub fn get_rayon_info() -> String {
    format!("WASM: Rayon falls back to sequential execution (no true parallelization)")
}

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    shared_greet(name, "Wasm")
}

#[wasm_bindgen]
pub fn fibonacci(n: u32) -> u64 {
    shared_fibonacci(n)
}

#[wasm_bindgen]
pub fn parallel_sum_squares(numbers: Vec<i32>) -> i64 {
    console_log!("Running parallel_sum_squares with {} numbers", numbers.len());
    shared_parallel_sum_squares(numbers)
}

#[wasm_bindgen]
pub fn parallel_fibonacci_sequence(count: u32) -> Array {
    console_log!("Computing fibonacci sequence of length {}", count);
    let sequence = shared_parallel_fibonacci_sequence(count);

    let js_array = Array::new();
    for value in sequence {
        js_array.push(&JsValue::from(value));
    }
    js_array
}

#[wasm_bindgen]
pub fn parallel_sum_squares_worker(numbers: Vec<i32>) -> js_sys::Promise {
    use wasm_bindgen_futures::future_to_promise;

    future_to_promise(async move {
        let result = shared_parallel_sum_squares(numbers);
        Ok(JsValue::from(result))
    })
}

#[wasm_bindgen]
pub fn parallel_fibonacci_sequence_worker(count: u32) -> js_sys::Promise {
    use wasm_bindgen_futures::future_to_promise;

    future_to_promise(async move {
        let sequence = shared_parallel_fibonacci_sequence(count);
        let js_array = Array::new();
        for value in sequence {
            js_array.push(&JsValue::from(value));
        }
        Ok(JsValue::from(js_array))
    })
}
