#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Baut FormPly3D Vault.app und FormPly3D-Vault-<Version>-macOS.dmg auf einem Mac.
# Voraussetzungen: Xcode oder die Command Line Tools (xcode-select --install) und Rust (rustup).
# Die App läuft auf Apple-Chips und Intel-Macs (Universal), ab macOS 11.
# Optionen:
#   ARCH=arm64   nur für Apple-Chips bauen (schneller)
#   SIGN="Developer ID Application: …"   mit eigenem Zertifikat signieren (sonst ad hoc)
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
DIST="dist/macos"
APP="$DIST/FormPly3D Vault.app"
ARCH="${ARCH:-universal}"
export MACOSX_DEPLOYMENT_TARGET=11.0

case "$ARCH" in
  universal) TARGETS=(aarch64-apple-darwin x86_64-apple-darwin) ;;
  arm64) TARGETS=(aarch64-apple-darwin) ;;
  x86_64) TARGETS=(x86_64-apple-darwin) ;;
  *) echo "ARCH muss universal, arm64 oder x86_64 sein" >&2; exit 1 ;;
esac

BINS=()
for t in "${TARGETS[@]}"; do
  rustup target add "$t" >/dev/null
  echo "▸ Baue für $t …"
  cargo build --release --target "$t" -p formply3d-vault
  BINS+=("target/$t/release/formply3d-vault")
done

echo "▸ Packe FormPly3D Vault.app …"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create "${BINS[@]}" -output "$APP/Contents/MacOS/FormPly3D Vault"
strip -x "$APP/Contents/MacOS/FormPly3D Vault" 2>/dev/null || true

# das Programmsymbol aus den fertigen Größen des Logos
ICONSET="$(mktemp -d)/FormPly3D Vault.iconset"
mkdir -p "$ICONSET"
# das Logo mit dem Rand, den Mac-Symbole haben
SRC="packaging/macos/formply3d-vault-icon-1024.png"
for s in 16 32 128 256 512; do
  sips -z $s $s "$SRC" --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  sips -z $((s * 2)) $((s * 2)) "$SRC" --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/FormPly3D Vault.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>FormPly3D Vault</string>
  <key>CFBundleDisplayName</key><string>FormPly3D Vault</string>
  <key>CFBundleIdentifier</key><string>de.peterklecks.formply3d-vault</string>
  <key>CFBundleExecutable</key><string>FormPly3D Vault</string>
  <key>CFBundleIconFile</key><string>FormPly3D Vault</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
  <key>NSHumanReadableCopyright</key><string>© 2026 Peter Schäfer (Peter Klecks), AGPL-3.0-or-later</string>
</dict>
</plist>
PLIST
cp LICENSE NOTICE.md THIRD_PARTY_LICENSES.md "$APP/Contents/Resources/"

echo "▸ Signiere …"
if [ -n "${SIGN:-}" ]; then
  codesign --force --deep --options runtime --timestamp --sign "$SIGN" "$APP"
else
  # ad hoc: läuft auf diesem Mac; auf anderen fragt macOS beim ersten Öffnen nach
  codesign --force --deep --sign - "$APP"
fi

echo "▸ Erzeuge die DMG …"
DMG="$DIST/FormPly3D-Vault-$VERSION-macOS.dmg"
STAGE="$(mktemp -d)"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Programme"
rm -f "$DMG"
hdiutil create -volname "FormPly3D Vault $VERSION" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
rm -rf "$STAGE"

echo
echo "Fertig:"
echo "  $APP"
echo "  $DMG"
echo "Zum Ausprobieren: open \"$APP\""
