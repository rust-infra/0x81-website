import React from 'react';
import {
  AbsoluteFill,
  Audio,
  Img,
  interpolate,
  OffthreadVideo,
  Sequence,
  staticFile,
  useCurrentFrame,
  useVideoConfig,
} from 'remotion';
import {Backdrop} from './components/Backdrop';
import {Callouts} from './components/Callouts';
import {Captions} from './components/Captions';
import {EndCard} from './components/EndCard';
import {Mascot} from './components/Mascot';
import {BEZEL, PhoneMock, phoneScreenRect} from './components/PhoneMock';
import {PlaceholderScreen} from './components/PlaceholderScreen';
import {TouchRipple} from './components/TouchRipple';
import {C, clamp, easeInOutCubic, easeOutCubic, fontStack, WIDTH} from './theme';
import type {PromoProps, SceneClip, Timeline, VoiceLine} from './types';

/** 手机在画布上的布局：水平居中、完整显示（不裁切屏幕底部，留出倾斜余量） */
const PHONE_HEIGHT = 1000;
const PHONE_TOP = 296;

/** 预取所有场景的时间线 JSON（按 clip.id 索引） */
function useTimelines(clips: SceneClip[]): Record<string, Timeline | null> {
  const [map, setMap] = React.useState<Record<string, Timeline | null>>({});
  const key = clips
    .map((c) => `${c.id}:${typeof c.timeline === 'string' ? c.timeline : ''}`)
    .join('|');

  React.useEffect(() => {
    let alive = true;
    const inline: Record<string, Timeline | null> = {};
    for (const c of clips) {
      if (c.timeline && typeof c.timeline === 'object') inline[c.id] = c.timeline;
    }
    const pending = clips.filter((c) => typeof c.timeline === 'string');
    Promise.all(
      pending.map(async (c) => {
        try {
          const res = await fetch(staticFile(c.timeline as string));
          if (!res.ok) return [c.id, null] as const;
          return [c.id, (await res.json()) as Timeline] as const;
        } catch {
          return [c.id, null] as const;
        }
      }),
    ).then((entries) => {
      if (!alive) return;
      const next: Record<string, Timeline | null> = {...inline};
      for (const [id, tl] of entries) next[id] = tl;
      setMap(next);
    });
    return () => {
      alive = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);

  return map;
}

/** 读取 Edge 朗读清单 */
function useVoiceLines(src?: string | VoiceLine[]): VoiceLine[] {
  const [lines, setLines] = React.useState<VoiceLine[]>(Array.isArray(src) ? src : []);
  const key = Array.isArray(src) ? JSON.stringify(src) : src ?? '';

  React.useEffect(() => {
    if (typeof src !== 'string') {
      setLines(Array.isArray(src) ? src : []);
      return;
    }
    let alive = true;
    fetch(staticFile(src))
      .then((res) => (res.ok ? res.json() : []))
      .then((json) => {
        if (alive && Array.isArray(json)) setLines(json as VoiceLine[]);
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);

  return lines;
}

/** 单句朗读：首尾短淡入淡出，被下一次点击打断时自然收尾 */
const VoiceClip: React.FC<{line: VoiceLine; fps: number}> = ({line, fps}) => {
  const frame = useCurrentFrame();
  const dur = Math.max(1, Math.round((line.end - line.start) * fps));
  const fadeIn = Math.min(4, Math.max(1, Math.floor(dur / 4)));
  const fadeOut = Math.min(9, Math.max(1, Math.floor(dur / 3)));
  const volume = interpolate(
    frame,
    [0, fadeIn, Math.max(fadeIn, dur - fadeOut), dur],
    [0, 0.95, 0.95, 0],
    {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'},
  );
  return <Audio src={staticFile(line.src)} volume={volume} />;
};

export const PortraitPromo: React.FC<PromoProps> = ({
  clips,
  recording,
  timeline,
  recordingStart = 0.9,
  durationInFrames,
  captions = [],
  callouts = [],
  endCard,
  voiceover,
  mascotLines = [],
  syncVideoTime,
  brand = 'InkSpeak',
  badge,
  audio,
  showTouches = true,
  showFrame = true,
}) => {
  const frame = useCurrentFrame();
  const {fps, durationInFrames: total} = useVideoConfig();
  const t = frame / fps;
  const usedTotal = durationInFrames ?? total;

  // 兼容单录屏用法
  const effectiveClips: SceneClip[] = React.useMemo(() => {
    if (clips && clips.length > 0) return clips;
    return [
      {
        id: 'main',
        recording,
        timeline,
        start: 0,
        end: usedTotal / fps,
        recordingStart,
      },
    ];
  }, [clips, recording, timeline, recordingStart, usedTotal, fps]);

  const timelines = useTimelines(effectiveClips);
  const voiceLines = useVoiceLines(voiceover);

  const activeIndex = effectiveClips.findIndex((c) => t >= c.start && t < c.end);
  const activeClip = activeIndex >= 0 ? effectiveClips[activeIndex] : null;
  const activeTimeline =
    activeClip
      ? timelines[activeClip.id] ??
        (activeClip.timeline && typeof activeClip.timeline === 'object'
          ? activeClip.timeline
          : null)
      : null;

  const endStart = endCard?.start;
  const tailFade =
    endStart === undefined
      ? interpolate(frame, [usedTotal - 26, usedTotal - 4], [1, 0], {
          extrapolateLeft: 'clamp',
          extrapolateRight: 'clamp',
        })
      : 1;

  // 手机入场
  const enter = easeOutCubic(t / 0.95);
  const floatY = Math.sin(t * 1.05) * 7;
  const phoneTranslateY = (1 - enter) * 190 + floatY;

  // 视频场景：合成时间 recordingStart 对应录屏 sync 时刻
  const clipOffset = activeClip ? activeClip.recordingStart ?? activeClip.start : 0;
  const sync = syncVideoTime ?? activeTimeline?.syncVideoTime ?? 0;
  const startFromFrame = Math.max(0, Math.round((sync - clipOffset) * fps));

  // 学习场景里每次点击给一个轻微推近脉冲
  let punch = 0;
  if (activeClip?.recording && activeTimeline) {
    for (const e of activeTimeline.events) {
      if (e.kind !== 'tap') continue;
      const te = e.t + clipOffset;
      if (t >= te) punch += 0.02 * Math.exp(-(t - te) / 0.42);
    }
  }

  // 整体缓慢推近 + 场景切换时的轻微回弹
  const slowZoom = 0.025 * easeInOutCubic(t / 22);
  const switchPulse =
    activeClip && activeClip.start > 0.01 ? Math.exp(-(t - activeClip.start) / 0.16) : 0;
  const exitStart = endStart !== undefined ? endStart - 0.48 : Infinity;
  const exitP = endStart !== undefined ? easeInOutCubic((t - exitStart) / 0.48) : 0;
  // 功能页「打斜展示」：每个场景有自己的倾角 + 轻微摇摆；切换时从一侧滑入并回正
  const tilt = activeClip?.tilt ?? 0;
  const sinceClipStart = activeClip ? t - activeClip.start : 0;
  const slideDir = activeIndex % 2 === 0 ? -1 : 1;
  const clipEnter =
    activeClip && activeClip.start > 0.01 ? easeOutCubic(sinceClipStart / 0.55) : 1;
  const sway = tilt === 0 ? 0 : Math.sin(t * 0.95 + activeIndex) * 1.4;
  const phoneRotate = tilt + sway + (1 - clipEnter) * 9 * slideDir;
  const phoneSlideX = (1 - clipEnter) * 95 * slideDir;
  const clipEnterScale = 0.94 + 0.06 * clipEnter;
  const phoneScale =
    (0.9 + 0.1 * enter) *
      (1 + slowZoom + punch - 0.035 * switchPulse) *
      clipEnterScale -
    0.05 * exitP;
  const phoneOpacity = Math.min(1, enter * 2.2) * (1 - exitP);
  const phoneY = phoneTranslateY + exitP * 260;

  const phoneWidth =
    phoneScreenRect(PHONE_HEIGHT, showFrame).width + (showFrame ? BEZEL * 2 : 0);
  const phoneLeft = (WIDTH - phoneWidth) / 2;
  const screenRect = phoneScreenRect(PHONE_HEIGHT, showFrame);
  const screenOrigin = {
    x: phoneLeft + (showFrame ? BEZEL : 0),
    y: PHONE_TOP + (showFrame ? BEZEL : 0),
  };

  // 触控涟漪：只对视频场景生效
  const rippleEvents = activeClip?.recording && activeTimeline ? activeTimeline.events : [];

  // 静态功能页缓慢推近
  const clipProgress = activeClip
    ? clamp((t - activeClip.start) / Math.max(0.1, activeClip.end - activeClip.start), 0, 1)
    : 0;

  // 片尾背景提亮
  const endDim =
    endStart !== undefined
      ? interpolate(t, [endStart - 0.15, endStart + 0.4], [0, 1], {
          extrapolateLeft: 'clamp',
          extrapolateRight: 'clamp',
        })
      : 0;

  // BGM 在有朗读时自动压低
  const bgmVolume = (f: number) => {
    const base = interpolate(
      f,
      [0, fps * 0.5, usedTotal - fps * 1.3, usedTotal],
      [0, 0.62, 0.62, 0],
      {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'},
    );
    let duck = 0;
    for (const line of voiceLines) {
      const d = interpolate(
        f,
        [
          (line.start - 0.12) * fps,
          line.start * fps,
          line.end * fps,
          (line.end + 0.22) * fps,
        ],
        [0, 1, 1, 0],
        {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'},
      );
      duck = Math.max(duck, d);
    }
    return base * (1 - 0.62 * duck);
  };

  const renderClipScreen = () => {
    if (!activeClip) return null;
    if (activeClip.recording) {
      return (
        <OffthreadVideo
          key={activeClip.id}
          src={staticFile(activeClip.recording)}
          startFrom={startFromFrame}
          muted
          style={{width: '100%', height: '100%', objectFit: 'cover'}}
        />
      );
    }
    if (activeClip.image) {
      return (
        <Img
          key={activeClip.id}
          src={staticFile(activeClip.image)}
          style={{
            width: '100%',
            height: '100%',
            objectFit: 'cover',
            // 完整显示整页：只做极轻微推近，不裁切状态栏和底部导航
            transform: `scale(${1 + 0.012 * clipProgress})`,
          }}
        />
      );
    }
    return <PlaceholderScreen progress={clipProgress} />;
  };

  return (
    <AbsoluteFill style={{backgroundColor: C.paper, fontFamily: fontStack, overflow: 'hidden'}}>
      <Backdrop brand={brand} badge={activeClip?.badge ?? badge} fps={fps} />

      {/* 片尾时背景罩一层暖奶油色提亮 */}
      <AbsoluteFill
        style={{
          background: `radial-gradient(760px 620px at 50% 46%, rgba(255,250,240,0.92), rgba(251,244,232,0.5) 70%, transparent 100%)`,
          opacity: endDim,
          pointerEvents: 'none',
        }}
      />

      {audio ? <Audio src={staticFile(audio)} volume={bgmVolume} /> : null}

      {/* Edge 朗读 */}
      {voiceLines.map((line, i) => {
        const from = Math.max(0, Math.round(line.start * fps));
        const dur = Math.max(1, Math.round((line.end - line.start) * fps));
        if (line.end <= line.start) return null;
        return (
          <Sequence key={`${line.src}-${i}`} from={from} durationInFrames={dur}>
            <VoiceClip line={line} fps={fps} />
          </Sequence>
        );
      })}

      {/* 手机 + 涟漪层 */}
      <AbsoluteFill
        style={{
          opacity: phoneOpacity * tailFade,
          transform: `translate(${phoneSlideX}px, ${phoneY}px) scale(${phoneScale}) rotate(${phoneRotate}deg)`,
          transformOrigin: '50% 60%',
        }}
      >
        {/* 手机背后的暖色光晕 */}
        <div
          style={{
            position: 'absolute',
            left: WIDTH / 2 - 430,
            top: PHONE_TOP + 120,
            width: 860,
            height: 860,
            borderRadius: '50%',
            background: `radial-gradient(circle, rgba(246,196,83,0.42) 0%, rgba(228,87,46,0.16) 45%, transparent 70%)`,
            transform: `scale(${1 + Math.sin(t * 1.4) * 0.03})`,
            opacity: 0.9,
          }}
        />

        <div style={{position: 'absolute', left: phoneLeft, top: PHONE_TOP}}>
          <PhoneMock height={PHONE_HEIGHT} showFrame={showFrame}>
            {renderClipScreen()}
          </PhoneMock>
        </div>

        {showTouches && rippleEvents.length > 0 ? (
          <TouchRipple
            events={rippleEvents}
            offsetSeconds={clipOffset}
            device={{width: 393, height: 852}}
            screen={{
              x: screenOrigin.x,
              y: screenOrigin.y,
              width: screenRect.width,
              height: screenRect.height,
            }}
          />
        ) : null}
      </AbsoluteFill>

      {/* 小狐狸讲解员（压在片尾卡之上，片尾也会在旁边讲解） */}
      <div style={{position: 'absolute', inset: 0, zIndex: 30, pointerEvents: 'none'}}>
        <Mascot lines={mascotLines} />
      </div>

      {/* 功能贴纸 */}
      <Callouts callouts={callouts} />

      {/* 顶部渐隐（在字幕下方），保证字幕清晰 */}
      <AbsoluteFill
        style={{
          pointerEvents: 'none',
          background:
            'linear-gradient(180deg, rgba(251,244,232,0.94) 0%, rgba(251,244,232,0.68) 22%, rgba(251,244,232,0) 40%)',
        }}
      />

      {/* 字幕层 */}
      <div style={{opacity: tailFade}}>
        <Captions captions={captions} fps={fps} />
      </div>

      {/* 片尾品牌卡 */}
      {endCard ? (
        <div style={{position: 'absolute', inset: 0, zIndex: 20}}>
          <EndCard {...endCard} />
        </div>
      ) : null}

      {/* 底部轻暗角 */}
      <AbsoluteFill
        style={{
          pointerEvents: 'none',
          background: 'linear-gradient(0deg, rgba(120,84,40,0.14) 0%, rgba(120,84,40,0) 26%)',
        }}
      />
    </AbsoluteFill>
  );
};
