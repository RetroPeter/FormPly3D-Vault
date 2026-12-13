#!/usr/bin/env bash
# Builds FormPly3D-Vault.exe and the installer FormPly3D-Vault-Setup-<Version>.exe.
# Under Linux (cross-compiling with MinGW):
#   rustup target add x86_64-pc-windows-gnu
#   sudo apt install mingw-w64 nsis
# Under Windows (Git Bash): TARGET=x86_64-pc-windows-msvc ./scripts/build-windows.sh
set -euo pipefail
cd "$(dirname "$0")/.."
TARGET="${TARGET:-x86_64-pc-windows-gnu}"
PROFILE="${PROFILE:-release}"
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
cargo build --profile "$PROFILE" --target "$TARGET" -p formply3d-vault
DIST=dist/windows
mkdir -p "$DIST"
cp "target/$TARGET/$PROFILE/formply3d-vault.exe" "$DIST/FormPly3D-Vault.exe"
cp LICENSE "$DIST/LICENSE.txt"
# the full licence list must be current: it lists what is linked into this very exe
python3 scripts/third-party-licenses.py
cp THIRD_PARTY_LICENSES.md "$DIST/THIRD_PARTY_LICENSES.txt"
cp NOTICE.md "$DIST/NOTICE.txt"
(cd packaging/windows && makensis -V2 -DVERSION="$VERSION" -DDIST="../../$DIST" installer.nsi)
echo "Fertig: $DIST/FormPly3D-Vault.exe und $DIST/FormPly3D-Vault-Setup-$VERSION.exe"
