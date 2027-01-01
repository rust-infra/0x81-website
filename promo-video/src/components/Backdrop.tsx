import React from 'react';
import {AbsoluteFill, interpolate, useCurrentFrame} from 'remotion';
import {C, fontStack, paperBackground} from '../theme';
import {BrandMark} from './BrandMark';

type FloatCard = {
  left: number;
  top: number;
  rotate: number;
  delay: number;
  children: React.ReactNode;
};

/** 手绘感装饰卡片（围绕手机两侧漂浮） */
const FloatCard: React.FC<{card: FloatCard; frame: number; fps: number}> = ({card, frame, fps}) => {
  const drift = Math.sin(frame / (fps * 2.4) + card.delay) * 10;
  const tilt = Math.sin(frame / (fps * 3.1) + card.delay) * 2.2;
  return (
    <div
      style={{
        position: 'absolute',
        left: card.left,
        top: card.top + drift,
        transform: `rotate(${card.rotate + tilt}deg)`,
        padding: '16px 20px',
        borderRadius: 26,
        background: 'rgba(255, 252, 245, 0.92)',
        border: '1.5px solid rgba(33, 27, 22, 0.08)',
        boxShadow: '0 18px 34px rgba(120, 84, 40, 0.14)',
        fontFamily: fontStack,
        color: C.ink,
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        gap: 4,
      }}
    >
      {card.children}
    </div>
  );
};

/** 四角星闪光 */
const Sparkle: React.FC<{x: number; y: number; size: number; phase: number; frame: number; fps: number}> = ({
  x,
  y,
  size,
  phase,
  frame,
  fps,
}) => {
  const twinkle = interpolate(Math.sin(frame / (fps * 0.8) + phase), [-1, 1], [0.25, 0.95]);
  return (
    <path
      d={`M ${x} ${y - size} Q ${x} ${y} ${x + size} ${y} Q ${x} ${y} ${x} ${y + size} Q ${x} ${y} ${x - size} ${y} Q ${x} ${y} ${x} ${y - size} Z`}
      fill={C.amber}
      opacity={twinkle}
    />
  );
};

/**
 * 纸张底色 + InkSpeak 风格的暖色手绘场景（太阳、书架、绿植、单词卡）。
 * 纯 SVG / CSS，无外部资产。
 */
export const Backdrop: React.FC<{brand?: string; badge?: string; fps: number}> = ({
  brand = 'InkSpeak',
  badge,
  fps,
}) => {
  const frame = useCurrentFrame();
  const blob1 = Math.sin(frame / (fps * 2.2)) * 26;
  const blob2 = Math.cos(frame / (fps * 2.8)) * 20;
  const rayAngle = frame / (fps * 24);

  const cards: FloatCard[] = [
    {
      left: 26,
      top: 410,
      rotate: -8,
      delay: 0.2,
      children: (
        <>
          <span style={{fontSize: 46, fontWeight: 800, lineHeight: 1, color: C.accent}}>Aa</span>
          <span style={{fontSize: 17, fontWeight: 600, color: C.inkFaint, letterSpacing: 1}}>/eɪ/</span>
        </>
      ),
    },
    {
      left: 856,
      top: 448,
      rotate: 7,
      delay: 1.4,
      children: (
        <>
          <svg width="72" height="40" viewBox="0 0 72 40" fill="none">
            <path
              d="M8 15h8l12-9v28l-12-9H8z"
              fill={C.accent}
              stroke={C.accent}
              strokeWidth="2"
              strokeLinejoin="round"
            />
            <path d="M36 12c4 4 4 12 0 16" stroke={C.accent} strokeWidth="3.2" strokeLinecap="round" />
            <path d="M45 6c8 8 8 20 0 28" stroke={C.accent} strokeWidth="3.2" strokeLinecap="round" opacity="0.7" />
            <path d="M54 1c11 11 11 27 0 38" stroke={C.accent} strokeWidth="3.2" strokeLinecap="round" opacity="0.4" />
          </svg>
          <span style={{fontSize: 17, fontWeight: 700, color: C.inkSoft, letterSpacing: 1}}>Edge voice</span>
        </>
      ),
    },
    {
      left: 48,
      top: 842,
      rotate: 5,
      delay: 2.6,
      children: (
        <>
          <span style={{fontSize: 21, fontWeight: 700}}>backpressure</span>
          <span style={{fontSize: 15, fontWeight: 500, color: C.inkFaint}}>ˈbækˌprɛʃər</span>
        </>
      ),
    },
  ];

  return (
    <AbsoluteFill style={{background: paperBackground, overflow: 'hidden'}}>
      {/* 暖色光斑 */}
      <div
        style={{
          position: 'absolute',
          top: -240 + blob1,
          right: -200 + blob2,
          width: 680,
          height: 680,
          borderRadius: '50%',
          background: 'radial-gradient(circle at 38% 38%, rgba(246,196,83,0.55), rgba(246,196,83,0) 70%)',
        }}
      />
      <div
        style={{
          position: 'absolute',
          bottom: -280 - blob2,
          left: -220 + blob1,
          width: 720,
          height: 720,
          borderRadius: '50%',
          background: 'radial-gradient(circle at 60% 40%, rgba(228,87,46,0.24), rgba(228,87,46,0) 70%)',
        }}
      />

      {/* 手绘场景 SVG */}
      <svg
        width="100%"
        height="100%"
        viewBox="0 0 1080 1350"
        style={{position: 'absolute', inset: 0}}
        aria-hidden
      >
        <defs>
          <linearGradient id="hillA" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor="#F9DCA8" stopOpacity="0.55" />
            <stop offset="100%" stopColor="#F6C453" stopOpacity="0.05" />
          </linearGradient>
          <linearGradient id="hillB" x1="0" y1="0" x2="1" y2="1">
            <stop offset="0%" stopColor="#F7B999" stopOpacity="0.45" />
            <stop offset="100%" stopColor="#E4572E" stopOpacity="0.04" />
          </linearGradient>
          <pattern id="dots" width="30" height="30" patternUnits="userSpaceOnUse">
            <circle cx="2" cy="2" r="1.6" fill="rgba(33,27,22,0.09)" />
          </pattern>
        </defs>

        {/* 纸张点阵 */}
        <rect width="1080" height="1350" fill="url(#dots)" opacity="0.55" />

        {/* 太阳 + 光芒 */}
        <g transform="translate(915 172)">
          <g transform={`rotate(${rayAngle})`} opacity="0.5">
            {Array.from({length: 12}).map((_, i) => (
              <rect
                key={i}
                x="-3"
                y="-158"
                width="6"
                height="26"
                rx="3"
                fill={C.amber}
                transform={`rotate(${i * 30})`}
              />
            ))}
          </g>
          <circle r="104" fill="#F9D98B" opacity="0.75" />
          <circle r="82" fill={C.amber} opacity="0.55" />
          <circle r="58" fill="#FBE3A2" opacity="0.95" />
        </g>

        {/* 远处山丘 */}
        <path d="M0 930 C 220 800 430 1010 650 1020 C 850 1030 980 950 1080 990 L1080 1350 L0 1350 Z" fill="url(#hillA)" />
        <path d="M0 1100 C 240 1020 500 1160 760 1120 C 920 1095 1010 1040 1080 1070 L1080 1350 L0 1350 Z" fill="url(#hillB)" />

        {/* 左下：书架 + 书 */}
        <g transform="translate(34 1030)">
          <rect x="0" y="118" width="206" height="16" rx="8" fill="#D9B48C" />
          <rect x="14" y="16" width="30" height="102" rx="7" fill="#E4572E" />
          <rect x="50" y="34" width="26" height="84" rx="7" fill="#F6C453" />
          <rect x="82" y="6" width="32" height="112" rx="7" fill="#7FAE8C" />
          <rect x="120" y="44" width="24" height="74" rx="7" fill="#7FA8D9" />
          <rect x="150" y="24" width="34" height="94" rx="7" fill="#F3A48C" />
          <path d="M92 6 L92 6" stroke="#fff" strokeWidth="0" />
        </g>

        {/* 电话线涂鸦 */}
        <path
          d="M40 690 q 30 -18 60 0 t 60 0 t 60 0"
          fill="none"
          stroke="rgba(33,27,22,0.12)"
          strokeWidth="4"
          strokeLinecap="round"
        />
        <path
          d="M860 690 q 30 -18 60 0 t 60 0 t 60 0"
          fill="none"
          stroke="rgba(33,27,22,0.12)"
          strokeWidth="4"
          strokeLinecap="round"
        />

        <Sparkle x={180} y={340} size={16} phase={0.2} frame={frame} fps={fps} />
        <Sparkle x={902} y={352} size={20} phase={1.6} frame={frame} fps={fps} />
        <Sparkle x={84} y={640} size={13} phase={2.8} frame={frame} fps={fps} />
        <Sparkle x={1000} y={690} size={15} phase={3.7} frame={frame} fps={fps} />
        <Sparkle x={240} y={1010} size={12} phase={4.3} frame={frame} fps={fps} />
      </svg>

      {/* 漂浮单词卡 */}
      {cards.map((card, i) => (
        <FloatCard key={i} card={card} frame={frame} fps={fps} />
      ))}

      {/* 顶部品牌条 */}
      <div
        style={{
          position: 'absolute',
          top: 34,
          left: 44,
          display: 'flex',
          alignItems: 'center',
          gap: 14,
          fontFamily: fontStack,
        }}
      >
        <BrandMark size={46} />
        <span style={{fontSize: 32, fontWeight: 800, color: C.ink, letterSpacing: -0.5}}>{brand}</span>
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
          DEMO
        </span>
      </div>

      {badge ? (
        <div
          style={{
            position: 'absolute',
            top: 36,
            right: 44,
            display: 'flex',
            alignItems: 'center',
            gap: 10,
            padding: '10px 20px',
            borderRadius: 999,
            background: 'rgba(255,252,245,0.92)',
            border: '1.5px solid rgba(33,27,22,0.08)',
            boxShadow: '0 10px 24px rgba(120,84,40,0.12)',
            fontFamily: fontStack,
            fontSize: 21,
            fontWeight: 700,
            color: C.inkSoft,
          }}
        >
          <span
            style={{
              width: 10,
              height: 10,
              borderRadius: 999,
              background: C.accent,
              opacity: interpolate(Math.sin(frame / (fps * 0.9)), [-1, 1], [0.45, 1]),
            }}
          />
          {badge}
        </div>
      ) : null}
    </AbsoluteFill>
  );
};
