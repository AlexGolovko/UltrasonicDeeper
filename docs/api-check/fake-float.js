// A fake float for testing the apps without hardware. Path, port and messages come from
// ../sonar-api.yaml, and every 0.5 message is checked against its schema before it is sent.
//
//   node fake-float.js [mode] [port]      then type another mode + Enter to switch
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { createInterface } from 'node:readline';
import { Parser } from '@asyncapi/parser';
import Ajv from 'ajv';

const { document } = await new Parser().parse(readFileSync(new URL('../sonar-api.yaml', import.meta.url), 'utf8'));
if (!document) throw new Error('sonar-api.yaml is not valid, run: npm run check');
const { servers, channels, components } = document.json();
const { schemas, messages } = components;
const matches = new Ajv({ strict: false }).compile({ ...schemas.reading, additionalProperties: false });
const example = (name) => messages.reading.examples.find((e) => e.name === name).payload;

// The examples in the spec have a shortened echo. This one has the real size (see the spec).
function echo(depth) {
  const bytes = Buffer.alloc(1872, 8);
  if (depth) bytes.fill(255, Math.round(depth / 0.027), Math.round(depth / 0.027) + 10);
  return bytes.toString('base64');
}

// Goes between 2 and 5 m and back in 30 seconds.
const currentDepth = () => 3.5 + 1.5 * Math.sin((Date.now() / 30000) * 2 * Math.PI);

function fromSpec(name, changes) {
  const message = { ...example(name), ...changes };
  if (!matches(message)) throw new Error(`Does not match the spec: ${JSON.stringify(matches.errors)}`);
  return message;
}

// The spec describes 0.4 only in words: four fields, and 300 for every failure.
function from04(name, changes) {
  const { status, depth, battery, temperature } = { ...example(name), ...changes };
  return { status, depth, battery, temperature };
}

const modes = {
  depth: () => fromSpec('validDepth', { depth: currentDepth().toFixed(2), echo: echo(currentDepth()) }),
  'no-echo': () => fromSpec('noEcho', { echo: echo() }),
  broken: () => fromSpec('brokenSonar'),
  silence: () => null,
  0.4: () => from04('validDepth', { depth: currentDepth().toFixed(2) }),
  '0.4-no-echo': () => from04('noEcho', { status: '300' }),
};

let mode;
function setMode(name) {
  if (!Object.hasOwn(modes, name)) return console.log(`Modes: ${Object.keys(modes).join(', ')}`);
  mode = name;
  console.log(`Mode: ${mode}`);
}

// One unmasked websocket text frame. All messages are shorter than 64 KB.
function textFrame(text) {
  const body = Buffer.from(text);
  const header = body.length < 126 ? [0x81, body.length] : [0x81, 126, body.length >> 8, body.length & 255];
  return Buffer.concat([Buffer.from(header), body]);
}

const path = channels.sonar.address;
const port = Number(process.argv[3] ?? servers.float.host.split(':')[1]);
const clients = new Set();

const server = createServer((request, response) => response.writeHead(404).end());
server.on('upgrade', (request, socket) => {
  if (request.url !== path) return socket.end('HTTP/1.1 404 Not Found\r\n\r\n');
  const accept = createHash('sha1')
    .update(`${request.headers['sec-websocket-key']}258EAFA5-E914-47DA-95CA-C5AB0DC85B11`)
    .digest('base64');
  socket.write('HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n'
    + `Sec-WebSocket-Accept: ${accept}\r\n\r\n`);
  clients.add(socket);
  console.log(`Client joined, ${clients.size} connected`);
  // Like the float, ignore what a client sends, except its request to close.
  socket.on('data', (data) => { if ((data[0] & 15) === 8) socket.end(Buffer.from([0x88, 0])); });
  socket.on('error', () => {});
  socket.on('close', () => {
    clients.delete(socket);
    console.log(`Client left, ${clients.size} connected`);
  });
});
server.on('error', (error) => {
  console.error(error.code === 'EADDRINUSE'
    ? `Port ${port} is taken (on a Mac usually by AirPlay Receiver). Try: node fake-float.js depth 5001`
    : error.message);
  process.exit(1);
});

setMode(process.argv[2] ?? 'depth');
if (!mode) process.exit(1);
server.listen(port, () => console.log(`Fake float on ws://localhost:${port}${path}`));
setInterval(() => {
  const message = modes[mode]();
  if (message) for (const socket of clients) if (socket.writable) socket.write(textFrame(JSON.stringify(message)));
}, 200);
createInterface({ input: process.stdin }).on('line', (line) => setMode(line.trim()));
