use napi::bindgen_prelude::*;
use napi_derive::napi;
use shared::{fibonacci as shared_fibonacci, greet as shared_greet};

#[napi]
pub fn greet(name: String) -> String {
    shared_greet(&name, "Napi")
}

#[napi]
pub fn fibonacci(n: u32) -> u64 {
    shared_fibonacci(n)
}
