#!/usr/bin/env python3
"""生成 promo 视频的轻量暖色 BGM（纯标准库合成，无外部素材依赖）。

输出：public/audio/bgm.wav（32kHz / 16-bit / 单声道，30.2 秒）

用法：
    python3 scripts/make-bgm.py
"""

import math
import os
import random
import struct
import wave

SR = 32000
DURATION = 30.2
OUT = os.path.join(os.path.dirname(__file__), "..", "public", "audio", "bgm.wav")

# 84 BPM，4 个和弦、每个 1 小节
BPM = 84.0
BEAT = 60.0 / BPM
BAR = BEAT * 4

# 和弦（Hz）：暖色 maj7 / min7 进行
CHORDS = [
    # Fmaj7
    [87.31, 130.81, 174.61, 220.00, 261.63],
    # Em7
    [82.41, 123.47, 164.81, 196.00, 246.94],
    # Dm7
    [73.42, 110.00, 146.83, 174.61, 220.00],
    # Cmaj7
    [65.41, 98.00, 130.81, 164.81, 196.00],
]

# 每小节上方的柔和旋律（拍偏移 -> 频率）
MELODY = [
    [(0.0, 440.0), (1.5, 523.25), (2.5, 392.0)],
    [(0.5, 493.88), (1.5, 392.0), (3.0, 329.63)],
    [(0.0, 349.23), (1.0, 440.0), (2.5, 392.0)],
    [(0.5, 392.0), (2.0, 329.63), (3.0, 261.63)],
]


def envelope(t, attack, decay):
    if t < 0 or t > attack + decay:
        return 0.0
    if t < attack:
        return t / attack
    return math.exp(-(t - attack) * 4.0 / decay)


def main():
    random.seed(7)
    total = int(SR * DURATION)
    buf = [0.0] * total

    def add(start_sec, samples):
        start = int(start_sec * SR)
        for i, v in enumerate(samples):
            j = start + i
            if 0 <= j < total:
                buf[j] += v

    # 柔和的和弦垫底 + 低音 + 拨弦旋律
    bars = int((DURATION - 0.8) / BAR) + 1
    for bar in range(bars):
        chord = CHORDS[bar % len(CHORDS)] if bar % len(CHORDS) else CHORDS[0]
        bar_t = bar * BAR
        for idx, freq in enumerate(chord):
            # pad：慢起音 + 缓释放的叠加正弦
            length = BAR + 0.9
            n = int(length * SR)
            samples = []
            for i in range(n):
                t = i / SR
                env = envelope(t, 0.35, length - 0.1)
                # 轻微失谐让音色更暖
                v = math.sin(2 * math.pi * freq * t) * 0.55
                v += math.sin(2 * math.pi * (freq * 1.003) * t + 0.4) * 0.35
                v += math.sin(2 * math.pi * freq * 2 * t) * 0.10
                samples.append(v * env * 0.085)
            add(bar_t, samples)

        # 低音根音
        root = chord[0]
        for beat_pos in (0.0, 2.0):
            n = int(1.8 * SR)
            samples = []
            for i in range(n):
                t = i / SR
                env = envelope(t, 0.02, 1.7)
                v = math.sin(2 * math.pi * root * t) + 0.25 * math.sin(2 * math.pi * root * 2 * t)
                samples.append(v * env * 0.16)
            add(bar_t + beat_pos * BEAT, samples)

        # 轻拨弦旋律
        for beat_off, freq in MELODY[bar % len(MELODY)]:
            n = int(1.4 * SR)
            samples = []
            for i in range(n):
                t = i / SR
                env = envelope(t, 0.008, 1.3)
                v = math.sin(2 * math.pi * freq * t)
                v += 0.42 * math.sin(2 * math.pi * freq * 2 * t) * math.exp(-t * 5)
                v += 0.18 * math.sin(2 * math.pi * freq * 3 * t) * math.exp(-t * 8)
                samples.append(v * env * 0.11)
            add(bar_t + beat_off * BEAT, samples)

    # 很轻的底噪，增加“录音室”暖感
    for i in range(total):
        buf[i] += (random.random() - 0.5) * 0.004

    # 首尾淡入淡出
    fade_in = int(0.45 * SR)
    fade_out = int(1.2 * SR)
    for i in range(total):
        if i < fade_in:
            buf[i] *= i / fade_in
        if i > total - fade_out:
            buf[i] *= max(0.0, (total - i) / fade_out)

    # 归一化到约 -3dB
    peak = max(1e-9, max(abs(v) for v in buf))
    scale = 0.68 / peak
    pcm = b"".join(
        struct.pack("<h", max(-32767, min(32767, int(v * scale * 32767)))) for v in buf
    )

    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with wave.open(OUT, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(pcm)
    print(f"wrote {os.path.normpath(OUT)} ({os.path.getsize(OUT)} bytes, {DURATION}s)")


if __name__ == "__main__":
    main()
