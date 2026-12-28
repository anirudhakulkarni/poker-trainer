#!/bin/zsh
# Rebuild the app after changing anything: ./build.sh
set -e
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH" # rustup installs cargo here; the loop sets the same path in loop/run.sh
cargo build --release --locked # --locked: Cargo.lock is the source of truth; a dependency change must be committed on purpose
A="$HOME/Applications/Poker Trainer.app"; T=$(mktemp -d)
mkdir -p "$T/P.app/Contents/MacOS" "$T/P.app/Contents/Resources" "$T/i.iconset"
cp target/release/poker-trainer "$T/P.app/Contents/MacOS/"
swiftc -O mac/main.swift -o "$T/P.app/Contents/MacOS/PokerTrainer"
swiftc -O review/look.swift -o "$T/P.app/Contents/MacOS/look" # renders screens for the Codex check, exactly as the window shows them
swiftc mac/icon.swift -o "$T/icon" && "$T/icon" "$T/i.png"
for s in 16 32 128 256 512; do sips -z $s $s "$T/i.png" --out "$T/i.iconset/icon_${s}x${s}.png" >/dev/null; sips -z $((s*2)) $((s*2)) "$T/i.png" --out "$T/i.iconset/icon_${s}x${s}@2x.png" >/dev/null; done
iconutil -c icns "$T/i.iconset" -o "$T/P.app/Contents/Resources/AppIcon.icns"
cat > "$T/P.app/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd"><plist version="1.0"><dict>
<key>CFBundleName</key><string>Poker Trainer</string><key>CFBundleIdentifier</key><string>local.poker-trainer</string><key>CFBundleExecutable</key><string>PokerTrainer</string><key>CFBundleIconFile</key><string>AppIcon</string>
<key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>1.0</string><key>CFBundleVersion</key><string>1</string><key>LSMinimumSystemVersion</key><string>13.0</string><key>NSHighResolutionCapable</key><true/>
<key>NSAppTransportSecurity</key><dict><key>NSAllowsLocalNetworking</key><true/></dict></dict></plist>
P
codesign --force --deep -s - "$T/P.app" 2>/dev/null
mkdir -p "$HOME/Applications"; [ -d "$A" ] && mv "$A" "$T/old.app"; mv "$T/P.app" "$A" # an open copy keeps running until you quit it
echo "Built $A"
[ -f "$HOME/Library/Application Support/Poker Trainer/phone/server.pid" ] && ./phone.sh server && echo "Phone version updated too" || true
