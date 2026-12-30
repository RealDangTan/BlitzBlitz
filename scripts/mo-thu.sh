#!/usr/bin/env bash
# Cài bản vừa build như người dùng rồi mở lên với dữ liệu trống, chụp màn hình vào anh/. Chỉ dùng trên máy của GitHub.
#   bash scripts/mo-thu.sh mac <file dmg>
#   bash scripts/mo-thu.sh linux <file AppImage> <file deb>
set -euo pipefail
mkdir -p anh
data=$(mktemp -d)

# Mở app, chờ nó dựng xong màn đầu, chụp, rồi xem nó còn sống không.
try() {
  local name=$1 shot=$2
  shift 2
  BLITZ_DATA="$data/$name" "$@" > "anh/$name.txt" 2>&1 &
  local pid=$!
  sleep 25
  eval "$shot" "anh/$name.png"
  cat "anh/$name.txt"
  find "$data/$name" -maxdepth 2 | head -30
  kill -0 "$pid" || { echo "$name: app đã tự tắt"; exit 1; }
  kill "$pid"
  wait "$pid" || true
}

if [ "$1" = mac ]; then
  hdiutil attach "$2" -nobrowse -mountpoint "$data/dmg"
  cp -R "$data/dmg/BlitzBlitz.app" /Applications/
  hdiutil detach "$data/dmg"
  app=/Applications/BlitzBlitz.app
  codesign --verify --deep --strict --verbose=2 "$app"
  exe=$(find "$app/Contents/MacOS" -type f | head -1)
  lipo -archs "$exe"
  plutil -p "$app/Contents/Info.plist"
  try mac 'screencapture -x' "$exe"
else
  chmod +x "$2"
  sudo apt-get install -yq "$(realpath "$3")"
  dpkg-deb -I "$3"
  export DISPLAY=:77 APPIMAGE_EXTRACT_AND_RUN=1
  Xvfb :77 -screen 0 1440x900x24 &
  sleep 2
  eval "$(dbus-launch --sh-syntax)"
  try appimage 'import -window root' "$(realpath "$2")"
  try deb 'import -window root' "$(dpkg -L "$(dpkg-deb -f "$3" Package)" | grep '/usr/bin/' | head -1)"
fi
