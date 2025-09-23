const path = require('node:path');

const bindingDir = path.resolve(__dirname, '../../native/napi');
const napi = require(bindingDir);

async function main() {
  const greeting = napi.greet('hello from napi');
  console.log(greeting);
  const fib = napi.fibonacci(41);
  console.log('fib: ', fib);

  const samplePeople = [
    { name: 'Ada Lovelace', age: 28 },
    { name: 'Grace Hopper', age: 35 },
    { name: 'Linus Torvalds', age: 30 },
  ];

  const summary = napi.summarizePeople(samplePeople);
  console.log('summary: ', summary);
  const aged = napi.bumpAges(samplePeople, 5);
  console.log('aged: ', aged);

  const numbers = [10, 20, 30, 40, 50];
  // N-API's `AsyncTask` returns a real Promise, so plain `await` works here.
  const sum = await napi.sumNumbersAsync(numbers);
  console.log('sumNumbersAsync result: ', sum);
}

main().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
