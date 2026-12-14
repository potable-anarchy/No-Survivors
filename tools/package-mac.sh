#!/bin/sh
# Package the existing local build. Run cargo build --release --locked first.
set -eu
cd "$(dirname "$0")/.."

binary=target/release/no-survivors
app="target/No Survivors.app"
contents="$app/Contents"
if [ ! -x "$binary" ]; then
    echo "Build the game first with cargo build --release --locked" >&2
    exit 1
fi

mkdir -p "$contents/MacOS" "$contents/Resources"
install -m 755 "$binary" "$contents/MacOS/no-survivors"

# ICNS stores each PNG in a chunk with an 8-byte tag and length header.
sips -s format png -Z 1024 assets/protagonist.gif --out target/Protagonist.png >/dev/null
python3 - "$contents/Resources/Protagonist.icns" <<'PY'
import struct, sys
from pathlib import Path
png = Path("target/Protagonist.png").read_bytes()
header = struct.pack(">4sI4sI", b"icns", len(png) + 16, b"ic10", len(png) + 8)
Path(sys.argv[1]).write_bytes(header + png)
PY

version=$(awk -F'"' '/^version = / {print $2; exit}' Cargo.toml)
cat > "$contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key><string>io.github.potable-anarchy.no-survivors</string>
    <key>CFBundleName</key><string>No Survivors</string>
    <key>CFBundleExecutable</key><string>no-survivors</string>
    <key>CFBundleIconFile</key><string>Protagonist.icns</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF
plutil -lint "$contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict --verbose "$app"
printf 'Packaged %s/%s\n' "$PWD" "$app"
