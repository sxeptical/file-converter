#!/bin/sh
# Builds the release assets from ./file-convert.
# Usage: sh packaging/package.sh OUTPUT_DIR   (run from the project directory)
set -eu
VERSION=0.3.0
OUT=$1
mkdir -p "$OUT"
STAGE=$(mktemp -d "$OUT/stage.XXXXXX")
APP="$STAGE/app/File Converter.app"
ZIP="File-Converter-$VERSION-macOS.zip"
TAR="file-convert-v$VERSION-macos-arm64.tar.gz"

test "$(./file-convert --version)" = "file-convert $VERSION"

mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$STAGE/cli"
cp packaging/Info.plist "$APP/Contents/Info.plist"
cp file-convert "$APP/Contents/MacOS/file-converter"
cp THIRD-PARTY-NOTICES.md "$APP/Contents/Resources/"
codesign --force --sign - "$APP"
codesign --verify --deep --strict "$APP"
plutil -lint "$APP/Contents/Info.plist"
ditto -c -k --norsrc --noextattr --keepParent "$APP" "$OUT/$ZIP"

cp file-convert README.md THIRD-PARTY-NOTICES.md "$STAGE/cli/"
COPYFILE_DISABLE=1 tar --uid 0 --gid 0 --uname root --gname wheel --no-xattrs \
    -czf "$OUT/$TAR" -C "$STAGE/cli" file-convert README.md THIRD-PARTY-NOTICES.md

(cd "$OUT" && shasum -a 256 "$ZIP" "$TAR" > SHA256SUMS.txt)
cat "$OUT/SHA256SUMS.txt"
