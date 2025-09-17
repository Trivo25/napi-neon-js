use shared::{fibonacci as shared_fibonacci, greet as shared_greet};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    shared_greet(name, "Wasm")
}

#[wasm_bindgen]
pub fn fibonacci(n: u32) -> u64 {
    shared_fibonacci(n)
}
