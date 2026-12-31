#!/bin/sh
# Fetches the Windows and Linux programs that GitHub built from this very commit into target/desktop and signs them.
# Run build.sh first: it empties that folder and adds the one for this computer.
set -e
cd "$(dirname "$0")/../../.."
KEY="${MEB_UPDATE_KEY:-$HOME/.config/middle-earth-battle/update.key}"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
RUN=$(gh run list --workflow desktop.yml --commit "$(git rev-parse HEAD)" --status success --limit 1 --json databaseId -q '.[0].databaseId')
[ -n "$RUN" ] || { echo "GitHub has no finished build of this commit" >&2; exit 1; }
NEW=$(mktemp -d)
gh run download "$RUN" -n desktop-windows -n desktop-linux -D "$NEW"
mkdir -p target/desktop
for f in "middle-earth-battle-$V-windows-x64.exe" "middle-earth-battle-$V-linux-x64"; do
  mv "$(find "$NEW" -type f -name "$f")" "target/desktop/$f"
  cargo run -q --profile fast -p meb-shell --example sign -- "$KEY" "$V" "target/desktop/$f"
done
rm -r "$NEW"
ls -l target/desktop
