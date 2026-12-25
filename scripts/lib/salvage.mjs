// Saving an agent session's work when it ends unfinished (docs/GITHUB.md, Running agents).
// A session stopped at agents.sessionTimeoutMinutes can leave commits that were never pushed
// and files that were never committed; both live only in its worktree until something saves them.

/** Paths never committed from a leftover worktree: local tool folders and settings. */
export const SALVAGE_EXCLUDE = ['.codex/', '.claude/settings.local.json'];

export const SALVAGE_LIMITS = { maxFiles: 300, maxFileBytes: 5_000_000 };

/**
 * Which leftover files to commit. entries: [{ path, bytes }] (bytes null for a deleted file).
 * Ignored files never reach here (git's --exclude-standard). Too many files, or a file over the
 * size limit, usually means build output or downloads rather than work, so those stay behind.
 * @returns {{ commit: string[], skipped: {path: string, why: string}[] }}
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
