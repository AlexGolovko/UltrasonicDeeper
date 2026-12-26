// Checks that ../sonar-api.yaml is valid AsyncAPI, and that the messages in the tests of the
// Rust firmware match it. Those tests make sure that the firmware really sends these messages.
import { readFileSync } from 'node:fs';
import { Parser } from '@asyncapi/parser';
import Ajv from 'ajv';

const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
const problems = [];

const { document, diagnostics } = await new Parser().parse(read('../sonar-api.yaml'));
for (const d of diagnostics) problems.push(`sonar-api.yaml:${d.range.start.line + 1}: ${d.message}`);

if (document) {
  const { schemas, messages } = document.json().components;
  // Apps ignore unknown fields, but the firmware must not send a field that the spec lacks.
  const matches = new Ajv({ strict: false }).compile({ ...schemas.reading, additionalProperties: false });
  const check = (source, message) => {
    if (!matches(message)) {
      const reasons = matches.errors.map((e) => `${e.instancePath} ${e.message} ${JSON.stringify(e.params)}`);
      problems.push(`${source}: ${JSON.stringify(message)}\n  ${reasons.join('\n  ')}`);
    }
  };

  const sent = [...read('../../firmware/rust/src/reading.rs').matchAll(/r#"(\{"status": "\d.*\})"#/g)]
    .map((match) => JSON.parse(match[1]));
  sent.forEach((message) => check('firmware', message));
  messages.reading.examples.forEach((example) => check('example in the spec', example.payload));

  for (const status of schemas.reading.properties.status.enum) {
    if (!sent.some((message) => message.status === status)) {
      problems.push(`reading.rs has no test message with status ${status}`);
    }
  }
}

problems.forEach((problem) => console.error(problem));
console.log(problems.length ? 'FAILED' : 'OK: the spec is valid and the firmware messages match it');
process.exitCode = problems.length ? 1 : 0;
