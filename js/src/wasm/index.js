const path = require('node:path');

const pkgPath = path.resolve(
  __dirname,
  '../../../rust/wasm-bindgen-binding/pkg/wasm_bindgen_binding.js'
);

const wasmModule = require(pkgPath);

async function main() {
  const greeting = wasmModule.greet('hello from wasm');
  console.log(greeting);
  const fib = wasmModule.fibonacci(41);
  console.log('fib: ', fib);

  const samplePeople = [
    { name: 'Ada Lovelace', age: 28 },
    { name: 'Grace Hopper', age: 35 },
    { name: 'Linus Torvalds', age: 30 },
  ];

  const summary = wasmModule.summarizePeople(samplePeople);
  console.log('summary: ', summary);
  const aged = wasmModule.bumpAges(samplePeople, 5);
  console.log('aged: ', aged);

  const numbers = [10, 20, 30, 40, 50];
  const sum = await wasmModule.sumNumbersAsync(numbers);
  console.log('sumNumbersAsync result: ', sum);
}

main().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
