// Saving an agent session's work when it ends unfinished (docs/GITHUB.md, Running agents).
// A session stopped at agents.sessionTimeoutMinutes can leave commits that were never pushed
// and files that were never committed; both live only in its worktree until something saves them.

import { existsSync, statSync } from 'node:fs';
import { join } from 'node:path';

/** Paths never committed from a leftover worktree: local tool folders and settings. */
export const SALVAGE_EXCLUDE = ['.codex/', '.claude/settings.local.json'];

export const SALVAGE_LIMITS = { maxFiles: 300, maxFileBytes: 5_000_000 };

/**
 * Which leftover files to commit. entries: [{ path, bytes }] (bytes null for a deleted file).
 * Ignored files never reach here (git's --exclude-standard). Too many files, or a file over the
 * size limit, usually means build output or downloads rather than work, so those stay behind.
 * @returns { { commit: string[], skipped: {path: string, why: string}[] } }
 */
export function salvagePlan(entries, limits = SALVAGE_LIMITS) {
  const { maxFiles, maxFileBytes } = { ...SALVAGE_LIMITS, ...limits };
  const kept = entries.filter((e) => !SALVAGE_EXCLUDE.some((x) => (x.endsWith('/') ? e.path.startsWith(x) : e.path === x)));
  if (kept.length > maxFiles) {
    return { commit: [], skipped: [{ path: `${kept.length} files`, why: `more than ${maxFiles}; probably build output, so none were committed` }] };
  }
  const commit = [], skipped = [];
  for (const e of kept) {
    if (e.bytes != null && e.bytes > maxFileBytes) skipped.push({ path: e.path, why: `over ${Math.round(maxFileBytes / 1e6)} MB` });
    else commit.push(e.path);
  }
  return { commit, skipped };
}

/** A backup branch for work that mustn't go onto the branch itself (a PR branch, or a lock). */
export function wipBranch(branch, now = new Date()) {
  const stamp = now.toISOString().slice(0, 16).replace(/[-:]/g, '').replace('T', '-');
  return `agent-wip/${branch}-${stamp}`;
}

/** One sentence for the issue or PR: what was saved, where, and what stayed behind. */
export function salvageNote({ pushedTo, commits = 0, committed = 0, skipped = [], error } = {}) {
  if (error) return `Its unpushed work couldn't be saved (${error}); it is still in the worktree.`;
  if (!pushedTo) return 'It left no unpushed commits or uncommitted files.';
  const parts = [];
  if (commits) parts.push(`${commits} unpushed commit(s)`);
  if (committed) parts.push(`${committed} uncommitted file(s), committed as work in progress`);
  let s = `Saved ${parts.join(' and ')} to the branch \`${pushedTo}\`.`;
  if (skipped.length) s += ` Not saved, still in the worktree: ${skipped.slice(0, 5).map((x) => `${x.path} (${x.why})`).join(', ')}${skipped.length > 5 ? ', …' : ''}.`;
  return s;
}

/**
 * Saves what a session left in its worktree: commits uncommitted files (salvagePlan decides
 * which) as work in progress, then pushes HEAD to `pushTo` if it has commits that `compareTo`
 * (the job's own branch on the remote; default `pushTo`) lacks.
 * `git(args, { cwd })` runs git and returns its output; `defaultBranch()` names the remote's default branch.
 * Never throws: a failure is reported in the result.
 * @returns { { pushedTo?: string, commits?: number, committed?: number, skipped?: object[], error?: string } }
 */
export function saveWork(path, { name, ended, pushTo, compareTo = pushTo, git, defaultBranch }) {
  try {
    if (!path || !existsSync(path)) return {};
    const listed = git(['ls-files', '--modified', '--deleted', '--others', '--exclude-standard', '-z'], { cwd: path })
      .split('\0').filter(Boolean);
    const entries = [...new Set(listed)].map((p) => {
      try { return { path: p, bytes: statSync(join(path, p)).size }; } catch { return { path: p, bytes: null }; }
    });
    const plan = salvagePlan(entries);
    let committed = 0;
    if (plan.commit.length) {
      git(['add', '-A', '--', ...plan.commit], { cwd: path });
      if (git(['diff', '--cached', '--name-only'], { cwd: path })) {
        git(['commit', '--quiet', '--no-verify', '-m', `wip: unfinished work from ${name}`, '-m', `Saved by scripts/agent when the session ${ended}. Not reviewed or checked.`], { cwd: path });
        committed = plan.commit.length;
      }
    }
    // Commits the remote doesn't have yet: compared with the job's branch there, or the default branch.
    const base = (() => {
      try { git(['fetch', '--quiet', 'origin', `+refs/heads/${compareTo}:refs/remotes/origin/${compareTo}`], { cwd: path }); return `origin/${compareTo}`; } catch { return `origin/${defaultBranch()}`; }
    })();
    const commits = Number(git(['rev-list', '--count', `${base}..HEAD`], { cwd: path })) || 0;
    if (!commits) return { skipped: plan.skipped };
    git(['push', '--quiet', 'origin', `HEAD:refs/heads/${pushTo}`], { cwd: path });
    return { pushedTo: pushTo, commits: commits - (committed ? 1 : 0), committed, skipped: plan.skipped };
  } catch (e) {
    return { error: String(e.message).split('\n')[0] };
  }
}
