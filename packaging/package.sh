#!/bin/sh
# Builds the release assets from ./bloodtype.
# Usage: sh packaging/package.sh OUTPUT_DIR   (run from the project directory)
set -eu
VERSION=0.4.0
OUT=$1
mkdir -p "$OUT"
STAGE=$(mktemp -d "$OUT/stage.XXXXXX")
APP="$STAGE/app/Bloodtype.app"
ZIP="Bloodtype-$VERSION-macOS.zip"
TAR="bloodtype-v$VERSION-macos-arm64.tar.gz"

test "$(./bloodtype --version)" = "bloodtype $VERSION"

mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$STAGE/cli"
cp packaging/Info.plist "$APP/Contents/Info.plist"
cp bloodtype "$APP/Contents/MacOS/bloodtype"
cp THIRD-PARTY-NOTICES.md "$APP/Contents/Resources/"
codesign --force --sign - "$APP"
codesign --verify --deep --strict "$APP"
plutil -lint "$APP/Contents/Info.plist"
ditto -c -k --norsrc --noextattr --keepParent "$APP" "$OUT/$ZIP"

cp bloodtype docs/command-line.md THIRD-PARTY-NOTICES.md "$STAGE/cli/"
ln -s bloodtype "$STAGE/cli/file-convert"
COPYFILE_DISABLE=1 tar --uid 0 --gid 0 --uname root --gname wheel --no-xattrs \
    -czf "$OUT/$TAR" -C "$STAGE/cli" bloodtype file-convert command-line.md THIRD-PARTY-NOTICES.md

(cd "$OUT" && shasum -a 256 "$ZIP" "$TAR" > SHA256SUMS.txt)
cat "$OUT/SHA256SUMS.txt"
