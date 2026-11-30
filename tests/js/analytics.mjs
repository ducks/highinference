import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const source = readFileSync(new URL('../../static/js/site.js', import.meta.url), 'utf8');
function browser(origin = 'https://highinference.dev') {
  const listeners = new Map();
  let script;
  const context = {
    URLSearchParams,
    location: { origin, pathname: '/strains', search: '?q=llama&sort=name&license=' },
    localStorage: { getItem() {} },
    matchMedia: () => ({ matches: false }),
    document: {
      title: 'Directory', documentElement: { dataset: {} },
      querySelector: () => null, getElementById: () => null,
      addEventListener(name, fn) {
        listeners.set(name, [...(listeners.get(name) || []), fn]);
      },
      createElement: () => ({ dataset: {}, addEventListener(name, fn) { this[name] = fn; } }),
      head: { appendChild(element) { script = element; } },
    },
  };
  context.window = context;
  vm.runInNewContext(source, context);
  return {
    context, get script() { return script; },
    emit(name, target = 'results') {
      for (const fn of listeners.get(name) || []) fn({ detail: { target: { id: target } } });
    },
  };
}
const b = browser();
assert.equal(b.context.goatcounter.path, '/strains?q=llama');
// A successful update before the async tracker loads is queued.
b.context.location.search = '?sort=name&q=qwen&license=apache-2.0';
b.emit('htmx:afterSwap');
const counts = [];
b.context.goatcounter.count = (value) => counts.push(value.path);
b.script.load();
assert.deepEqual(counts, ['/strains?license=apache-2.0&q=qwen']);
// Repeated submit/change events and equivalent query ordering count only once.
b.context.location.search = '?q=qwen&license=apache-2.0';
b.emit('htmx:afterSwap');
assert.equal(counts.length, 1);
b.context.location.search = '?q=gemma';
b.emit('htmx:responseError');
b.emit('htmx:afterSwap', 'unrelated');
assert.equal(counts.length, 1);
b.emit('htmx:afterSwap');
assert.equal(counts.at(-1), '/strains?q=gemma');
b.context.location.search = '?q=qwen&license=apache-2.0';
b.emit('htmx:historyRestore');
assert.equal(counts.length, 3);
b.emit('htmx:afterSwap');
assert.equal(counts.length, 3);
const local = browser('http://localhost:3000');
assert.equal(local.script, undefined);
assert.equal(local.context.goatcounter, undefined);
console.log('Analytics checks passed: query paths, async loading, deduplication, errors, history, production-only.');
