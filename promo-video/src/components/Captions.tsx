import React from 'react';
import {interpolate, spring, useCurrentFrame, useVideoConfig} from 'remotion';
import {C, fontStack} from '../theme';
import type {Caption} from '../types';

/** 把标题里的高亮关键词拆出来，用马克笔底色标出 */
const TitleText: React.FC<{title: string; highlight?: string}> = ({title, highlight}) => {
  if (!highlight || !title.includes(highlight)) {
    return <>{title}</>;
  }
  const [before, ...rest] = title.split(highlight);
  const after = rest.join(highlight);
  return (
    <>
      {before}
      <span
        style={{
          position: 'relative',
          display: 'inline-block',
          padding: '0 12px',
          margin: '0 4px',
          borderRadius: 16,
          background: `linear-gradient(180deg, transparent 12%, ${C.accentPale} 12%, ${C.accentSoft} 100%)`,
          color: C.accentDeep,
          transform: 'rotate(-1.2deg)',
        }}
      >
        {highlight}
      </span>
      {after}
    </>
  );
};

export const Captions: React.FC<{captions: Caption[]; fps?: number}> = ({captions}) => {
  const frame = useCurrentFrame();
  const {fps} = useVideoConfig();
  const t = frame / fps;

  let cap: Caption | undefined;
  for (const c of captions) {
    if (t >= c.start && (c.end === undefined || t < c.end)) cap = c;
  }
  if (!cap) return null;

  const local = frame - Math.round(cap.start * fps);
  const springIn = (delay: number, damping = 16) =>
    spring({frame: local - delay, fps, config: {damping, stiffness: 170, mass: 0.75}});
  const tagIn = springIn(0, 18);
  const titleIn = springIn(3, 15);
  const subIn = springIn(7, 17);
  const exit =
    cap.end !== undefined
      ? interpolate(frame, [Math.round((cap.end - 0.28) * fps), Math.round(cap.end * fps)], [1, 0], {
          extrapolateLeft: 'clamp',
          extrapolateRight: 'clamp',
        })
      : 1;

  return (
    <div
      style={{
        position: 'absolute',
        left: 0,
        right: 0,
        top: 58,
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        gap: 10,
        padding: '0 70px',
        opacity: exit,
        fontFamily: fontStack,
        textAlign: 'center',
        pointerEvents: 'none',
      }}
    >
      {cap.tag ? (
        <div
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: 9,
            padding: '6px 16px 6px 14px',
            borderRadius: 999,
            background: 'rgba(255,252,245,0.94)',
            border: `1.5px solid ${C.accentSoft}`,
            boxShadow: '0 8px 20px rgba(196,63,22,0.12)',
            fontSize: 20,
            fontWeight: 800,
            letterSpacing: 1,
            color: C.accentDeep,
            opacity: Math.min(1, tagIn),
            transform: `translateY(${(1 - tagIn) * -18}px) scale(${0.86 + 0.14 * tagIn})`,
          }}
        >
          <span style={{width: 9, height: 9, borderRadius: 999, background: C.accent}} />
          {cap.tag}
        </div>
      ) : null}

      <div
        style={{
          fontSize: 62,
          lineHeight: 1.14,
          fontWeight: 900,
          letterSpacing: -1.5,
          color: C.ink,
          opacity: Math.min(1, titleIn * 1.3),
          transform: `translateY(${(1 - titleIn) * 42}px) scale(${0.9 + 0.1 * titleIn})`,
          textShadow: '0 2px 0 rgba(255,255,255,0.65)',
        }}
      >
        <TitleText title={cap.title} highlight={cap.highlight} />
      </div>

      {cap.subtitle ? (
        <div
          style={{
            display: 'inline-block',
            padding: '8px 22px',
            borderRadius: 999,
            background: 'rgba(255,252,245,0.82)',
            border: '1.5px solid rgba(33,27,22,0.07)',
            fontSize: 26,
            fontWeight: 600,
            color: C.inkSoft,
            opacity: Math.max(0, Math.min(1, subIn)),
            transform: `translateY(${(1 - subIn) * 20}px)`,
          }}
        >
          {cap.subtitle}
        </div>
      ) : null}
    </div>
  );
};
