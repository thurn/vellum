#!/bin/zsh
# Build separate apps so earlier studies can still be compared with the current one.
set -euo pipefail
cd "${0:A:h}"
output="$PWD/../../out/nebula"
study=${1:-menus}
case "$study" in
  all) studies=(buttons multiplayer pairings duets menus) ;;
  buttons|multiplayer|pairings|duets|menus) studies=("$study") ;;
  *) print -u2 "Unknown Nebula study: $study"; exit 2 ;;
esac
if (( $# > 2 )) || [[ -n ${2:-} && $2 != --check ]]; then
  print -u2 "Usage: build.command [menus|duets|pairings|multiplayer|buttons|all] [--check]"
  exit 2
fi
mkdir -p "$output"

# The first study draws the shared icon in Swift. Keep the generated art with the apps.
function make_nebula_icon() {
  local binary=$1 icons="$output/Nebula.iconset" size scale suffix
  mkdir -p "$icons"
  "$binary" --icon "$output/Icon.png"
  for size in 16 32 128 256 512; do
    for scale in 1 2; do
      suffix=""
      if (( scale == 2 )); then suffix="@2x"; fi
      sips -Z $((size * scale)) "$output/Icon.png" \
        --out "$icons/icon_${size}x${size}${suffix}.png" >/dev/null
    done
  done
  iconutil -c icns "$icons" -o "$output/Nebula.icns"
}

function build_nebula_study() {
  local folder=$1 name app binary
  name=$(plutil -extract CFBundleName raw -o - "$folder/Info.plist")
  app="$output/$name.app"
  binary="$app/Contents/MacOS/Nebula"
  mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
  swiftc -O -whole-module-optimization -swift-version 5 -target arm64-apple-macosx14.0 \
    -framework AppKit -framework MetalKit -framework CoreGraphics \
    "$folder"/*.swift -o "$binary"
  cp "$folder/Info.plist" "$app/Contents/"
  cp "$folder/Nebula.metal" "$app/Contents/Resources/"
  if [[ $folder == buttons ]]; then make_nebula_icon "$binary"; fi
  cp "$output/Nebula.icns" "$app/Contents/Resources/"
  codesign --force --sign - "$app"
  codesign --verify --strict "$app"
  print "Built out/nebula/$name.app"
  if [[ ${2:-} == --check ]]; then "$binary" --check; fi
}

if [[ ! -f "$output/Nebula.icns" && $studies[1] != buttons ]]; then
  build_nebula_study buttons
fi
for folder in "${studies[@]}"; do
  build_nebula_study "$folder" "${2:-}"
done
