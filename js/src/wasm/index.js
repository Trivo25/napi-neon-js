const path = require('node:path');

const pkgPath = path.resolve(
  __dirname,
  '../../../rust/wasm-bindgen-binding/pkg/wasm_bindgen_binding.js'
);

const wasmModule = require(pkgPath);

function wrap(ptr, Class) {
  const obj = Object.create(Class.prototype);
  obj.__wbg_ptr = ptr;
  return obj;
}

function unwrap(obj) {
  const ptr = obj.__wbg_ptr;
  if (ptr === undefined) {
    throw new Error('unwrap: missing ptr');
  }
  return ptr;
}

async function main() {
  const greeting = wasmModule.greet('hello from wasm');
  console.log(greeting);

  const coordinatesPtr = wasmModule.getCoordinatesPointer();

  const coordinatesHandle = wrap(coordinatesPtr, wasmModule.Coordinates);
  const coordinates = { x: coordinatesHandle.x, y: coordinatesHandle.y };
  console.log('coordinates (wasm via pointer): ', coordinates);
  /*   wasmModule.freeCoordinatesPointer(unwrap(coordinatesHandle));
  coordinatesHandle.__wbg_ptr = 0; */
}

main().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
