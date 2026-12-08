#!/usr/bin/env bash
# Builds the Rust library for Apple Silicon and generates the Swift bindings.
#
# Output in app/Generated/ (a file is rewritten only when its content changed, so
# incremental Xcode builds do not recompile the bindings):
#   tabswitcher.swift      Swift bindings (add to the app target)
#   tabswitcherFFI.h       C header for the FFI
#   module.modulemap       Clang module `tabswitcherFFI`; UniFFI names it tabswitcherFFI.modulemap,
#                          renamed so Xcode finds it via SWIFT_INCLUDE_PATHS = app/Generated
#   libtabswitcher.a       static library to link (LIBRARY_SEARCH_PATHS = app/Generated)
set -euo pipefail

cd "$(dirname "$0")/.."
TARGET=aarch64-apple-darwin
# The app supports macOS 14; without this rustc targets the build machine's macOS.
export MACOSX_DEPLOYMENT_TARGET=14.0
REL=target/$TARGET/release
OUT=app/Generated
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

cargo build --release -p tabswitcher-mac --target "$TARGET"

cargo run -q -p tabswitcher-mac --features cli --bin uniffi-bindgen -- \
    generate --library "$REL/libtabswitcher.dylib" --language swift --out-dir "$TMP"
mv "$TMP/tabswitcherFFI.modulemap" "$TMP/module.modulemap"
cp "$REL/libtabswitcher.a" "$TMP/"

mkdir -p "$OUT"
for f in tabswitcher.swift tabswitcherFFI.h module.modulemap libtabswitcher.a; do
    test -s "$TMP/$f" || { echo "missing $f" >&2; exit 1; }
    cmp -s "$TMP/$f" "$OUT/$f" || cp "$TMP/$f" "$OUT/$f"
    echo "$PWD/$OUT/$f"
done

swiftc -typecheck -I "$OUT" "$OUT/tabswitcher.swift"
echo "swiftc -typecheck: OK"
