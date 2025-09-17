const path = require('node:path');

const bindingDir = path.resolve(__dirname, '../../native/neon');

const neon = require(bindingDir);

let greeting = neon.greet('hello from neon');
console.log(greeting);
let fib = neon.fibonacci(41);
console.log('fib: ', fib);
