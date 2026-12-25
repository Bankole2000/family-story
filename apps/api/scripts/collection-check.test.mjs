import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { bruOperation, compare, normalizePath, specOperations } from './collection-check.mjs';

const bru = (method, url) => `meta {\n  name: x\n}\n\n${method} {\n  url: ${url}\n  body: none\n}\n`;

test('normalizes path parameters and trailing slashes', () => {
  assert.equal(normalizePath('/trees/{treeId}/people/'), '/trees/{}/people');
  assert.equal(normalizePath('/trees/:id?x=1'), '/trees/{}');
  // Bruno's variable syntax: two pairs of braces around the name.
  assert.equal(normalizePath(`/v1/trees/${'{'.repeat(2)}treeId${'}'.repeat(2)}`), '/v1/trees/{}');
  assert.equal(normalizePath('/'), '/');
});

test('lists every operation in a spec', () => {
  const spec = { paths: { '/health': { get: {} }, '/trees/{id}': { get: {}, delete: {} } } };
  assert.deepEqual(specOperations(spec), ['DELETE /trees/{}', 'GET /health', 'GET /trees/{}']);
});

test('reads the method and path of a .bru request', () => {
  assert.equal(bruOperation(bru('get', '{{baseUrl}}/health')), 'GET /health');
  assert.equal(bruOperation(bru('post', 'http://127.0.0.1:18084/trees/:id')), 'POST /trees/{}');
  assert.equal(bruOperation('meta {\n  name: folder\n}\n'), null);
});

function fixture(requests) {
  const dir = mkdtempSync(join(tmpdir(), 'bruno-check-'));
  const spec = join(dir, 'openapi.json');
  writeFileSync(spec, JSON.stringify({ paths: { '/health': { get: {} }, '/trees': { post: {} } } }));
  const col = join(dir, 'bruno');
  mkdirSync(join(col, 'environments'), { recursive: true });
  writeFileSync(join(col, 'environments', 'local.bru'), 'vars {\n  baseUrl: http://x\n}\n');
  requests.forEach(([m, u], i) => writeFileSync(join(col, `r${i}.bru`), bru(m, u)));
  return { spec, col };
}

test('passes when every operation has a request', () => {
  const { spec, col } = fixture([['get', '{{baseUrl}}/health'], ['post', '{{baseUrl}}/trees']]);
  assert.deepEqual(compare(spec, col).missing, []);
});

test('fails on a missing request and reports stale ones', () => {
  const { spec, col } = fixture([['get', '{{baseUrl}}/health'], ['get', '{{baseUrl}}/gone']]);
  const r = compare(spec, col);
  assert.deepEqual(r.missing, ['POST /trees']);
  assert.deepEqual(r.stale, ['GET /gone']);
});
