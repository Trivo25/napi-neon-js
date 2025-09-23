const path = require('node:path');

const bindingDir = path.resolve(__dirname, '../../native/neon');
const neon = require(bindingDir);

async function main() {
  const greeting = neon.greet('hello from neon');
  console.log(greeting);
  const fib = neon.fibonacci(41);
  console.log('fib: ', fib);

  const samplePeople = [
    { name: 'Ada Lovelace', age: 28 },
    { name: 'Grace Hopper', age: 35 },
    { name: 'Linus Torvalds', age: 30 },
  ];

  const summary = neon.summarizePeople(samplePeople);
  console.log('summary: ', summary);
  const aged = neon.bumpAges(samplePeople, 5);
  console.log('aged: ', aged);

  const numbers = [10, 20, 30, 40, 50];
  // Neon resolves the Promise via a channel + Rust thread; usage is identical to napi from JS.
  const sum = await neon.sumNumbersAsync(numbers);
  console.log('sumNumbersAsync result: ', sum);
}

main().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
