#!/usr/bin/env bash
# Packs an app into a compressed DMG with an /Applications shortcut for drag-and-drop install.
# Usage: scripts/dmg.sh <path/to/Tab Switcher.app> <out.dmg>
# Overwrites <out.dmg> if it exists.
set -euo pipefail

if [ $# -ne 2 ] || [ ! -d "$1" ]; then
    echo "usage: $0 <path/to/App.app> <out.dmg>" >&2
    exit 2
fi
APP=$1
OUT=$2

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
ditto "$APP" "$STAGE/$(basename "$APP")"
ln -s /Applications "$STAGE/Applications"

mkdir -p "$(dirname "$OUT")"
# hdiutil sometimes fails with "Resource busy" on CI runners; a retry is the usual fix.
for attempt in 1 2 3; do
    if hdiutil create -volname "Tab Switcher" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$OUT"; then
        exit 0
    fi
    echo "hdiutil create failed (attempt $attempt), retrying" >&2
    sleep 5
done
exit 1
