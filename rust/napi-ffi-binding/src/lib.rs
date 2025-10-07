use napi::bindgen_prelude::*;
use napi::{Env, JsNumber};
use napi_derive::napi;
use shared::{
    bump_ages as shared_bump_ages, fibonacci as shared_fibonacci, greet as shared_greet,
    sample_coordinates as shared_sample_coordinates, sum_numbers as shared_sum_numbers,
    summarize_people as shared_summarize_people, Coordinates as SharedCoordinates,
    PeopleSummary as SharedPeopleSummary, Person as SharedPerson,
};

/// The `#[napi(object)]` macro tells napi-derive to treat this struct as a
/// plain JS object (fields become enumerable properties). JS callers can hand
/// us `{ name: string, age: number }` and the macro generates the glue code.
/// JS objects arriving from N-API are copied into this owned Rust struct.
#[napi(object)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

/// We convert to the shared struct so every backend reuses the same logic.
/// The `From` impl is required because napi hands us `Person` while the shared
/// crate expects `shared::Person`.
impl From<Person> for SharedPerson {
    fn from(value: Person) -> Self {
        SharedPerson {
            name: value.name,
            age: value.age,
        }
    }
}

impl From<SharedPerson> for Person {
    fn from(value: SharedPerson) -> Self {
        Person {
            name: value.name,
            age: value.age,
        }
    }
}

/// `#[napi(object)]` also drives the conversion back into a JS object when we
/// return a summary to JavaScript.
#[napi(object)]
pub struct PeopleSummary {
    pub count: u32,
    pub youngest: u32,
    pub oldest: u32,
    #[napi(js_name = "averageAge")]
    pub average_age: f64,
}

/// Symmetric `From` lets us translate the shared summary back into napi's shape.
impl From<SharedPeopleSummary> for PeopleSummary {
    fn from(value: SharedPeopleSummary) -> Self {
        PeopleSummary {
            count: value.count,
            youngest: value.youngest,
            oldest: value.oldest,
            average_age: value.average_age,
        }
    }
}

#[napi(object)]
pub struct Coordinates {
    pub x: f64,
    pub y: f64,
}

impl From<SharedCoordinates> for Coordinates {
    fn from(value: SharedCoordinates) -> Self {
        Coordinates {
            x: value.x,
            y: value.y,
        }
    }
}

/// `#[napi]` exposes the function as `exports.greet` in the generated addon.
#[napi]
pub fn greet(name: String) -> String {
    shared_greet(&name, "Napi")
}

/// Simple passthrough binding for the synchronous fibonacci helper.
#[napi]
pub fn fibonacci(n: u32) -> u64 {
    shared_fibonacci(n)
}

/// `js_name` keeps the JS API aligned across all backends.
#[napi(js_name = "bumpAges")]
pub fn bump_ages(people: Vec<Person>, years: u32) -> Vec<Person> {
    let shared_people: Vec<SharedPerson> = people.into_iter().map(SharedPerson::from).collect();
    shared_bump_ages(shared_people, years)
        .into_iter()
        .map(Person::from)
        .collect()
}

/// Same rename pattern so TS can swap implementations without branching.
#[napi(js_name = "summarizePeople")]
pub fn summarize_people(people: Vec<Person>) -> PeopleSummary {
    let shared_people: Vec<SharedPerson> = people.into_iter().map(SharedPerson::from).collect();
    shared_summarize_people(&shared_people).into()
}

#[napi(js_name = "getCoordinates")]
pub fn get_coordinates() -> Coordinates {
    shared_sample_coordinates().into()
}

/// This task struct carries inputs into libuv's background pool.
pub struct SumNumbersTask {
    numbers: Vec<u32>,
}

/// Implementing `Task` tells napi how to drive the JS Promise lifecycle.
impl Task for SumNumbersTask {
    type Output = u64;
    type JsValue = JsNumber;

    fn compute(&mut self) -> Result<Self::Output> {
        Ok(shared_sum_numbers(&self.numbers))
    }

    fn resolve(&mut self, env: Env, output: Self::Output) -> Result<Self::JsValue> {
        // We must allocate the JS number inside the provided env; napi finalizes the Promise.
        env.create_double(output as f64)
    }
}

/// `AsyncTask` runs on Node's libuv pool; no extra runtime is required.
#[napi(js_name = "sumNumbersAsync")]
pub fn sum_numbers_async(numbers: Vec<u32>) -> AsyncTask<SumNumbersTask> {
    AsyncTask::new(SumNumbersTask { numbers })
}
