# promo-video

竖版演示视频模板：**模拟器录屏 + Remotion 合成**。

画布 1080×1350（4:5，X / 小红书竖屏信息流），60fps。录屏放进 `public/recordings/`，Remotion 负责手机模型、纸面背景、逐条字幕和触控涟漪；缺录屏时手机里显示占位屏，模板零素材也能出片。

## 快速开始

```sh
cd promo-video
npm install
npm run studio          # 打开 Remotion Studio 实时预览
npm run render          # 渲染 out/PortraitPromo.mp4
npm run typecheck       # tsc 类型检查
```

模板默认不依赖任何外部素材即可渲染（手机显示占位屏，字幕按 16s 时间表播放）。

## 接入真实录屏

### 1. 采集（iOS 模拟器，macOS + Xcode + ffmpeg）

```sh
scripts/record-simulator.sh -b com.your.bundle -s my-scene -d 12
```

脚本会：

1. 准备名为 `Promo iPhone` 的模拟器（浅色外观、状态栏固定 `9:41` 满电 Wi-Fi、语言地区）
2. `xcrun simctl io recordVideo --codec h264` 录屏
3. `xcrun simctl launch ... -promo <scene>` 启动 App 自动跑演示脚本
4. 记录 `public/recordings/<scene>.mp4` 与 `<scene>.timeline.json`
5. 若 App 在演示开始前闪过一帧洋红（`#FF00FF`），用 ffmpeg 逐帧扫出它的时间戳写入 `syncVideoTime`

> 同步闪光约定：App 在真正开始演示前闪 0.05s 洋红。合成时把该帧对齐到片头结束时刻，从此处开始播放录屏，自动裁掉 App 启动/加载阶段。

参数见 `scripts/record-simulator.sh --help`。

### 2. 事件时间线（可选，用于触控涟漪）

`public/recordings/<scene>.timeline.json`：

```json
{
  "scene": "demo",
  "duration": 12,
  "syncVideoTime": 0,
  "events": [
    {"t": 1.2, "kind": "tap", "x": 196, "y": 620, "label": "tap"},
    {"t": 4.6, "kind": "tap", "x": 300, "y": 700, "label": "tap"}
  ]
}
```

- `t` 为相对同步点的秒数；`x`/`y` 为设备坐标（pt，基准 393×852）
- `kind: "tap"` 会渲染涟漪，`type` / `mark` 目前只记录不渲染

### 3. 在 `src/Root.tsx` 里填 props

```ts
recording: 'recordings/demo.mp4',
timeline: 'recordings/demo.timeline.json',
recordingStart: 0.8,        // 片头秒数：手机以占位屏入场，0.8s 后切入录屏
```

或渲染时用 `--props` 覆盖：

```sh
npx remotion render PortraitPromo out/PortraitPromo.mp4 \
  --props='{"recording":"recordings/demo.mp4","recordingStart":0.8}'
```

## 合成参数（PromoProps，见 `src/types.ts`）

| 字段 | 说明 |
|---|---|
| `recording` | `public/` 下的录屏路径；缺省显示占位屏 |
| `timeline` | `public/` 下的时间线 JSON，或直接传对象 |
| `recordingStart` | 片头秒数（录屏开始出现的合成时间） |
| `syncVideoTime` | 录屏里同步闪光秒数；缺省读 `timeline.syncVideoTime` |
| `captions` | `{start, end?, title, subtitle?}[]`，时间单位秒 |
| `audio` | `public/` 下的 BGM 路径（如 `audio/bgm.mp3`） |
| `brand` | 左上角品牌条文字 |
| `showTouches` / `showFrame` | 触控涟漪 / 手机外壳开关 |

## 目录

```
promo-video/
├── src/
│   ├── index.ts               # registerRoot
│   ├── Root.tsx               # <Composition> + defaultProps
│   ├── PortraitPromo.tsx      # 主合成：背景 + 手机 + 字幕 + 涟漪
│   ├── theme.ts               # 画布尺寸 / 配色 / 字体栈
│   ├── types.ts               # PromoProps / Timeline / Caption
│   └── components/
│       ├── Backdrop.tsx       # 纸面背景 + 品牌条
│       ├── PhoneMock.tsx      # 手机外框
│       ├── PlaceholderScreen.tsx  # 无素材占位屏
│       ├── Captions.tsx       # 字幕（弹簧入场 + 淡出）
│       └── TouchRipple.tsx    # 触控涟漪
├── scripts/record-simulator.sh
├── public/recordings/         # 录屏 + 时间线（模板自带一条 MockRecording 生成的 demo.mp4）
└── out/                       # 渲染产物
```

`MockRecording` 合成（450×975，12s）是仓库自带的假录屏，用来打通管线；`public/recordings/demo.mp4` 就是它渲染出来的。真实录屏就位后直接覆盖即可。

## BGM

把可商用音频放进 `public/audio/`，然后在 `defaultProps` 或 `--props` 里加 `audio: 'audio/bgm.mp3'`。

## 与参考视频的对应

参考：`x.com/__oQuery/status/2138587587531223257`（喵旅 Nyatabi 演示视频，2160×2700 竖版 19.5s）。其制作链路为：App 内置 `PromoScene` 脚本驱动真实 UI → shell 录制 `simctl io recordVideo` → 洋红帧同步 + `promo-timeline.json` → Remotion 合成。本模板复刻了后半段的合成与时间线对齐部分，App 侧的脚本驱动由各项目自行实现。
