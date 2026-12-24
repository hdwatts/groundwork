#!/bin/sh
# Runs the real window on a throwaway repo with the stand-in for Claude Code, driven by a script.
# usage: tools/try.sh <script file> [seconds]     Screenshots go where the script says.
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
home=$(mktemp -d /tmp/gwtry.XXXXXX)
repo=$home/billing
mkdir -p "$repo/.groundwork"
printf 'first\n' > "$repo/notes.txt"
printf '{ "checks": ["test $(wc -l < notes.txt) -gt 1"] }\n' > "$repo/.groundwork/setup.json"
cd "$repo"
git init -q -b main
git config user.name Test && git config user.email test@example.com && git config commit.gpgsign false
git add -A && git commit -qm start
echo "home $home"
# `wait` lines are real pauses, so agents have time to work.
{ sleep 2; while IFS= read -r line; do
    case $line in "pause "*) sleep "${line#pause }" ;; *) printf '%s\n' "$line" ;; esac
  done < "$1"; sleep 1; } |
  HOME=$home GROUNDWORK_CLAUDE=$root/target/debug/fake-claude GPUI_KIT_DRIVER=stdin GPUI_KIT_DRIVER_SIZE=1360x860 \
  perl -e 'alarm shift; exec @ARGV' "${2:-45}" "$root/target/debug/groundwork" --repo "$repo" --profile try || true
echo "--- log"; git log --format=%B -3
echo "--- status"; git status --short; git worktree list; cat notes.txt
