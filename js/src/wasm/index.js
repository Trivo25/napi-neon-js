const path = require('node:path');

const pkgPath = path.resolve(
  __dirname,
  '../../../rust/wasm-bindgen-binding/pkg/wasm_bindgen_binding.js'
);

const wasmModule = require(pkgPath);
let greeting = wasmModule.greet('hello from wasm');
console.log(greeting);
let fib = wasmModule.fibonacci(41);
console.log('fib: ', fib);
