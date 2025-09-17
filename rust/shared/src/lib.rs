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
