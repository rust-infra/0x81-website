#!/usr/bin/env bash
# 模拟器自动录屏脚本（竖版演示视频素材采集）
#
# 做了什么：
#   1. 启动并配置一台 iPhone 模拟器（浅色外观、固定状态栏 9:41/满电、语言地区）
#   2. xcrun simctl io recordVideo 录屏
#   3. 启动被测 App（通过 -promo <scene> 等启动参数自动运行演示流程）
#   4. 录完整段后停止，并从录屏里找出「洋红同步帧」的时间（App 在开始演示前闪一帧纯洋红）
#   5. 产出 <scene>.mp4 + <scene>.timeline.json，可直接被 Remotion 模板消费
#
# 用法：
#   scripts/record-simulator.sh -b com.example.app -s my-scene -d 12
#   scripts/record-simulator.sh -b com.example.app -s my-scene -d 12 -l zh-Hans
#
# 参数：
#   -b <bundle id>   必填
#   -s <scene>       必填（App 侧的 -promo 参数值）
#   -d <seconds>     必填，录屏要覆盖的秒数（含启动等待）
#   -l <lang>        可选，默认 en；值会同时写进 -AppleLanguages 与 -AppleLocale
#   -n <device name> 可选，默认 "Promo iPhone"（不存在则创建 iPhone 16 Pro / iOS 18）
#   -a <app path>    可选，.app 路径；缺省时用 -b 从模拟器已安装 App 直接启动
#   -o <out dir>     可选，默认 public/recordings
#   --no-launch      只录屏不长启动 App（由调用方自己 xcrun simctl launch）
#   --help
#
# 说明：本脚本的「同步闪光」约定 —— App 在真正开始演示前闪一帧洋红（#FF00FF），
# 脚本用 ffmpeg 逐帧扫描找出它，写入 timeline.syncVideoTime（秒）。
# 若被测 App 没有同步闪光，syncVideoTime 留空 = 0，录屏从第 0 秒开始使用。

set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)

BUNDLE=""
SCENE=""
DURATION=""
LANGUAGE="en"
DEVICE_NAME="Promo iPhone"
APP_PATH=""
OUT_DIR="$ROOT/public/recordings"
NO_LAUNCH=0
BUNDLE_ID="com.apple.CoreSimulator.SimDeviceType.iPhone-16-Pro"
RUNTIME_ID="com.apple.CoreSimulator.SimRuntime.iOS-18-0"

usage() {
  sed -n '2,30p' "$0" | sed 's/^# \{0,1\}//'
  exit "${1:-0}"
}

while [ $# -gt 0 ]; do
  case "$1" in
    -b) BUNDLE=$2; shift 2 ;;
    -s) SCENE=$2; shift 2 ;;
    -d) DURATION=$2; shift 2 ;;
    -l) LANGUAGE=$2; shift 2 ;;
    -n) DEVICE_NAME=$2; shift 2 ;;
    -a) APP_PATH=$2; shift 2 ;;
    -o) OUT_DIR=$2; shift 2 ;;
    --no-launch) NO_LAUNCH=1; shift ;;
    --help|-h) usage 0 ;;
    *) echo "unknown argument: $1" >&2; usage 1 ;;
  esac
done

[ -n "$BUNDLE" ] && [ -n "$SCENE" ] && [ -n "$DURATION" ] || { echo "缺少必填参数 -b/-s/-d" >&2; usage 1; }

case "$LANGUAGE" in
  en) LOCALE=en_US ;;
  zh-Hans|zh) LOCALE=zh_CN ;;
  ja) LOCALE=ja_JP ;;
  *) LOCALE=en_US ;;
esac

command -v xcrun >/dev/null || { echo "找不到 xcrun（需要 macOS + Xcode）" >&2; exit 1; }
command -v ffprobe >/dev/null && command -v ffmpeg >/dev/null || { echo "找不到 ffmpeg/ffprobe（brew install ffmpeg）" >&2; exit 1; }

mkdir -p "$OUT_DIR"

UDID=$(xcrun simctl list devices | grep -F "    $DEVICE_NAME (" | head -1 | sed -E 's/.*\(([0-9A-F-]{36})\).*/\1/')
if [ -z "$UDID" ]; then
  UDID=$(xcrun simctl create "$DEVICE_NAME" "$BUNDLE_ID" "$RUNTIME_ID")
  echo "created simulator $DEVICE_NAME $UDID"
fi
echo "simulator $DEVICE_NAME $UDID"

xcrun simctl bootstatus "$UDID" -b > /dev/null
xcrun simctl ui "$UDID" appearance light
xcrun simctl spawn "$UDID" defaults write -g AppleLanguages -array "$LANGUAGE"
xcrun simctl spawn "$UDID" defaults write -g AppleLocale -string "$LOCALE"
xcrun simctl spawn "$UDID" defaults write com.apple.keyboard.preferences DidShowContinuousPathIntroduction -bool true

# 固定状态栏：9:41 / Wi-Fi / 满电，避免穿帮
xcrun simctl status_bar "$UDID" override \
  --time 9:41 --dataNetwork wifi --wifiBars 3 --cellularBars 4 \
  --batteryState discharging --batteryLevel 100 > /dev/null

if [ -n "$APP_PATH" ]; then
  [ -d "$APP_PATH" ] || { echo "找不到 .app: $APP_PATH" >&2; exit 1; }
  xcrun simctl install "$UDID" "$APP_PATH"
fi
xcrun simctl privacy "$UDID" grant location-always "$BUNDLE" 2>/dev/null || true
xcrun simctl privacy "$UDID" grant photos "$BUNDLE" 2>/dev/null || true

started=$(python3 -I -c 'import time; print(f"{time.time():.3f}")')
video=$OUT_DIR/$SCENE.mp4
log=$(mktemp -t promo-record)
rm -f "$video" "${video%.mp4}.timeline.json"

xcrun simctl io "$UDID" recordVideo --codec h264 --force "$video" > "$log" 2>&1 &
recorder=$!

# 等录制真正开始
waited=0
until grep -q "Recording started" "$log"; do
  sleep 0.1
  waited=$((waited + 1))
  if [ $waited -ge 100 ]; then
    echo "recordVideo 没有启动: $(cat "$log")" >&2
    kill "$recorder" 2>/dev/null || true
    rm -f "$log"
    exit 1
  fi
done
started=$(python3 -I -c 'import time; print(f"{time.time():.3f}")')

if [ "$NO_LAUNCH" -eq 0 ]; then
  xcrun simctl launch "$UDID" "$BUNDLE" \
    -promo "$SCENE" \
    -AppleLanguages "($LANGUAGE)" -AppleLocale "$LOCALE" \
    -developer.sandbox YES -developer.enabled '<false/>' > /dev/null
fi

sleep "$DURATION"

kill -INT "$recorder" 2>&1 || true
wait "$recorder" || true
rm -f "$log"
xcrun simctl terminate "$UDID" "$BUNDLE" 2>/dev/null || true

[ -s "$video" ] || { echo "没有录到视频: $video" >&2; exit 1; }

# 找录屏里的洋红同步帧（上半屏裁切后平均色 R>180,G<90,B>180）
sync_time=$(python3 -I - "$video" <<'PY'
import subprocess, sys
video = sys.argv[1]
times = subprocess.run(
    ["ffprobe", "-v", "error", "-select_streams", "v:0",
     "-show_entries", "frame=pts_time", "-of", "csv=p=0", video],
    capture_output=True, text=True, check=True).stdout.split()
pixels = subprocess.run(
    ["ffmpeg", "-v", "error", "-i", video, "-fps_mode", "passthrough",
     "-vf", "crop=iw/2:ih/2,scale=1:1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
    capture_output=True, check=True).stdout
for i in range(min(len(times), len(pixels) // 3)):
    r, g, b = pixels[i * 3:i * 3 + 3]
    if r > 180 and g < 90 and b > 180:
        print(times[i].strip(","))
        break
PY
)
length=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$video")

# 写时间线：本脚本不知道 App 内部事件，只记录已知的同步点。
# App 侧若自己写了带 tap/type 事件的 promo-timeline.json，把 events 拷进这里即可。
python3 -I - "$OUT_DIR/$SCENE.timeline.json" "$SCENE" "$started" "$length" "$sync_time" <<'PY'
import json, sys
target, scene, started, length, sync = sys.argv[1:6]
length = float(length or 0)
sync = float(sync) if sync else None
timeline = {
    "scene": scene,
    "recordStartedAt": float(started),
    "duration": round(length, 3),
    "events": [],
}
if sync is not None:
    timeline["syncVideoTime"] = round(sync, 3)
    # 同步点之后的录屏才是有效演示
    timeline["duration"] = round(length - sync, 3)
with open(target, "w") as f:
    json.dump(timeline, f, indent=2, sort_keys=True)
print(f"{scene}: ok → {target} (sync={sync})")
PY

echo "done: $video"
echo "next: 把 mp4 和时间线放到 public/recordings/，在 src/Root.tsx 里填 recording/timeline 后 npm run studio"
