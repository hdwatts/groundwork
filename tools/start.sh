#!/bin/sh
# Starts the installed Groundwork on this repo. Tickets never touch the installed copy.
# usage: tools/start.sh            start it, building it the first time
#        tools/start.sh --update   build it again from the current checkout first
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
app=$root/target-app/groundwork
if [ "$1" = --update ] || [ ! -x "$app" ]; then
  [ "$1" = --update ] && shift
  CARGO_HOME=$root/.cargo-home CARGO_TARGET_DIR=$root/target-app/build cargo build --release -p groundwork --manifest-path "$root/Cargo.toml"
  # The last good one stays until the new one is complete.
  [ -x "$app" ] && cp "$app" "$app.previous"
  cp "$root/target-app/build/release/groundwork" "$app.new" && mv "$app.new" "$app"
fi
exec "$app" --repo "$root" "$@"
