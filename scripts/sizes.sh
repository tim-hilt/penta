#!/usr/bin/env bash
# Usage: scripts/sizes.sh   (normally via `make sizes`)
# Builds what ships the way the release builds do (`make ipa`, the Dockerfile's
# web build) and prints the sizes in bytes, so that every ticket reports the
# same numbers. Needs the toolchains of `make check`, `make ipa` and Bun.
set -euo pipefail
cd "$(dirname "$0")/.."

size() { stat -f %z "$1"; }
gz() { gzip -9 -c "$1" | wc -c | tr -d ' '; }
row() { printf '%-28s %12s\n' "$1" "$2"; }

make --no-print-directory apple-project >&2
build=apple/build
xcb=(xcodebuild -quiet -allowProvisioningUpdates -project apple/penta.xcodeproj -scheme penta -configuration Release CODE_SIGNING_ALLOWED=NO)

"${xcb[@]}" -destination 'platform=macOS' -derivedDataPath "$build" build >&2
mac="$build/Build/Products/Release/Penta.app/Contents"
make --no-print-directory ipa >&2
ios="$build/Payload/Penta.app"

make --no-print-directory web-wasm >&2
(cd web && bun install --frozen-lockfile >&2 && bun run build >&2)
wasm=$(ls web/dist/*.wasm)
js=$(ls web/dist/*.js)

printf '%-28s %12s %12s\n' '' raw gzipped
row 'Mac executable' "$(size "$mac/MacOS/Penta")"
row 'Mac Share extension' "$(size "$mac/PlugIns/pentaShare.appex/Contents/MacOS/pentaShare")"
row 'iOS executable' "$(size "$ios/Penta")"
row 'iOS Share extension' "$(size "$ios/PlugIns/pentaShare.appex/pentaShare")"
row 'iOS .ipa' "$(size "$build/penta.ipa")"
for f in $wasm $js; do
  printf '%-28s %12s %12s\n' "web $(basename "$f")" "$(size "$f")" "$(gz "$f")"
done
