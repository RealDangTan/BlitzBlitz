#!/usr/bin/env bash
# bash mac-linux.sh mac <dmg> | linux <AppImage>: gài sẵn người dùng và một việc sắp tới giờ, mở app, chụp từng bước vào anh/.
# Chỉ chạy trên máy của GitHub (thu-app.yml, bai=mac-linux). Người xem ảnh; máy chỉ báo hỏng khi app tự tắt.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p anh
data=$(mktemp -d)/du-lieu
export BLITZ_DATA=$data
if [ "$1" = mac ]; then
  hdiutil attach "$2" -nobrowse -mountpoint /tmp/dmg > /dev/null
  cp -R /tmp/dmg/BlitzBlitz.app /Applications/
  exe=$(find /Applications/BlitzBlitz.app/Contents/MacOS -type f | head -1)
  shot() { screencapture -x "anh/$1.png"; echo "chụp $1 lúc $(date +%T)"; }
  py=python3
else
  chmod +x "$2"
  exe=$(realpath "$2")
  export DISPLAY=:77 APPIMAGE_EXTRACT_AND_RUN=1
  Xvfb :77 -screen 0 1440x900x24 &
  sleep 2
  openbox &
  eval "$(dbus-launch --sh-syntax)"
  shot() { import -window root "anh/$1.png"; echo "chụp $1 lúc $(date +%T)"; }
  py=python3
fi
alive() { kill -0 "$pid" 2>/dev/null || { echo "HỎNG | app tự tắt ở bước $1"; tail -40 anh/app.txt; exit 1; }; }

"$exe" > anh/lan-dau.txt 2>&1 &
pid=$!
sleep 12
kill "$pid"; wait "$pid" 2>/dev/null
due=$($py "$here/mac-linux.py" "$data/blitz.db") || exit 1
echo "hẹn lúc $(date -r "$due" +%T 2>/dev/null || date -d "@$due" +%T)"

"$exe" > anh/app.txt 2>&1 &
pid=$!
sleep 15
shot 1-vao-app; alive mo
if [ "$1" = mac ]; then
  cliclick m:3,34; sleep 1; cliclick m:4,36; sleep 3
  shot 2-goc-man-hinh
  cliclick m:700,500; sleep 2
  osascript -e 'tell application "System Events" to keystroke "w" using {command down, option down}' || true
  sleep 3; shot 3-phim-thanh
  osascript -e 'tell application "Finder" to activate' || true
else
  wmctrl -l
  wmctrl -c BlitzBlitz; sleep 3
  shot 2-da-dong-cua-so
fi
left=$((due - $(date +%s) + 6)); [ "$left" -gt 0 ] && sleep "$left"
shot 4-the-nhac; alive nhac
sleep 4; shot 5-the-nhac; alive nhac
cat anh/app.txt
kill "$pid"
echo "app sống tới cuối"
