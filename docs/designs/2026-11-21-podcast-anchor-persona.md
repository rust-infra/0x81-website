# 职演播客主播「小演 / Echo」形象与声线设定

三套方向草图：[2026-11-21-podcast-anchor-concepts.html](2026-11-21-podcast-anchor-concepts.html)

动物方向（当前推荐）：[2026-11-21-podcast-anchor-animals.html](2026-11-21-podcast-anchor-animals.html)。
物种参考稿（先定像不像）：[2026-11-21-podcast-anchor-animals-ref.html](2026-11-21-podcast-anchor-animals-ref.html)。
狐狸动效样片：[2026-11-21-podcast-fox-motion.html](2026-11-21-podcast-fox-motion.html)。
真实感路线规格：[2026-11-21-podcast-fox-realism-spec.md](2026-11-21-podcast-fox-realism-spec.md)。
人形方向保留作对照，不再作为主方案。

## 一句话定位

小演不是新闻主播，也不是客服数字人；她是**陪你练英语对话的学习教练**。
视觉上保持纸张/线稿的克制感，声音上像电台搭档，而不是教科书朗读。

## 视觉方向

- 沿用现有线稿头像：圆脸、耳机/麦克风、少量线条，缩小到 24–56px 仍可辨认。
- 主色沿用纸张底色 + 现有 accent；不要引入第二种高饱和主色。
- 半身构图，正面或轻微 3/4；视线看镜头，手势少而慢。
- 表情只做三档：**在听（微笑/点头）**、**在说（嘴型变化）**、**待机（中性）**。
- 不做全身、不做快速走动、不做夸张手势；学习场景里“稳定”比“活泼”更重要。
- 演播室建议：暖灰/米白背景、桌面麦克风或耳机、柔和侧光；避免绿幕感和强新闻蓝。

## 声线

| 角色 | 听感 | 选音策略 |
|---|---|---|
| Coach / 教练 | 稳、略低、语速均匀 | 系统英文声线里优先 Alex / Daniel / Aaron / David |
| Learner / 你 | 更亮、更年轻、句尾略上扬 | 优先 Samantha / Karen / Zira / Tessa，且必须与 Coach 不同 |
| 中文翻译 | 清晰、中性 | 继续用 `speech_zh_voice`，不按角色拆 |

当前实现：`pickPodcastVoice()` 在系统 TTS 里自动挑两把不同的英文声线；
找不到第二把时回退同一把。云端音色（Google / ElevenLabs / Aliyun）暂不拆分，
因为它们的 voice id 与系统音色不是一个命名空间。

模拟器实测：Coach = Daniel（en-GB），Learner = Samantha（en-US）。
真机上如果装了 Alex，会优先用 Alex 作为 Coach。

## 演播室素材要求（MuseTalk）

- 9:16，建议 720×1080；半身，头顶留白不超过画面 15%。
- 8–12 秒可循环的静默/微动素材；只有眨眼、呼吸、轻微点头。
- 服装、背景、机位、色温整季固定；同一人物固定一个 `DH_STATE_DIR`。
- 首帧就是可用海报；不要依赖播放后才出现脸。
- 必须使用有商用授权的主播视频；仓库里的 `sun` 样片只用于开发验证，不能上线。

## Persona Sheet

- 名字：小演 / Echo
- 年龄感：27–32
- 性格：耐心、温和、有一点冷幽默；不卖萌、不说教
- 语速：Coach 0.9–1.0x；Learner 1.0–1.1x
- 口头禅（中文）：「先听一遍，再跟一句。」「这句可以再慢一点。」
- 口头禅（英文）：“Listen once, then say it with me.” “Let’s try that line again.”
- 禁止：模仿真人明星/主播、克隆未经授权的声音、夸张综艺腔、新闻播报腔

## 市面参考

- **Duolingo Characters**：强剪影、强表情、少量嘴型，适合小尺寸长期出现。
- **NotebookLM Audio Overviews**：两个有性格的声音互相接话，证明“双声线”比单声线更像节目。
- **新华社 AI 主播 / 湖南卫视小漾**：半身、正面、固定演播室的新闻主播构图，可借用机位与光线，不借用播报腔。
- **HeyGen / Synthesia / D-ID**：企业级真人数字人的半身构图、直视镜头、微动作规范。

## 下一步

1. 先做三套角色草图：温暖教练、轻松同伴、冷静电台主持；每套 3 个表情 + 2 个动作。
2. 用同一段 60 秒对话做 A/B，问目标用户“愿意继续听吗”“信任这个教练吗”。
3. 选定后再决定是 2D  puppet、3D toon，还是授权真人 MuseTalk 素材；不要三套混用。
