use neon::prelude::*;
use neon::types::JsPromise;
use shared::{bump_ages, fibonacci, greet, sum_numbers, summarize_people, PeopleSummary, Person};
use std::thread;

// Neon operates with explicit handles tied to the active context; every JS
// value is borrowed via `cx`. That is why we map arguments manually instead of
// deriving conversions like we can with napi or wasm-bindgen.

// Each array element is a handle; we downcast one field at a time.
fn js_array_to_people(cx: &mut FunctionContext, array: Handle<JsArray>) -> NeonResult<Vec<Person>> {
    let len = array.len(cx);
    let mut people = Vec::with_capacity(len as usize);

    for i in 0..len {
        let value: Handle<JsValue> = array.get(cx, i)?;
        let obj = value.downcast_or_throw::<JsObject, _>(cx)?;
        let name = obj.get::<JsString, _, _>(cx, "name")?.value(cx);
        let age = obj.get::<JsNumber, _, _>(cx, "age")?.value(cx) as u32;
        people.push(Person { name, age });
    }

    Ok(people)
}

/// Converts a JS array using Neon handles; values stay borrowed until converted.
fn js_array_to_numbers(cx: &mut FunctionContext, array: Handle<JsArray>) -> NeonResult<Vec<u32>> {
    let len = array.len(cx);
    let mut numbers = Vec::with_capacity(len as usize);

    for i in 0..len {
        let value: Handle<JsValue> = array.get(cx, i)?;
        let num = value.downcast_or_throw::<JsNumber, _>(cx)?.value(cx) as u32;
        numbers.push(num);
    }

    Ok(numbers)
}

fn people_to_js_array<'a>(
    cx: &mut FunctionContext<'a>,
    people: &[Person],
) -> JsResult<'a, JsArray> {
    let js_array = JsArray::new(cx, people.len() as u32);

    for (idx, person) in people.iter().enumerate() {
        let js_person = JsObject::new(cx);
        let name = cx.string(&person.name);
        let age = cx.number(person.age as f64);
        js_person.set(cx, "name", name)?;
        js_person.set(cx, "age", age)?;
        js_array.set(cx, idx as u32, js_person)?;
    }

    Ok(js_array)
}

fn summary_to_js_object<'a>(
    cx: &mut FunctionContext<'a>,
    summary: &PeopleSummary,
) -> JsResult<'a, JsObject> {
    let js_summary = JsObject::new(cx);
    let count = cx.number(summary.count as f64);
    let youngest = cx.number(summary.youngest as f64);
    let oldest = cx.number(summary.oldest as f64);
    let average_age = cx.number(summary.average_age);

    js_summary.set(cx, "count", count)?;
    js_summary.set(cx, "youngest", youngest)?;
    js_summary.set(cx, "oldest", oldest)?;
    js_summary.set(cx, "averageAge", average_age)?;
    Ok(js_summary)
}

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

fn js_bump_ages(mut cx: FunctionContext) -> JsResult<JsArray> {
    let people_arg = cx.argument::<JsArray>(0)?;
    let years = cx.argument::<JsNumber>(1)?.value(&mut cx) as u32;
    let people = js_array_to_people(&mut cx, people_arg)?;
    let updated = bump_ages(people, years);
    people_to_js_array(&mut cx, &updated)
}

fn js_summarize_people(mut cx: FunctionContext) -> JsResult<JsObject> {
    let people_arg = cx.argument::<JsArray>(0)?;
    let people = js_array_to_people(&mut cx, people_arg)?;
    let summary = summarize_people(&people);
    summary_to_js_object(&mut cx, &summary)
}

/// Spawned threads hand control back to JS via a Channel; this mirrors napi's AsyncTask.
fn js_sum_numbers_async(mut cx: FunctionContext) -> JsResult<JsPromise> {
    let numbers_arg = cx.argument::<JsArray>(0)?;
    let numbers = js_array_to_numbers(&mut cx, numbers_arg)?;
    let channel = cx.channel();
    let (deferred, promise) = cx.promise();

    thread::spawn(move || {
        let result = sum_numbers(&numbers);
        // JS handles must be produced inside the settle closure where the main thread context lives.
        deferred.settle_with(&channel, move |mut cx| Ok(cx.number(result as f64)));
    });

    Ok(promise)
}

/// `#[neon::main]` registers module exports when Node loads the addon.
#[neon::main]
fn main(mut cx: ModuleContext) -> NeonResult<()> {
    cx.export_function("greet", js_greet)?;
    cx.export_function("fibonacci", js_fibonacci)?;
    cx.export_function("bumpAges", js_bump_ages)?;
    cx.export_function("summarizePeople", js_summarize_people)?;
    cx.export_function("sumNumbersAsync", js_sum_numbers_async)?;
    Ok(())
}
