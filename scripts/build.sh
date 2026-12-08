#!/usr/bin/env bash
# Builds the Rust library for Apple Silicon and generates the Swift bindings.
#
# Output in app/Generated/ (recreated on every run):
#   tabswitcher.swift      Swift bindings (add to the app target)
#   tabswitcherFFI.h       C header for the FFI
#   module.modulemap       Clang module `tabswitcherFFI`; UniFFI names it tabswitcherFFI.modulemap,
#                          renamed so Xcode finds it via SWIFT_INCLUDE_PATHS = app/Generated
#   libtabswitcher.a       static library to link (LIBRARY_SEARCH_PATHS = app/Generated)
set -euo pipefail

cd "$(dirname "$0")/.."
TARGET=aarch64-apple-darwin
REL=target/$TARGET/release
OUT=app/Generated

cargo build --release -p tabswitcher-mac --target "$TARGET"

rm -rf "$OUT"
mkdir -p "$OUT"
cargo run -q -p tabswitcher-mac --features cli --bin uniffi-bindgen -- \
    generate --library "$REL/libtabswitcher.dylib" --language swift --out-dir "$OUT"
mv "$OUT/tabswitcherFFI.modulemap" "$OUT/module.modulemap"
cp "$REL/libtabswitcher.a" "$OUT/"

for f in tabswitcher.swift tabswitcherFFI.h module.modulemap libtabswitcher.a; do
    test -s "$OUT/$f" || { echo "missing $OUT/$f" >&2; exit 1; }
    echo "$PWD/$OUT/$f"
done

swiftc -typecheck -I "$OUT" "$OUT/tabswitcher.swift"
echo "swiftc -typecheck: OK"
