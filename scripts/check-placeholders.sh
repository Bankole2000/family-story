#!/usr/bin/env bash
# Lists unfilled template placeholders (text wrapped in double curly braces).
# GitHub Actions expressions (dollar sign followed by braces) are ignored, and so is
# docs/reviews/ (review files quote placeholders on purpose) and templates/ (starting
# files that keep their placeholders until copied into apps/).
#
# Other tools use double braces too, so these are skipped as well:
# - binary files (-I), and build and dependency folders of common stacks;
# - component templates that interpolate with double braces (*.vue, *.svelte, *.hbs,
#   *.handlebars, *.mustache, *.njk, *.liquid, *.jinja, *.j2);
# - justfiles, where double braces interpolate recipe parameters and variables;
# - api client collections (bruno/ folders), and Bruno variable references written as
#   {{process.env.NAME}} or {{baseUrl}} anywhere.
# Add a project's own exclusions below rather than renaming its files.
#
# Usage: bash scripts/check-placeholders.sh [--warn-dir <dir>]...
#   --warn-dir docs  lists placeholders under docs/ as warnings without failing, for
#                    documents that are filled in milestone by milestone (CI uses this).
# Exits 1 if any placeholders remain outside the --warn-dir folders, so it can run in CI.
set -euo pipefail
cd "$(dirname "$0")/.."

warn_dirs=()
while [ $# -gt 0 ]; do
  case "$1" in
    --warn-dir) warn_dirs+=("${2%/}"); shift 2 ;;
    *) echo "Unknown argument: $1" >&2; exit 2 ;;
  esac
done

matches=$(grep -rnIE '(^|[^$])\{\{' . \
  --exclude-dir=.git --exclude-dir=node_modules --exclude-dir=.venv --exclude-dir=venv \
  --exclude-dir=dist --exclude-dir=build --exclude-dir=coverage --exclude-dir=target \
  --exclude-dir=.next --exclude-dir=.nuxt --exclude-dir=.output --exclude-dir=.svelte-kit \
  --exclude-dir=.dart_tool --exclude-dir=.gradle --exclude-dir=Pods --exclude-dir=gen \
  --exclude-dir=reviews --exclude-dir=templates --exclude-dir=.worktrees --exclude-dir=bruno \
  --exclude='*.vue' --exclude='*.svelte' --exclude='*.hbs' --exclude='*.handlebars' \
  --exclude='*.mustache' --exclude='*.njk' --exclude='*.liquid' --exclude='*.jinja' --exclude='*.j2' \
  --exclude=justfile --exclude=check-placeholders.sh --exclude=docs-bundle.js \
  | grep -vF -e '{{process.env.' -e '{{baseUrl}}' || true)

errors=""
warnings=""
while IFS= read -r line; do
  [ -z "$line" ] && continue
  warned=0
  for d in "${warn_dirs[@]+"${warn_dirs[@]}"}"; do
    case "$line" in "./$d/"*) warned=1 ;; esac
  done
  if [ $warned = 1 ]; then warnings+="$line"$'\n'; else errors+="$line"$'\n'; fi
done <<< "$matches"

count() { printf '%s' "$1" | grep -c . || true; }

if [ -n "$warnings" ]; then
  echo "Placeholders still to fill (warnings only: ${warn_dirs[*]}):"
  printf '%s' "$warnings"
  if [ -n "${GITHUB_ACTIONS:-}" ]; then
    # One annotation per file, so the PR's checks page lists what remains.
    printf '%s' "$warnings" | cut -d: -f1 | sort | uniq -c | while read -r n file; do
      echo "::warning file=${file#./}::$n unfilled placeholder line(s)"
    done
  fi
  echo
  echo "$(count "$warnings") placeholder line(s) remain in ${warn_dirs[*]}."
  echo
fi

if [ -n "$errors" ]; then
  echo "Unfilled placeholders:"
  printf '%s' "$errors"
  echo
  echo "$(count "$errors") placeholder line(s) remain."
  exit 1
fi

echo "No placeholders remain${warn_dirs[*]:+ outside ${warn_dirs[*]}}."
