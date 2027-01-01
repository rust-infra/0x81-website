import React from 'react';
import {interpolate, spring, useCurrentFrame, useVideoConfig} from 'remotion';
import {C, fontStack} from '../theme';
import type {Callout} from '../types';

/** 手机两侧的功能贴纸：弹簧入场 + 轻微漂浮 + 退场淡出 */
export const Callouts: React.FC<{callouts: Callout[]}> = ({callouts}) => {
  const frame = useCurrentFrame();
  const {fps} = useVideoConfig();
  const t = frame / fps;

  return (
    <>
      {callouts.map((c, i) => {
        if (t < c.start || t >= c.end) return null;
        const local = frame - Math.round(c.start * fps);
        const enter = spring({frame: local, fps, config: {damping: 14, stiffness: 190, mass: 0.7}});
        const exit = interpolate(frame, [Math.round((c.end - 0.22) * fps), Math.round(c.end * fps)], [1, 0], {
          extrapolateLeft: 'clamp',
          extrapolateRight: 'clamp',
        });
        const bob = Math.sin(frame / (fps * 1.6) + i * 1.3) * 5;
        const isLeft = c.side === 'left';
        const WIDTH = 214;
        const x = isLeft ? 18 - (1 - enter) * 60 : 1080 - 18 - WIDTH + (1 - enter) * 60;

        return (
          <div
            key={i}
            style={{
              position: 'absolute',
              left: x,
              top: c.y + bob,
              width: WIDTH,
              opacity: Math.min(1, enter * 1.4) * exit,
              transform: `scale(${0.82 + 0.18 * enter}) rotate(${(isLeft ? -1 : 1) * 2.4}deg)`,
              transformOrigin: isLeft ? '0% 50%' : '100% 50%',
              padding: '12px 16px',
              borderRadius: 20,
              background: 'rgba(255, 252, 245, 0.96)',
              border: `1.5px solid ${C.accentSoft}`,
              boxShadow: `0 16px 30px rgba(120, 84, 40, 0.18), 0 0 0 4px rgba(252, 227, 216, 0.55)`,
              fontFamily: fontStack,
              display: 'flex',
              alignItems: 'center',
              gap: 9,
              boxSizing: 'border-box',
            }}
          >
            <span
              style={{
                width: 26,
                height: 26,
                borderRadius: 999,
                background: C.accent,
                color: C.white,
                fontSize: 15,
                fontWeight: 800,
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                flexShrink: 0,
              }}
            >
              ✦
            </span>
            <span style={{fontSize: 19, fontWeight: 800, color: C.ink, lineHeight: 1.2}}>{c.text}</span>
          </div>
        );
      })}
    </>
  );
};
