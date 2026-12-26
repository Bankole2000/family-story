#!/usr/bin/env node
// Fails when an operation in the OpenAPI spec has no request in the Bruno collection
// (TASK-005). Requests whose operation is no longer in the spec are reported as stale.
// Usage: node scripts/collection-check.mjs [--spec <openapi.json>] [--collection <dir>]
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const METHODS = ['get', 'post', 'put', 'patch', 'delete', 'options', 'head', 'trace'];

/**
 * `/trees/{id}`, `/trees/:id` and Bruno's double-brace variables (`/trees/` + treeId in two pairs of
 * braces) all become `/trees/{}`, so parameter names don't matter.
 */
export function normalizePath(path) {
  const p = path.split('?')[0].replace(/\/+$/, '') || '/';
  return p.replace(/\{\{[^}]+\}\}|\{[^}]+\}|:[A-Za-z_][A-Za-z0-9_]*/g, '{}');
}

/** `METHOD path` for every operation in an OpenAPI document. */
export function specOperations(spec) {
  const ops = [];
  for (const [path, item] of Object.entries(spec.paths ?? {})) {
    for (const method of METHODS) {
      if (item?.[method]) ops.push(`${method.toUpperCase()} ${normalizePath(path)}`);
    }
  }
  return ops.sort();
}

/** The `METHOD path` of one .bru request file, or null for files that aren't requests. */
export function bruOperation(text) {
  for (const method of METHODS) {
    const block = text.match(new RegExp(`^${method}\\s*\\{([\\s\\S]*?)^\\}`, 'm'));
    if (!block) continue;
    const url = block[1].match(/^\s*url:\s*(\S+)/m)?.[1];
    if (!url) return null;
    // Drop the {{baseUrl}} variable or any scheme and host in front of the path.
    const path = url.replace(/^\{\{[^}]+\}\}/, '').replace(/^[a-z]+:\/\/[^/]+/i, '');
    return `${method.toUpperCase()} ${normalizePath(path || '/')}`;
  }
  return null;
}

function bruFiles(dir) {
  const out = [];
  for (const name of readdirSync(dir)) {
    const full = join(dir, name);
    if (statSync(full).isDirectory()) {
      if (name !== 'environments' && name !== 'node_modules') out.push(...bruFiles(full));
    } else if (name.endsWith('.bru') && name !== 'folder.bru' && name !== 'collection.bru') {
      out.push(full);
    }
  }
  return out;
}

/** Compares a spec with a collection; returns { missing, stale, covered }. */
export function compare(specPath, collectionDir) {
  const ops = specOperations(JSON.parse(readFileSync(specPath, 'utf8')));
  const requests = new Map();
  for (const file of bruFiles(collectionDir)) {
    const op = bruOperation(readFileSync(file, 'utf8'));
    if (op) requests.set(op, relative(collectionDir, file));
  }
  return {
    covered: ops.filter((o) => requests.has(o)),
    missing: ops.filter((o) => !requests.has(o)),
    stale: [...requests.keys()].filter((o) => !ops.includes(o)).sort(),
  };
}

function main(argv) {
  const here = fileURLToPath(new URL('..', import.meta.url));
  const arg = (name, fallback) => {
    const i = argv.indexOf(name);
    return i >= 0 ? argv[i + 1] : fallback;
  };
  const spec = arg('--spec', join(here, '../../packages/api-contract/openapi.json'));
  const collection = arg('--collection', join(here, 'bruno'));
  const { covered, missing, stale } = compare(spec, collection);
  for (const s of stale) console.warn(`warning: request for ${s} has no operation in the spec`);
  if (missing.length) {
    for (const m of missing) console.error(`missing: no Bruno request for ${m}`);
    console.error(`Add a request for each in ${relative(process.cwd(), collection) || '.'}.`);
    return 1;
  }
  console.log(`Bruno collection covers all ${covered.length} operation(s) in the spec.`);
  return 0;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  process.exitCode = main(process.argv.slice(2));
}
