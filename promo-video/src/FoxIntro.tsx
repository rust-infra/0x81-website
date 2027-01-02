import React from 'react';
import {
  AbsoluteFill,
  Img,
  interpolate,
  spring,
  staticFile,
  useCurrentFrame,
  useVideoConfig,
} from 'remotion';
import {BrandMark} from './components/BrandMark';
import {FoxCharacter, FOX_INTRO_SECONDS, FOX_LOCKUP_START} from './components/FoxCharacter';
import {C, clamp, easeInOutCubic, fontStack, HEIGHT, paperBackground} from './theme';

export {FOX_INTRO_SECONDS};

/** 舞台卡片在画布上的位置（viewBox 520×690 等比放大到 560×743） */
const CARD = {left: 260, top: 150, width: 560, height: 743};

/** 台词气泡时间表（与 FoxCharacter 的口型 / 挥手时间对齐） */
const BUBBLES = [
  {start: 0.72, end: 2.9, text: "Hi! I'm the InkSpeak fox.", tag: 'Say hello'},
  {start: 3.02, end: 5.05, text: "Let's practice English together!", tag: 'Every day, 10 minutes'},
] as const;

/** 结尾品牌卡开始时间 */
const LOCKUP_START = FOX_LOCKUP_START;

/** 喙音/说话状态强度：气泡显示期间为 1，其余为 0（带一点缓入缓出） */
function speakIntensity(t: number): number {
  let v = 0;
  for (const b of BUBBLES) {
    const fade = Math.min(0.18, (b.end - b.start) / 4);
    const inP = clamp((t - b.start) / fade, 0, 1);
    const outP = clamp((b.end - t) / fade, 0, 1);
    v = Math.max(v, Math.min(inP, outP));
  }
  return v;
}

const Sparkle: React.FC<{x: number; y: number; size: number; phase: number; frame: number; fps: number; color?: string}> = ({
  x,
  y,
  size,
  phase,
  frame,
  fps,
  color = C.amber,
}) => {
  const twinkle = interpolate(Math.sin((frame / fps) * 2.2 + phase), [-1, 1], [0.2, 0.95]);
  return (
    <path
      d={`M ${x} ${y - size} Q ${x} ${y} ${x + size} ${y} Q ${x} ${y} ${x} ${y + size} Q ${x} ${y} ${x - size} ${y} Q ${x} ${y} ${x} ${y - size} Z`}
      fill={color}
      opacity={twinkle}
    />
  );
};

/** 小狐狸旁边的漂浮口语卡 */
const FloatChip: React.FC<{
  left: number;
  top: number;
  rotate: number;
  delay: number;
  main: string;
  sub: string;
  frame: number;
  fps: number;
}> = ({left, top, rotate, delay, main, sub, frame, fps}) => {
  const t = frame / fps;
  const enter = spring({frame: frame - Math.round(delay * fps), fps, config: {damping: 13, stiffness: 140, mass: 0.8}});
  const drift = Math.sin(t * 1.6 + delay * 2.1) * 9;
  const tilt = Math.sin(t * 1.1 + delay) * 2;
  return (
    <div
      style={{
        position: 'absolute',
        left,
        top: top + drift,
        transform: `translateY(${(1 - enter) * 40}px) scale(${0.7 + 0.3 * enter}) rotate(${rotate + tilt}deg)`,
        opacity: enter,
        padding: '14px 20px',
        borderRadius: 26,
        background: 'rgba(255, 252, 245, 0.95)',
        border: '1.5px solid rgba(33,27,22,0.08)',
        boxShadow: '0 16px 32px rgba(120, 84, 40, 0.16)',
        fontFamily: fontStack,
        color: C.ink,
        textAlign: 'center',
      }}
    >
      <div style={{fontSize: 27, fontWeight: 800, lineHeight: 1.15, whiteSpace: 'nowrap'}}>{main}</div>
      <div style={{fontSize: 17, fontWeight: 600, color: C.inkFaint, marginTop: 4, letterSpacing: 0.5}}>{sub}</div>
    </div>
  );
};

/** 气泡里的声波条 */
const VoiceBars: React.FC<{frame: number; active: number}> = ({frame, active}) => (
  <div style={{display: 'flex', alignItems: 'center', gap: 5, height: 42, flexShrink: 0, opacity: active}}>
    {[0, 1, 2, 3, 4].map((i) => {
      const h = 8 + (0.35 + 0.65 * Math.abs(Math.sin(frame * 0.4 + i * 1.15))) * 32 * active;
      return (
        <div
          key={i}
          style={{
            width: 7,
            height: h,
            borderRadius: 4,
            background: i % 2 === 0 ? C.accent : C.amber,
          }}
        />
      );
    })}
  </div>
);

/** 小狐狸头戴耳机麦克风发出的声波弧线 */
const MicWaves: React.FC<{frame: number; fps: number; intensity: number}> = ({frame, fps, intensity}) => {
  if (intensity <= 0.01) return null;
  // 角色麦克风在 viewBox (466, 380)，映射到画布
  const cx = CARD.left + 6 + (453 / 520) * (CARD.width - 12);
  const cy = CARD.top + 6 + (400 / 690) * (CARD.height - 12);
  const a = 0.52;
  return (
    <svg width="100%" height="100%" viewBox={`0 0 1080 ${HEIGHT}`} style={{position: 'absolute', inset: 0}} aria-hidden>
      {[0, 1, 2].map((i) => {
        const p = (((frame / fps) * 1.15 + i * 0.3) % 1 + 1) % 1;
        const r = 22 + p * 56;
        const op = (0.2 + 0.75 * (1 - p)) * intensity;
        const x1 = cx + r * Math.cos(-a);
        const y1 = cy + r * Math.sin(-a);
        const x2 = cx + r * Math.cos(a);
        const y2 = cy + r * Math.sin(a);
        return (
          <path
            key={i}
            d={`M ${x1} ${y1} A ${r} ${r} 0 0 1 ${x2} ${y2}`}
            fill="none"
            stroke={C.accent}
            strokeWidth={7}
            strokeLinecap="round"
            opacity={op}
          />
        );
      })}
    </svg>
  );
};

/** 台词气泡：从头像 + 品牌名 + 文本 + 声波条 */
const Bubble: React.FC<{start: number; end: number; text: string; tag: string; frame: number; fps: number}> = ({
  start,
  end,
  text,
  tag,
  frame,
  fps,
}) => {
  const enterFrame = frame - Math.round(start * fps);
  const exitFrame = Math.round(end * fps) - frame;
  if (enterFrame < 0 || exitFrame < 0) return null;
  const enter = spring({frame: enterFrame, fps, config: {damping: 12, stiffness: 210, mass: 0.65}});
  const out = interpolate(exitFrame, [0, Math.round(0.2 * fps)], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });
  const intensity = Math.min(
    clamp(enterFrame / (0.15 * fps), 0, 1),
    clamp(exitFrame / (0.15 * fps), 0, 1),
  );

  return (
    <div
      style={{
        position: 'absolute',
        left: 104,
        top: 906,
        width: 872,
        boxSizing: 'border-box',
        padding: '20px 28px 20px 22px',
        borderRadius: 38,
        borderBottomLeftRadius: 12,
        background: 'rgba(255, 252, 245, 0.98)',
        border: `2px solid ${C.accentSoft}`,
        boxShadow: '0 22px 44px rgba(120, 84, 40, 0.22)',
        fontFamily: fontStack,
        color: C.ink,
        display: 'flex',
        alignItems: 'center',
        gap: 20,
        opacity: Math.min(1, enter * 1.3) * out,
        transform: `translateY(${(1 - enter) * 28}px) scale(${0.82 + 0.18 * enter})`,
        transformOrigin: '12% 100%',
      }}
    >
      {/* 气泡尾巴指向小狐狸 */}
      <div
        style={{
          position: 'absolute',
          left: 86,
          top: -13,
          width: 26,
          height: 26,
          background: 'rgba(255, 252, 245, 0.98)',
          borderLeft: `2px solid ${C.accentSoft}`,
          borderTop: `2px solid ${C.accentSoft}`,
          borderRadius: 6,
          transform: 'rotate(45deg)',
        }}
      />
      {/* 头像 */}
      <div
        style={{
          width: 96,
          height: 96,
          borderRadius: '50%',
          overflow: 'hidden',
          border: `3px solid ${C.accentSoft}`,
          flexShrink: 0,
          background: '#F2F5F8',
          boxShadow: '0 8px 18px rgba(120,84,40,0.18)',
        }}
      >
        <Img
          src={staticFile('images/fox-head.png')}
          style={{width: '100%', height: '100%', objectFit: 'cover', transform: 'scale(1.22) translateY(2%)'}}
        />
      </div>
      {/* 文案 */}
      <div style={{flex: 1, minWidth: 0}}>
        <div style={{fontSize: 19, fontWeight: 800, letterSpacing: 1.5, color: C.accent, textTransform: 'uppercase'}}>
          {tag}
        </div>
        <div style={{fontSize: 34, fontWeight: 800, lineHeight: 1.22, marginTop: 4}}>{text}</div>
      </div>
      <VoiceBars frame={frame} active={intensity} />
    </div>
  );
};

/** 结尾品牌锁定区 */
const Lockup: React.FC<{frame: number; fps: number}> = ({frame, fps}) => {
  const local = frame - Math.round(LOCKUP_START * fps);
  if (local < 0) return null;
  const mark = spring({frame: local, fps, config: {damping: 12, stiffness: 160, mass: 0.8}});
  const title = spring({frame: local - 8, fps, config: {damping: 16, stiffness: 150}});
  const tagline = spring({frame: local - 16, fps, config: {damping: 18, stiffness: 140}});
  const pill = spring({frame: local - 26, fps, config: {damping: 18, stiffness: 140}});

  return (
    <div
      style={{
        position: 'absolute',
        left: 0,
        right: 0,
        top: 1052,
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        fontFamily: fontStack,
        color: C.ink,
      }}
    >
      <div style={{display: 'flex', alignItems: 'center', gap: 22}}>
        <div
          style={{
            transform: `scale(${mark}) rotate(${(1 - mark) * -14}deg)`,
            filter: 'drop-shadow(0 16px 26px rgba(196,63,22,0.28))',
            display: 'flex',
          }}
        >
          <BrandMark size={84} />
        </div>
        <span
          style={{
            fontSize: 82,
            fontWeight: 800,
            letterSpacing: -2,
            lineHeight: 1,
            opacity: title,
            transform: `translateY(${(1 - title) * 18}px)`,
          }}
        >
          InkSpeak
        </span>
      </div>
      <div
        style={{
          marginTop: 14,
          fontSize: 34,
          fontWeight: 700,
          color: C.inkSoft,
          opacity: tagline,
          transform: `translateY(${(1 - tagline) * 14}px)`,
        }}
      >
        Listen first, before you speak.
      </div>
      <div
        style={{
          marginTop: 16,
          display: 'flex',
          alignItems: 'center',
          gap: 12,
          padding: '11px 24px',
          borderRadius: 999,
          background: 'rgba(255, 252, 245, 0.92)',
          border: '1.5px solid rgba(33,27,22,0.08)',
          boxShadow: '0 12px 26px rgba(120,84,40,0.14)',
          fontSize: 22,
          fontWeight: 700,
          color: C.inkSoft,
          opacity: pill,
          transform: `scale(${0.8 + 0.2 * pill})`,
        }}
      >
        <span style={{width: 10, height: 10, borderRadius: 999, background: C.accent}} />
        10 minutes a day · make English muscle memory
      </div>
    </div>
  );
};

/**
 * InkSpeak 小狐狸形象片：7 秒竖版（1080×1350，60fps）。
 * 小狐狸从舞台蹦出 → 两句口语气泡（带声波）→ 品牌锁定结尾。
 */
export const FoxIntro: React.FC = () => {
  const frame = useCurrentFrame();
  const {fps} = useVideoConfig();
  const t = frame / fps;

  // 入场
  const stageIn = spring({frame, fps, config: {damping: 14, stiffness: 130, mass: 0.9}});

  // 说话节奏（口型与动作由 FoxCharacter 内部驱动）
  const intensity = speakIntensity(t);

  const rayAngle = t * 12;

  return (
    <AbsoluteFill style={{background: paperBackground, overflow: 'hidden', fontFamily: fontStack}}>
      {/* 背景光斑 */}
      <div
        style={{
          position: 'absolute',
          top: -220 + Math.sin(t * 0.7) * 22,
          right: -220,
          width: 720,
          height: 720,
          borderRadius: '50%',
          background: 'radial-gradient(circle at 40% 40%, rgba(246,196,83,0.52), rgba(246,196,83,0) 70%)',
        }}
      />
      <div
        style={{
          position: 'absolute',
          bottom: -260 + Math.cos(t * 0.6) * 20,
          left: -240,
          width: 760,
          height: 760,
          borderRadius: '50%',
          background: 'radial-gradient(circle at 60% 40%, rgba(228,87,46,0.22), rgba(228,87,46,0) 70%)',
        }}
      />

      {/* 背景涂鸦：点阵 + 声波环 + 星芒 */}
      <svg width="100%" height="100%" viewBox={`0 0 1080 ${HEIGHT}`} style={{position: 'absolute', inset: 0}} aria-hidden>
        <defs>
          <pattern id="foxIntroDots" width="30" height="30" patternUnits="userSpaceOnUse">
            <circle cx="2" cy="2" r="1.6" fill="rgba(33,27,22,0.09)" />
          </pattern>
        </defs>
        <rect width="1080" height={HEIGHT} fill="url(#foxIntroDots)" opacity="0.5" />

        {/* 舞台背后的旋转光芒 */}
        <g transform={`translate(540 ${CARD.top + CARD.height / 2}) rotate(${rayAngle})`} opacity={0.5}>
          {Array.from({length: 18}).map((_, i) => (
            <rect
              key={i}
              x={-4}
              y={-486}
              width={8}
              height={38}
              rx={4}
              fill={i % 2 === 0 ? C.amber : C.accentSoft}
              transform={`rotate(${i * 20})`}
            />
          ))}
        </g>
        {/* 舞台背后的圆环 */}
        <circle cx={540} cy={CARD.top + CARD.height / 2} r={452} fill="rgba(255,252,245,0.55)" />
        <circle
          cx={540}
          cy={CARD.top + CARD.height / 2}
          r={452}
          fill="none"
          stroke="rgba(228,87,46,0.16)"
          strokeWidth={4}
          strokeDasharray="2 18"
          strokeLinecap="round"
          transform={`rotate(${-rayAngle * 0.8} 540 ${CARD.top + CARD.height / 2})`}
        />

        <Sparkle x={172} y={250} size={20} phase={0.2} frame={frame} fps={fps} />
        <Sparkle x={920} y={214} size={24} phase={1.6} frame={frame} fps={fps} />
        <Sparkle x={96} y={640} size={15} phase={2.8} frame={frame} fps={fps} />
        <Sparkle x={986} y={700} size={17} phase={3.7} frame={frame} fps={fps} color={C.accent} />
        <Sparkle x={188} y={980} size={14} phase={4.3} frame={frame} fps={fps} />
        <Sparkle x={890} y={1030} size={16} phase={5.1} frame={frame} fps={fps} color={C.accent} />
      </svg>

      {/* 顶部品牌条 */}
      <div
        style={{
          position: 'absolute',
          top: 34,
          left: 44,
          display: 'flex',
          alignItems: 'center',
          gap: 14,
          opacity: stageIn,
        }}
      >
        <BrandMark size={46} />
        <span style={{fontSize: 32, fontWeight: 800, color: C.ink, letterSpacing: -0.5}}>InkSpeak</span>
        <span
          style={{
            marginLeft: 4,
            padding: '5px 14px',
            borderRadius: 999,
            border: '1.5px solid rgba(33,27,22,0.14)',
            fontSize: 16,
            fontWeight: 700,
            letterSpacing: 2,
            color: C.inkSoft,
          }}
        >
          YOUR ENGLISH COACH
        </span>
      </div>

      {/* 漂浮口语卡 */}
      <FloatChip left={30} top={260} rotate={-8} delay={0.35} main="Hello!" sub="/həˈloʊ/" frame={frame} fps={fps} />
      <FloatChip
        left={822}
        top={322}
        rotate={7}
        delay={0.55}
        main="How are you?"
        sub="Nice to meet you!"
        frame={frame}
        fps={fps}
      />

      {/* 舞台卡片 + 小狐狸 */}
      <div
        style={{
          position: 'absolute',
          left: CARD.left,
          top: CARD.top,
          width: CARD.width,
          height: CARD.height,
          borderRadius: 48,
          overflow: 'hidden',
          background: '#F1F4F7',
          border: '6px solid rgba(255,255,255,0.95)',
          boxShadow: '0 34px 60px rgba(120, 84, 40, 0.24), 0 0 0 2px rgba(33,27,22,0.06)',
          opacity: stageIn,
          transform: `translateY(${(1 - stageIn) * 70}px) scale(${0.9 + 0.1 * stageIn})`,
        }}
      >
        <svg
          width="100%"
          height="100%"
          viewBox="0 0 520 690"
          style={{display: 'block'}}
          aria-label="InkSpeak fox mascot"
        >
          <defs>
            <pattern id="foxStageGrid" width="26" height="26" patternUnits="userSpaceOnUse">
              <path d="M 26 0 L 0 0 0 26" fill="none" stroke="rgba(31,42,68,0.07)" strokeWidth="1.5" />
            </pattern>
          </defs>
          <rect width={520} height={690} fill="#EEF2F6" />
          <rect width={520} height={690} fill="url(#foxStageGrid)" />
          <circle cx={260} cy={252} r={212} fill="#FFFFFF" opacity={0.88} />
          <FoxCharacter t={t} />
        </svg>
      </div>

      {/* 麦克风声波 */}
      <MicWaves frame={frame} fps={fps} intensity={intensity} />

      {/* 台词气泡 */}
      {BUBBLES.map((b) => (
        <Bubble key={b.start} {...b} frame={frame} fps={fps} />
      ))}

      {/* 结尾品牌锁定 */}
      <Lockup frame={frame} fps={fps} />

      {/* 底部细进度条，暗示这是形象片而非循环动画 */}
      <div
        style={{
          position: 'absolute',
          left: 44,
          right: 44,
          bottom: 28,
          height: 6,
          borderRadius: 999,
          background: 'rgba(33,27,22,0.08)',
          overflow: 'hidden',
        }}
      >
        <div
          style={{
            height: '100%',
            width: `${easeInOutCubic(clamp(t / FOX_INTRO_SECONDS, 0, 1)) * 100}%`,
            background: `linear-gradient(90deg, ${C.amber}, ${C.accent})`,
            borderRadius: 999,
          }}
        />
      </div>
    </AbsoluteFill>
  );
};
