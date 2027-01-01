#!/usr/bin/env python3
"""用 dev 后端的 Edge TTS 生成「学习卡片」场景的英文朗读音频，并写出时间线清单。

前提：本地 dev 后端已启动（http://localhost:4323）且启用 TTS（provider=edge）。
读取：public/recordings/study.timeline.json（事件时间相对同步点）
输出：
  public/audio/voice/NN-*.wav   （已裁掉首尾静音 + 淡入淡出）
  public/audio/voiceover.json   -> [{src, start, end, text, cut}]

合成时间轴与 Root.tsx 的 study 场景起点保持一致（默认 2.4s，可 --study-start 覆盖）。
"""

import argparse
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import wave

ROOT = os.path.join(os.path.dirname(__file__), "..")
TIMELINE = os.path.join(ROOT, "public", "recordings", "study.timeline.json")
OUT_DIR = os.path.join(ROOT, "public", "audio", "voice")
MANIFEST = os.path.join(ROOT, "public", "audio", "voiceover.json")

API = os.environ.get("INKSPEAK_TTS_API", "http://localhost:4323/api/coach/tts")
TOKEN = os.environ.get("INKSPEAK_PROMO_TOKEN", "promo-token")
VOICE = os.environ.get("INKSPEAK_EDGE_VOICE", "en-US-AriaNeural")
LANGUAGE = "en-US"

# 与 lib/core/promo.dart 的 PromoApi 种子卡片保持一致
CARD_WORDS = ["concurrency", "idempotent", "backpressure"]
CARD_SENTENCES = [
    "Concurrency is hard to reason about.",
    "Make the endpoint idempotent so retries are safe.",
    "The queue applies backpressure when it is full.",
]

# 触发朗读的点击事件顺序（与 PromoScenes._study 脚本一致）
EVENT_SEQUENCE = ["startStudy", "flip", "good", "flip", "easy", "flip", "good"]

WORD_DELAY = 0.14  # 卡片出现后多久开口
SENTENCE_DELAY = 0.08  # 翻面后多久开口

# AI 陪练 / 课程播客场景的英文示范语音（关键时间点与 Root.tsx 的场景时间线对齐）
EXTRA_LINES = [
    {
        "name": "coach",
        "text": "Morning! How is the feature going?",
        "start": 18.55,
    },
    {
        "name": "podcast",
        "text": "Hi, I'm Alex. Welcome to the team.",
        "start": 21.55,
    },
]

SPEECH_THRESHOLD_DB = -38.0  # 静音判定阈值
SPEECH_PAD_START = 0.03
SPEECH_PAD_END = 0.06


def composer_tool(name: str) -> str:
    composer = os.path.join(
        ROOT, "node_modules", "@remotion", "compositor-darwin-arm64"
    )
    candidate = os.path.join(composer, name)
    if os.path.isfile(candidate):
        return candidate
    found = shutil.which(name)
    if found:
        return found
    raise SystemExit(f"找不到 {name}（需要 Remotion 依赖或系统 ffmpeg）")


def ffmpeg_env() -> dict:
    env = dict(os.environ)
    composer = os.path.join(
        ROOT, "node_modules", "@remotion", "compositor-darwin-arm64"
    )
    if os.path.isdir(composer):
        env["DYLD_LIBRARY_PATH"] = composer
    return env


def synth(text: str) -> bytes:
    payload = json.dumps(
        {"text": text, "language": LANGUAGE, "voice": VOICE, "provider": "edge"}
    ).encode("utf-8")
    req = urllib.request.Request(
        API,
        data=payload,
        method="POST",
        headers={
            "Content-Type": "application/json",
            "Authorization": f"Bearer {TOKEN}",
        },
    )
    with urllib.request.urlopen(req, timeout=60) as resp:
        data = resp.read()
    if len(data) < 500:
        raise RuntimeError(f"TTS returned too little audio for {text!r}: {len(data)} bytes")
    return data


def trim_speech(mp3_bytes: bytes, out_wav: str) -> float:
    """把 Edge mp3 解码成 24k 单声道 wav，裁掉首尾静音并加淡入淡出。返回时长（秒）。"""
    ffmpeg = composer_tool("ffmpeg")
    env = ffmpeg_env()
    with tempfile.TemporaryDirectory() as tmp:
        mp3_path = os.path.join(tmp, "raw.mp3")
        wav_path = os.path.join(tmp, "raw.wav")
        with open(mp3_path, "wb") as f:
            f.write(mp3_bytes)
        subprocess.run(
            [ffmpeg, "-v", "error", "-y", "-i", mp3_path, "-ac", "1", "-ar", "24000", wav_path],
            check=True,
            env=env,
        )
        with wave.open(wav_path, "rb") as w:
            sr = w.getframerate()
            n = w.getnframes()
            samples = list(w.readframes(n))
            # 16-bit little endian -> int
            pcm = [
                samples[i] | (samples[i + 1] << 8)
                for i in range(0, len(samples), 2)
            ]
            pcm = [v - 65536 if v >= 32768 else v for v in pcm]

    threshold = int(32768 * (10 ** (SPEECH_THRESHOLD_DB / 20)))
    first = next((i for i, v in enumerate(pcm) if abs(v) > threshold), 0)
    last = next(
        (i for i in range(len(pcm) - 1, -1, -1) if abs(pcm[i]) > threshold),
        len(pcm) - 1,
    )
    start = max(0, first - int(SPEECH_PAD_START * sr))
    end = min(len(pcm), last + 1 + int(SPEECH_PAD_END * sr))
    clip = pcm[start:end]

    fade_in = int(0.01 * sr)
    fade_out = int(0.09 * sr)
    total = len(clip)
    for i in range(min(fade_in, total)):
        clip[i] = int(clip[i] * i / fade_in)
    for i in range(min(fade_out, total)):
        idx = total - 1 - i
        clip[idx] = int(clip[idx] * i / fade_out)

    raw = bytearray()
    for v in clip:
        v = max(-32768, min(32767, v))
        if v < 0:
            v += 65536
        raw.append(v & 0xFF)
        raw.append((v >> 8) & 0xFF)
    os.makedirs(os.path.dirname(out_wav), exist_ok=True)
    with wave.open(out_wav, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes(bytes(raw))
    return total / sr


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--study-start", type=float, default=2.4)
    args = parser.parse_args()

    with open(TIMELINE) as f:
        timeline = json.load(f)
    taps = [e for e in timeline["events"] if e["kind"] == "tap"]
    by_label = {}
    for e in taps:
        by_label.setdefault(e["label"], []).append(e)

    ordered = []
    cursor = {label: 0 for label in set(EVENT_SEQUENCE)}
    for label in EVENT_SEQUENCE:
        idx = cursor[label]
        pool = by_label.get(label, [])
        if idx >= len(pool):
            raise SystemExit(f"timeline missing tap {label} #{idx}")
        ordered.append(pool[idx])
        cursor[label] += 1

    lines = []
    word_i = 0
    sentence_i = 0
    for i, ev in enumerate(ordered):
        label = ev["label"]
        t_start = args.study_start + ev["t"]
        t_end = args.study_start + ordered[i + 1]["t"] if i + 1 < len(ordered) else None
        if t_end is None:
            continue
        if label in ("startStudy", "good", "easy") and word_i < len(CARD_WORDS):
            lines.append(
                {
                    "text": CARD_WORDS[word_i],
                    "start": t_start + WORD_DELAY,
                    "end": t_end,
                    "event": label,
                }
            )
            word_i += 1
        elif label == "flip" and sentence_i < len(CARD_SENTENCES):
            lines.append(
                {
                    "text": CARD_SENTENCES[sentence_i],
                    "start": t_start + SENTENCE_DELAY,
                    "end": t_end,
                    "event": label,
                }
            )
            sentence_i += 1

    # 清掉旧音频，避免残留
    if os.path.isdir(OUT_DIR):
        for name in os.listdir(OUT_DIR):
            if name.endswith((".wav", ".mp3")):
                os.remove(os.path.join(OUT_DIR, name))

    manifest = []
    for i, line in enumerate(lines):
        slug = line["text"].lower().replace(" ", "-").replace(".", "").replace(",", "")[:28]
        filename = f"{i + 1:02d}-{slug}.wav"
        out_path = os.path.join(OUT_DIR, filename)
        speech = trim_speech(synth(line["text"]), out_path)
        window = line["end"] - line["start"]
        cut = speech > window
        play_end = line["end"] if cut else line["start"] + speech
        print(
            f"{filename}: speech {speech:.2f}s / window {window:.2f}s "
            f"-> {'cut at ' + format(play_end, '.2f') if cut else 'full'} "
            f"@{line['start']:.2f}"
        )
        manifest.append(
            {
                "src": f"audio/voice/{filename}",
                "start": round(line["start"], 3),
                "end": round(play_end, 3),
                "text": line["text"],
                "cut": cut,
            }
        )

    # AI 陪练 / 课程播客的英文示范语音
    for extra in EXTRA_LINES:
        filename = f"extra-{extra['name']}.wav"
        out_path = os.path.join(OUT_DIR, filename)
        speech = trim_speech(synth(extra["text"]), out_path)
        start = extra["start"]
        end = round(start + speech, 3)
        print(f"{filename}: speech {speech:.2f}s -> {start:.2f}-{end:.2f}")
        manifest.append(
            {
                "src": f"audio/voice/{filename}",
                "start": round(start, 3),
                "end": end,
                "text": extra["text"],
                "cut": False,
            }
        )

    with open(MANIFEST, "w") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=2)
    print(f"wrote {os.path.normpath(MANIFEST)} ({len(manifest)} lines)")


if __name__ == "__main__":
    main()
