import React from 'react';
import {interpolate, spring, useCurrentFrame, useVideoConfig} from 'remotion';
import {C, fontStack} from '../theme';
import type {EndCardProps} from '../types';
import {BrandMark} from './BrandMark';

/** 片尾品牌卡：Logo + 标语 + 功能胶囊，逐层弹簧入场 */
export const EndCard: React.FC<EndCardProps> = ({
  start,
  title = 'InkSpeak',
  tagline = 'Listen first, before you speak.',
  features = ['Word cards', 'AI Coach', 'Podcast'],
  footnote = '10 minutes a day · make English muscle memory',
}) => {
  const frame = useCurrentFrame();
  const {fps} = useVideoConfig();
  const local = frame - Math.round(start * fps);
  if (local < 0) return null;

  const backdropIn = interpolate(local, [0, Math.round(fps * 0.35)], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });
  const logo = spring({frame: local - 4, fps, config: {damping: 12, stiffness: 150, mass: 0.9}});
  const titleIn = spring({frame: local - 12, fps, config: {damping: 16, stiffness: 150}});
  const tagIn = spring({frame: local - 20, fps, config: {damping: 18, stiffness: 140}});
  const footIn = spring({frame: local - 48, fps, config: {damping: 18, stiffness: 140}});
  const ring = (local / fps) * 18;

  return (
    <div
      style={{
        position: 'absolute',
        inset: 0,
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        justifyContent: 'center',
        fontFamily: fontStack,
        opacity: backdropIn,
        paddingBottom: 40,
      }}
    >
      {/* 暖色光晕 */}
      <div
        style={{
          position: 'absolute',
          width: 980,
          height: 980,
          borderRadius: '50%',
          background: [
            'repeating-conic-gradient(from 0deg, rgba(246,196,83,0.16) 0deg 12deg, transparent 12deg 24deg)',
            'radial-gradient(circle, rgba(246,196,83,0.38) 0%, rgba(228,87,46,0.12) 45%, transparent 70%)',
          ].join(', '),
          transform: `rotate(${ring}deg) scale(${0.9 + 0.1 * backdropIn})`,
          opacity: 0.9,
          maskImage: 'radial-gradient(circle, black 35%, transparent 72%)',
          WebkitMaskImage: 'radial-gradient(circle, black 35%, transparent 72%)',
        }}
      />

      <div
        style={{
          position: 'relative',
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          gap: 26,
          // 片尾时手机已经退场，内容整体略上移，把下方留给小狐狸
          transform: 'translateY(-46px)',
        }}
      >
        <div
          style={{
            transform: `scale(${logo}) rotate(${(1 - logo) * -12}deg)`,
            filter: 'drop-shadow(0 24px 40px rgba(196,63,22,0.28))',
          }}
        >
          <BrandMark size={148} />
        </div>

        <div
          style={{
            fontSize: 112,
            fontWeight: 900,
            letterSpacing: -3,
            color: C.ink,
            lineHeight: 1,
            opacity: Math.min(1, titleIn * 1.4),
            transform: `translateY(${(1 - titleIn) * 36}px) scale(${0.9 + 0.1 * titleIn})`,
          }}
        >
          {title}
        </div>

        <div
          style={{
            fontSize: 42,
            fontWeight: 700,
            color: C.accentDeep,
            opacity: Math.min(1, tagIn),
            transform: `translateY(${(1 - tagIn) * 26}px)`,
          }}
        >
          {tagline}
        </div>

        <div style={{display: 'flex', gap: 18, marginTop: 18}}>
          {features.map((feature, i) => {
            const chip = spring({frame: local - 28 - i * 6, fps, config: {damping: 14, stiffness: 170}});
            return (
              <div
                key={feature}
                style={{
                  padding: '16px 34px',
                  borderRadius: 999,
                  background: 'rgba(255,252,245,0.95)',
                  border: `2px solid ${C.accentSoft}`,
                  boxShadow: '0 16px 30px rgba(120,84,40,0.14)',
                  fontSize: 32,
                  fontWeight: 800,
                  color: C.ink,
                  opacity: Math.min(1, chip * 1.3),
                  transform: `translateY(${(1 - chip) * 24}px) scale(${0.85 + 0.15 * chip})`,
                }}
              >
                {feature}
              </div>
            );
          })}
        </div>

        <div
          style={{
            marginTop: 26,
            fontSize: 26,
            fontWeight: 600,
            letterSpacing: 0.5,
            color: C.inkFaint,
            opacity: Math.min(1, footIn),
            transform: `translateY(${(1 - footIn) * 16}px)`,
          }}
        >
          {footnote}
        </div>
      </div>
    </div>
  );
};
