const { parentPort, workerData } = require('worker_threads');
const path = require('node:path');

// Load the WASM module in the worker
const pkgPath = path.resolve(
  __dirname,
  '../../../rust/wasm-bindgen-binding/pkg/wasm_bindgen_binding.js'
);

const wasmModule = require(pkgPath);

parentPort.on('message', ({ task, data, workerId }) => {
  try {
    let result;

    switch (task) {
      case 'sum_squares':
        // Process chunk of numbers
        result = data.reduce((sum, n) => sum + (n * n), 0);
        break;

      case 'fibonacci':
        // Process chunk of fibonacci indices
        result = data.map(n => wasmModule.fibonacci(n));
        break;

      default:
        throw new Error(`Unknown task: ${task}`);
    }

    parentPort.postMessage({
      success: true,
      result,
      workerId,
      processedCount: data.length
    });
  } catch (error) {
    parentPort.postMessage({
      success: false,
      error: error.message,
      workerId
    });
  }
});