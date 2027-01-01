#!/usr/bin/env bash
# InkSpeak 演示录屏脚本（-promo 驱动 + 模拟器录制，竖版 promo-video 模板的素材来源）
#
# 作用：
#   1. 构建 Debug 版 iOS 模拟器 Runner（或用已有 build 产物）
#   2. 启动/准备模拟器：iOS 27 运行时、iPhone 18 Pro、浅色、9:41 满电状态栏
#   3. xcrun simctl io recordVideo 录屏
#   4. xcrun simctl launch uk.x81.inkspeak -promo <scene>
#      App 侧的 lib/core/promo.dart 会：
#        - 写演示种子（登录态 + 主题 + 语言 + Edge 英文语音）→ 直接进入首页
#        - 用 PromoApi 返回本地种子数据（数据不依赖后端，但语音合成走 dev 后端）
#        - 闪一帧纯洋红作为同步帧
#        - 按场景脚本注入触摸事件
#        - 把事件时间线写到 App Documents/promo-timeline.json
#   5. 录完从录屏里扫洋红帧得到 syncVideoTime，
#      从 App 容器拷出 promo-timeline.json 合并，输出 <scene>.mp4 + <scene>.timeline.json
#
# 语音：演示种子固定 Edge TTS（英文 en-US-AriaNeural，dev 环境），
# 由本地 dev 后端 http://localhost:4323/api/coach/tts 合成；录 study 等有朗读的
# 场景前需先启动 dev 后端并启用 TTS，否则会静默回退到系统 TTS。
#
# 用法：
#   tool/record-promo.sh -s study
#   tool/record-promo.sh -s full -d 30 -l zh-Hans
#   tool/record-promo.sh -s study --build
#   tool/record-promo.sh --list
#
# 参数：
#   -s <scene>      必填：home | study | stats | coach | podcast | settings | full
#   -d <seconds>    可选：录屏时长；缺省 = 场景 beat + 8s（启动 + 缓冲）
#   -l <language>   可选：zh-Hans（默认）| en
#   -n <device name> 可选：默认 "InkSpeak Promo"
#   -o <out dir>    可选：默认 ../promo-video/public/recordings（相对本仓库）
#   -a <app path>   可选：.app 路径；缺省用默认 DerivedData 的 Debug-iphonesimulator
#   --build         先跑 flutter build ios --simulator --debug
#   --list          列出可用场景后退出
#   --help

set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
BUNDLE=uk.x81.inkspeak
SCENE=""
DURATION=""
LANGUAGE="zh-Hans"
DEVICE_NAME="InkSpeak Promo"
OUT_DIR="$ROOT/../promo-video/public/recordings"
APP_PATH=""
DO_BUILD=0
LIST_ONLY=0
DEVICE_TYPE="com.apple.CoreSimulator.SimDeviceType.iPhone-18-Pro"
RUNTIME_ID=""

# 场景时长（秒）：与 lib/core/promo.dart 的 PromoScenes.beat 对齐，beat + 2 再加 6s 启动缓冲
scene_duration() {
  case "$1" in
    home) echo 11 ;;
    study) echo 24 ;;
    stats) echo 12 ;;
    coach) echo 13 ;;
    podcast) echo 13 ;;
    settings) echo 12 ;;
    full) echo 28 ;;
    *) echo "" ;;
  esac
}

usage() {
  sed -n '2,37p' "$0" | sed 's/^# \{0,1\}//'
  exit "${1:-0}"
}

while [ $# -gt 0 ]; do
  case "$1" in
    -s) SCENE=$2; shift 2 ;;
    -d) DURATION=$2; shift 2 ;;
    -l) LANGUAGE=$2; shift 2 ;;
    -n) DEVICE_NAME=$2; shift 2 ;;
    -o) OUT_DIR=$2; shift 2 ;;
    -a) APP_PATH=$2; shift 2 ;;
    --build) DO_BUILD=1; shift ;;
    --list) LIST_ONLY=1; shift ;;
    --help|-h) usage 0 ;;
    *) echo "unknown argument: $1" >&2; usage 1 ;;
  esac
done

if [ "$LIST_ONLY" -eq 1 ]; then
  echo "scene       default_seconds"
  for s in home study stats coach podcast settings full; do
    printf '%-11s %s\n' "$s" "$(scene_duration "$s")"
  done
  exit 0
fi

[ -n "$SCENE" ] || { echo "缺少 -s <scene>（--list 查看）" >&2; exit 1; }
[ -n "$(scene_duration "$SCENE")" ] || { echo "未知场景: $SCENE（--list 查看）" >&2; exit 1; }
[ -n "$DURATION" ] || DURATION=$(scene_duration "$SCENE")

case "$LANGUAGE" in
  en) LOCALE=en_US ;;
  zh-Hans|zh) LOCALE=zh_CN ;;
  *) echo "未知语言: $LANGUAGE" >&2; exit 1 ;;
esac

command -v xcrun >/dev/null || { echo "找不到 xcrun（需要 macOS + Xcode）" >&2; exit 1; }

# ffmpeg/ffprobe：优先系统 PATH；否则复用 promo-video 里 Remotion 自带的版本
FFDIR=""
if ! command -v ffmpeg >/dev/null || ! command -v ffprobe >/dev/null; then
  REMOTION_COMP="$ROOT/../promo-video/node_modules/@remotion/compositor-darwin-arm64"
  if [ -x "$REMOTION_COMP/ffmpeg" ] && [ -x "$REMOTION_COMP/ffprobe" ]; then
    FFDIR=$REMOTION_COMP
    export DYLD_LIBRARY_PATH="$FFDIR${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
    export FFMPEG_BIN="$FFDIR/ffmpeg"
    export FFPROBE_BIN="$FFDIR/ffprobe"
  else
    echo "找不到 ffmpeg/ffprobe（brew install ffmpeg）" >&2
    exit 1
  fi
fi

# 解析模拟器运行时：优先 iOS 27，其次任意可用 iOS 运行时
if [ -z "$RUNTIME_ID" ]; then
  RUNTIME_ID=$(xcrun simctl list runtimes | grep -oE 'com\.apple\.CoreSimulator\.SimRuntime\.iOS-[0-9]+-[0-9]+' | grep -E 'iOS-27' | head -1)
  [ -n "$RUNTIME_ID" ] || RUNTIME_ID=$(xcrun simctl list runtimes | grep -oE 'com\.apple\.CoreSimulator\.SimRuntime\.iOS-[0-9]+-[0-9]+' | head -1)
  [ -n "$RUNTIME_ID" ] || { echo "找不到可用的 iOS 模拟器运行时" >&2; exit 1; }
fi

FLUTTER=${FLUTTER:-/Users/rg/development/flutter/bin/flutter}
[ -x "$FLUTTER" ] || FLUTTER=$(command -v flutter || true)
[ -n "$FLUTTER" ] || { echo "找不到 flutter；设置 FLUTTER=/path/to/flutter" >&2; exit 1; }

if [ "$DO_BUILD" -eq 1 ]; then
  echo "== flutter build ios --simulator --debug"
  (cd "$ROOT" && "$FLUTTER" build ios --simulator --debug --no-codesign)
fi

if [ -z "$APP_PATH" ]; then
  APP_PATH="$ROOT/build/ios/iphonesimulator/Runner.app"
fi
[ -d "$APP_PATH" ] || {
  echo "找不到 .app: $APP_PATH（先运行 --build 或 flutter build ios --simulator --debug）" >&2
  exit 1
}

mkdir -p "$OUT_DIR"

UDID=$(xcrun simctl list devices | grep -F "    $DEVICE_NAME (" | head -1 | sed -E 's/.*\(([0-9A-F-]{36})\).*/\1/')
if [ -z "$UDID" ]; then
  UDID=$(xcrun simctl create "$DEVICE_NAME" "$DEVICE_TYPE" "$RUNTIME_ID" 2>&1) || {
    echo "创建模拟器失败: $UDID" >&2
    exit 1
  }
  echo "created simulator $DEVICE_NAME $UDID"
fi
[ -n "$UDID" ] || { echo "没有找到或创建模拟器 $DEVICE_NAME" >&2; exit 1; }
echo "simulator $DEVICE_NAME $UDID"

xcrun simctl bootstatus "$UDID" -b > /dev/null
xcrun simctl ui "$UDID" appearance light
xcrun simctl spawn "$UDID" defaults write -g AppleLanguages -array "$LANGUAGE"
xcrun simctl spawn "$UDID" defaults write -g AppleLocale -string "$LOCALE"
xcrun simctl spawn "$UDID" defaults write com.apple.keyboard.preferences DidShowContinuousPathIntroduction -bool true
xcrun simctl status_bar "$UDID" override \
  --time 9:41 --dataNetwork wifi --wifiBars 3 --cellularBars 4 \
  --batteryState discharging --batteryLevel 100 > /dev/null

xcrun simctl install "$UDID" "$APP_PATH"
xcrun simctl privacy "$UDID" grant photos "$BUNDLE" 2>/dev/null || true
xcrun simctl privacy "$UDID" grant microphone "$BUNDLE" 2>/dev/null || true
xcrun simctl privacy "$UDID" grant speech-recognition "$BUNDLE" 2>/dev/null || true

APP_DATA=$(xcrun simctl get_app_container "$UDID" "$BUNDLE" data 2>/dev/null || true)
[ -n "$APP_DATA" ] || { echo "找不到 App 数据容器（App 未安装？）" >&2; exit 1; }
rm -f "$APP_DATA/Documents/promo-timeline.json"

video=$OUT_DIR/$SCENE.mp4
log=$(mktemp -t inkspeak-promo)
rm -f "$video" "${video%.mp4}.timeline.json"

xcrun simctl terminate "$UDID" "$BUNDLE" 2>/dev/null || true
record_started=$(python3 -I -c 'import time; print(f"{time.time():.3f}")')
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

# 启动 App：-promo <scene> 触发 lib/core/promo.dart 的演示驱动
xcrun simctl launch "$UDID" "$BUNDLE" \
  -promo "$SCENE" \
  -AppleLanguages "($LANGUAGE)" -AppleLocale "$LOCALE" > /dev/null

# 等 App 写完时间线（最多 DURATION + 6 秒），再录 0.5s 尾巴
waited=0
limit=$(( DURATION + 6 ))
while [ ! -f "$APP_DATA/Documents/promo-timeline.json" ]; do
  sleep 0.5
  waited=$((waited + 1))
  if [ $waited -ge $(( limit * 2 )) ]; then
    echo "警告：App 未在 ${limit}s 内写出 promo-timeline.json，按固定时长停止" >&2
    break
  fi
done
sleep 0.6

kill -INT "$recorder" 2>&1 || true
wait "$recorder" || true
rm -f "$log"
xcrun simctl terminate "$UDID" "$BUNDLE" 2>/dev/null || true

[ -s "$video" ] || { echo "没有录到视频: $video" >&2; exit 1; }

# 扫录屏里的洋红同步帧（上半屏裁切后平均色 R>180,G<90,B>180）
# 同步时间优先从 App 写的时间线里的 syncAt（闪光时刻的 Unix 秒）算：
#   syncVideoTime = syncAt - recordStartedAt
# 若 App 没写 syncAt，再退回 ffmpeg 逐帧扫洋红帧（仅当系统 ffmpeg 带 rawvideo 时）。
sync_time=$(python3 -I - "$APP_DATA/Documents/promo-timeline.json" "$record_started" "$video" "${FFDIR:-}" <<'PY'
import json, os, shutil, subprocess, sys
app_timeline, started, video = sys.argv[1], float(sys.argv[2]), sys.argv[3]
ffdir = sys.argv[4] if len(sys.argv) > 4 else ""

sync_at = None
if os.path.exists(app_timeline):
    try:
        with open(app_timeline) as f:
            sync_at = json.load(f).get("syncAt")
    except Exception:
        pass

if sync_at:
    value = float(sync_at) - started
    if value >= 0:
        print(round(value, 3))
        raise SystemExit(0)

# fallback: 系统 ffmpeg 逐帧扫洋红帧
env = dict(os.environ)
if ffdir:
    env["DYLD_LIBRARY_PATH"] = ffdir
ffprobe_bin = os.path.join(ffdir, "ffprobe") if ffdir else "ffprobe"
ffmpeg_bin = os.path.join(ffdir, "ffmpeg") if ffdir else "ffmpeg"
try:
    times = subprocess.run(
        [ffprobe_bin, "-v", "error", "-select_streams", "v:0",
         "-show_entries", "frame=pts_time", "-of", "csv=p=0", video],
        capture_output=True, text=True, check=True, env=env).stdout.split()
    pixels = subprocess.run(
        [ffmpeg_bin, "-v", "error", "-i", video, "-fps_mode", "passthrough",
         "-vf", "crop=iw/2:ih/2,scale=1:1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
        capture_output=True, check=True, env=env).stdout
except Exception:
    raise SystemExit(0)
for i in range(min(len(times), len(pixels) // 3)):
    r, g, b = pixels[i * 3:i * 3 + 3]
    if r > 180 and g < 90 and b > 180:
        print(times[i].strip(","))
        break
PY
)

if [ -n "${FFDIR:-}" ]; then
  length=$(DYLD_LIBRARY_PATH="$FFDIR" "$FFDIR/ffprobe" -v error -show_entries format=duration -of csv=p=0 "$video")
else
  length=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$video")
fi

# 合并 App 写的时间线（events/syncAt）与录屏同步点
python3 -I - "$OUT_DIR/$SCENE.timeline.json" "$APP_DATA/Documents/promo-timeline.json" "$SCENE" "$length" "$sync_time" <<'PY'
import json, os, sys
target, app_timeline, scene, length, sync = sys.argv[1:6]
length = float(length or 0)
sync = float(sync) if sync else None

events = []
duration = None
if os.path.exists(app_timeline):
    try:
        with open(app_timeline) as f:
            data = json.load(f)
        events = data.get("events", [])
        duration = float(data.get("duration", 0))
    except Exception as e:
        print(f"警告：读取 App 时间线失败: {e}")

out = {
    "scene": scene,
    "events": events,
}
if duration is not None:
    out["duration"] = round(duration, 3)
if sync is not None:
    out["syncVideoTime"] = round(sync, 3)
with open(target, "w") as f:
    json.dump(out, f, indent=2, sort_keys=True)
print(f"{scene}: ok → {target} (sync={sync}, events={len(events)})")
PY

echo "done: $video"
echo "next: 在 promo-video/src/Root.tsx 设 recording: 'recordings/$SCENE.mp4' 和 timeline: 'recordings/$SCENE.timeline.json'，然后 npm run studio"
