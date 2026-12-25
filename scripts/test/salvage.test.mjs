import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { salvagePlan, wipBranch, salvageNote, saveWork } from '../lib/salvage.mjs';
import { git } from '../lib/claim.mjs';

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

// saveWork against a real repository with a local bare remote.

function scratchRepo() {
  const root = mkdtempSync(join(tmpdir(), 'salvage-'));
  const remote = join(root, 'remote.git'), work = join(root, 'work');
  git(['init', '--quiet', '--bare', '-b', 'main', remote]);
  git(['clone', '--quiet', remote, work]);
  for (const [k, v] of [['user.name', 'test'], ['user.email', 'test@example.invalid'], ['commit.gpgsign', 'false']]) git(['config', k, v], { cwd: work });
  writeFileSync(join(work, '.gitignore'), 'node_modules/\n');
  writeFileSync(join(work, 'README.md'), 'hello\n');
  git(['add', '-A'], { cwd: work });
  git(['commit', '--quiet', '-m', 'init'], { cwd: work });
  git(['push', '--quiet', 'origin', 'HEAD:main'], { cwd: work });
  git(['switch', '--quiet', '-c', '12-task'], { cwd: work });
  git(['commit', '--quiet', '--allow-empty', '-m', 'chore: claim'], { cwd: work });
  git(['push', '--quiet', '-u', 'origin', '12-task'], { cwd: work });
  return { remote, work };
}
const opts = (extra) => ({ name: 'worker-9', ended: 'was stopped after 120 minutes', git, defaultBranch: () => 'main', ...extra });
const remoteLog = (remote, ref) => git(['log', '--format=%s', ref], { cwd: remote }).split('\n');

test('saveWork pushes unpushed commits and commits leftover files', () => {
  const { remote, work } = scratchRepo();
  writeFileSync(join(work, 'a.rs'), 'fn a() {}\n');
  git(['add', 'a.rs'], { cwd: work });
  git(['commit', '--quiet', '-m', 'feat: a'], { cwd: work });
  writeFileSync(join(work, 'b.rs'), 'fn b() {}\n'); // never committed
  mkdirSync(join(work, 'node_modules'));
  writeFileSync(join(work, 'node_modules', 'x.js'), ''); // ignored
  mkdirSync(join(work, '.codex'));
  writeFileSync(join(work, '.codex', 'hooks.json'), '{}'); // never saved
  const r = saveWork(work, opts({ pushTo: '12-task' }));
  assert.deepEqual([r.pushedTo, r.commits, r.committed, r.error], ['12-task', 1, 1, undefined]);
  assert.deepEqual(remoteLog(remote, '12-task').slice(0, 3), ['wip: unfinished work from worker-9', 'feat: a', 'chore: claim']);
  const files = git(['ls-tree', '-r', '--name-only', '12-task'], { cwd: remote }).split('\n');
  assert.ok(files.includes('b.rs') && !files.some((p) => p.startsWith('node_modules/') || p.startsWith('.codex/')));
});

test('saveWork does nothing when the worktree matches its branch', () => {
  const { work } = scratchRepo();
  const r = saveWork(work, opts({ pushTo: 'agent-wip/12-task-x', compareTo: '12-task' }));
  assert.equal(r.pushedTo, undefined);
  assert.throws(() => git(['rev-parse', '--verify', 'origin/agent-wip/12-task-x'], { cwd: work }));
});

test('saveWork puts work for a PR branch on a backup branch and leaves the PR branch alone', () => {
  const { remote, work } = scratchRepo();
  writeFileSync(join(work, 'c.rs'), 'fn c() {}\n');
  const r = saveWork(work, opts({ pushTo: 'agent-wip/12-task-x', compareTo: '12-task' }));
  assert.equal(r.pushedTo, 'agent-wip/12-task-x');
  assert.equal(remoteLog(remote, '12-task')[0], 'chore: claim');
  assert.equal(remoteLog(remote, 'agent-wip/12-task-x')[0], 'wip: unfinished work from worker-9');
});

test('saveWork on a missing worktree reports nothing to save', () => {
  assert.deepEqual(saveWork(join(tmpdir(), 'no-such-worktree-xyz'), opts({ pushTo: 'b' })), {});
});
