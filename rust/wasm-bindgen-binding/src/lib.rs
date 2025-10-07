use js_sys::Promise;
use serde::{Deserialize, Serialize};
use shared::{
    bump_ages as shared_bump_ages, fibonacci as shared_fibonacci, greet as shared_greet,
    sample_coordinates as shared_sample_coordinates, sum_numbers as shared_sum_numbers,
    summarize_people as shared_summarize_people, Coordinates as SharedCoordinates,
    PeopleSummary as SharedPeopleSummary, Person as SharedPerson,
};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::future_to_promise;

// `#[derive(Serialize, Deserialize)]` works with `serde_wasm_bindgen` so the
// values can cross the wasm boundary via structured cloning.
#[derive(Serialize, Deserialize)]
struct WasmPerson {
    name: String,
    age: u32,
}

/// Conversion glue so the shared crate continues to work with its own types.
impl From<WasmPerson> for SharedPerson {
    fn from(value: WasmPerson) -> Self {
        SharedPerson {
            name: value.name,
            age: value.age,
        }
    }
}

/// Converting the other way lets us hand results back to JS-ready structs.
impl From<SharedPerson> for WasmPerson {
    fn from(value: SharedPerson) -> Self {
        WasmPerson {
            name: value.name,
            age: value.age,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct WasmPeopleSummary {
    count: u32,
    youngest: u32,
    oldest: u32,
    #[serde(rename = "averageAge")]
    average_age: f64,
}

#[wasm_bindgen]
#[repr(transparent)]
pub struct Coordinates(SharedCoordinates);

#[wasm_bindgen]
impl Coordinates {
    #[wasm_bindgen(getter)]
    pub fn x(&self) -> f64 {
        self.0.x
    }

    #[wasm_bindgen(getter)]
    pub fn y(&self) -> f64 {
        self.0.y
    }
}

/// Mirror the summary struct so serialization stays consistent across backends.
impl From<SharedPeopleSummary> for WasmPeopleSummary {
    fn from(value: SharedPeopleSummary) -> Self {
        WasmPeopleSummary {
            count: value.count,
            youngest: value.youngest,
            oldest: value.oldest,
            average_age: value.average_age,
        }
    }
}

/// `#[wasm_bindgen]` exposes the function to JS consumers of the wasm module.
#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    shared_greet(name, "Wasm")
}

/// Export the synchronous fibonacci helper (no extra glue needed).
#[wasm_bindgen]
pub fn fibonacci(n: u32) -> u64 {
    shared_fibonacci(n)
}

/// `js_name` keeps the TS surface identical to napi/neon.
#[wasm_bindgen(js_name = bumpAges)]
pub fn bump_ages(people: JsValue, years: u32) -> Result<JsValue, JsValue> {
    let wasm_people: Vec<WasmPerson> = serde_wasm_bindgen::from_value(people)
        .map_err(|err| JsValue::from_str(&err.to_string()))?;
    let shared_people: Vec<SharedPerson> =
        wasm_people.into_iter().map(SharedPerson::from).collect();
    let updated: Vec<WasmPerson> = shared_bump_ages(shared_people, years)
        .into_iter()
        .map(WasmPerson::from)
        .collect();
    serde_wasm_bindgen::to_value(&updated).map_err(|err| JsValue::from_str(&err.to_string()))
}

/// Same rename trick for the summary helper.
#[wasm_bindgen(js_name = summarizePeople)]
pub fn summarize_people(people: JsValue) -> Result<JsValue, JsValue> {
    let wasm_people: Vec<WasmPerson> = serde_wasm_bindgen::from_value(people)
        .map_err(|err| JsValue::from_str(&err.to_string()))?;
    let shared_people: Vec<SharedPerson> =
        wasm_people.into_iter().map(SharedPerson::from).collect();
    let summary = shared_summarize_people(&shared_people);
    let wasm_summary = WasmPeopleSummary::from(summary);
    serde_wasm_bindgen::to_value(&wasm_summary).map_err(|err| JsValue::from_str(&err.to_string()))
}

/// `js_name` keeps the TS surface identical to napi/neon.
#[wasm_bindgen(js_name = sumNumbersAsync)]
pub fn sum_numbers_async(numbers: JsValue) -> Result<Promise, JsValue> {
    let values: Vec<u32> = serde_wasm_bindgen::from_value(numbers)
        .map_err(|err| JsValue::from_str(&err.to_string()))?;

    // `future_to_promise` wires a Rust future into the JS Promise API.
    Ok(future_to_promise(async move {
        let result = shared_sum_numbers(&values);
        serde_wasm_bindgen::to_value(&result).map_err(|err| JsValue::from_str(&err.to_string()))
    }))
}

#[wasm_bindgen(js_name = getCoordinatesPointer)]
pub fn get_coordinates_pointer() -> u32 {
    let coordinates = Coordinates(shared_sample_coordinates());
    let boxed = Box::new(coordinates);
    (Box::into_raw(boxed) as usize) as u32
}

#[wasm_bindgen(js_name = freeCoordinatesPointer)]
pub unsafe fn free_coordinates_pointer(ptr: u32) {
    if ptr == 0 {
        return;
    }

    let raw_ptr = ptr as usize as *mut Coordinates;
    drop(Box::from_raw(raw_ptr));
}
