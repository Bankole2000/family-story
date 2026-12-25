import { test } from 'node:test';
import assert from 'node:assert/strict';
import { salvagePlan, wipBranch, salvageNote } from '../lib/salvage.mjs';

test('commits leftover work files and skips local tool folders', () => {
  const plan = salvagePlan([
    { path: 'apps/api/src/accounts.rs', bytes: 9000 },
    { path: 'apps/api/src/old.rs', bytes: null }, // deleted
    { path: '.codex/hooks.json', bytes: 100 },
    { path: '.claude/settings.local.json', bytes: 100 },
  ]);
  assert.deepEqual(plan.commit, ['apps/api/src/accounts.rs', 'apps/api/src/old.rs']);
  assert.deepEqual(plan.skipped, []);
});

test('leaves big files behind and names them', () => {
  const plan = salvagePlan([{ path: 'a.txt', bytes: 10 }, { path: 'dump.bin', bytes: 6_000_000 }]);
  assert.deepEqual(plan.commit, ['a.txt']);
  assert.equal(plan.skipped[0].path, 'dump.bin');
});

test('commits nothing when there are too many files', () => {
  const entries = Array.from({ length: 4 }, (_, i) => ({ path: `f${i}`, bytes: 1 }));
  const plan = salvagePlan(entries, { maxFiles: 3 });
  assert.deepEqual(plan.commit, []);
  assert.match(plan.skipped[0].why, /more than 3/);
});

test('backup branches live under agent-wip/ with a timestamp', () => {
  assert.equal(wipBranch('39-api-accounts', new Date('2026-12-25T22:07:41Z')), 'agent-wip/39-api-accounts-20261225-2207');
});

test('the note says what was saved and where', () => {
  assert.equal(salvageNote({}), 'It left no unpushed commits or uncommitted files.');
  assert.equal(salvageNote({ pushedTo: 'b', commits: 1, committed: 0 }), 'Saved 1 unpushed commit(s) to the branch `b`.');
  assert.match(salvageNote({ pushedTo: 'b', commits: 0, committed: 3, skipped: [{ path: 'x', why: 'over 5 MB' }] }),
    /3 uncommitted file\(s\), committed as work in progress to the branch `b`\. Not saved, still in the worktree: x \(over 5 MB\)\./);
  assert.match(salvageNote({ error: 'push refused' }), /couldn't be saved \(push refused\)/);
});
