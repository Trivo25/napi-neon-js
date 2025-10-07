#[cfg(not(target_arch = "wasm32"))]
use rayon::prelude::*;

#[derive(Clone, Debug)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

#[derive(Clone, Debug)]
pub struct PeopleSummary {
    pub count: u32,
    pub youngest: u32,
    pub oldest: u32,
    pub average_age: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Coordinates {
    pub x: f64,
    pub y: f64,
}

pub fn sample_coordinates() -> Coordinates {
    Coordinates {
        x: 12.34,
        y: -56.78,
    }
}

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

pub fn bump_ages(people: Vec<Person>, years: u32) -> Vec<Person> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        return people
            .into_par_iter()
            .map(|mut person| {
                person.age = person.age.saturating_add(years);
                person
            })
            .collect();
    }

    #[cfg(target_arch = "wasm32")]
    {
        people
            .into_iter()
            .map(|mut person| {
                person.age = person.age.saturating_add(years);
                person
            })
            .collect()
    }
}

pub fn summarize_people(people: &[Person]) -> PeopleSummary {
    let count = people.len() as u32;

    if count == 0 {
        return PeopleSummary {
            count: 0,
            youngest: 0,
            oldest: 0,
            average_age: 0.0,
        };
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        // par_iter() invokes rayon features
        let sum_age: f64 = people.par_iter().map(|person| person.age as f64).sum();
        let youngest = people
            .par_iter()
            .map(|person| person.age)
            .reduce(|| u32::MAX, |a, b| a.min(b));
        let oldest = people
            .par_iter()
            .map(|person| person.age)
            .reduce(|| u32::MIN, |a, b| a.max(b));

        return PeopleSummary {
            count,
            youngest,
            oldest,
            average_age: sum_age / count as f64,
        };
    }

    #[cfg(target_arch = "wasm32")]
    {
        let sum_age: f64 = people.iter().map(|person| person.age as f64).sum();
        let youngest = people.iter().map(|person| person.age).min().unwrap_or(0);
        let oldest = people.iter().map(|person| person.age).max().unwrap_or(0);

        return PeopleSummary {
            count,
            youngest,
            oldest,
            average_age: sum_age / count as f64,
        };
    }
}

/// Parallel sum feeds native bindings via rayon; wasm builds fall back to a sequential iterator.
pub fn sum_numbers(numbers: &[u32]) -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        return numbers.par_iter().map(|value| *value as u64).sum();
    }

    #[cfg(target_arch = "wasm32")]
    {
        numbers.iter().map(|value| *value as u64).sum()
    }
}
