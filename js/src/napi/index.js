const path = require('node:path');

const bindingDir = path.resolve(__dirname, '../../native/napi');

const napi = require(bindingDir);

let greeting = napi.greet('hello from napi');
console.log(greeting);
let fib = napi.fibonacci(41);
console.log('fib: ', fib);
