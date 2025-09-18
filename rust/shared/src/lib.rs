use rayon::prelude::*;

pub fn fibonacci(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => {
            let mut prev = 0_u64;
            let mut curr = 1_u64;
            for _ in 2..=n {
                let next = prev + curr;
                prev = curr;
                curr = next;
            }
            curr
        }
    }
}

pub fn greet(name: &str, origin: &str) -> String {
    format!("{origin}: {name}.")
}

pub fn parallel_sum_squares(numbers: Vec<i32>) -> i64 {
    numbers
        .into_par_iter()
        .map(|n| (n as i64) * (n as i64))
        .sum()
}

pub fn parallel_fibonacci_sequence(count: u32) -> Vec<u64> {
    (0..count)
        .into_par_iter()
        .map(|n| fibonacci(n))
        .collect()
}
