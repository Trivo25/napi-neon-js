use napi::bindgen_prelude::*;
use napi_derive::napi;
use shared::{
    fibonacci as shared_fibonacci, greet as shared_greet, parallel_fibonacci_sequence,
    parallel_sum_squares,
};

#[napi]
pub fn greet(name: String) -> String {
    shared_greet(&name, "Napi")
}

#[napi]
pub fn fibonacci(n: u32) -> u64 {
    shared_fibonacci(n)
}

#[napi]
pub fn parallel_sum_squares(numbers: Vec<i32>) -> i64 {
    parallel_sum_squares(numbers)
}

#[napi]
pub fn parallel_fibonacci_sequence(count: u32) -> Vec<u64> {
    parallel_fibonacci_sequence(count)
}
