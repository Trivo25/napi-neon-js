const path = require('node:path');

const bindingDir = path.resolve(__dirname, '../../native/napi');
const napi = require(bindingDir);

async function main() {
  const greeting = napi.greet('hello from napi');
  console.log(greeting);

  const coordinates = napi.getCoordinates();
  console.log('coordinates (napi): ', coordinates);
}

main().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});
