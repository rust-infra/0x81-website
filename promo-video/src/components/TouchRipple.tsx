import React from 'react';
import {interpolate, useCurrentFrame, useVideoConfig} from 'remotion';
import {C} from '../theme';
import type {TimelineEvent} from '../types';

/** 单次点击涟漪：半径扩散 + 淡出，持续 42 帧 */
const RIPPLE_FRAMES = 42;

export interface MappedPoint {
  /** 合成画布坐标（px） */
  x: number;
  y: number;
}

/**
 * 把时间线里的设备坐标（pt）映射到合成画布。
 * deviceWidth/deviceHeight 是录屏原始分辨率（pt 或 px 均可，按比例缩放）。
 */
export const mapToScreen = (
  event: TimelineEvent,
  device: {width: number; height: number},
  screen: {x: number; y: number; width: number; height: number},
): MappedPoint => {
  const nx = device.width > 0 ? event.x / device.width : 0.5;
  const ny = device.height > 0 ? event.y / device.height : 0.5;
  return {
    x: screen.x + nx * screen.width,
    y: screen.y + ny * screen.height,
  };
};

export const TouchRipple: React.FC<{
  events: TimelineEvent[];
  /** 片头长度（秒）：合成时间 t 对应事件时间 t - leadIn。 */
  offsetSeconds: number;
  device: {width: number; height: number};
  screen: {x: number; y: number; width: number; height: number};
}> = ({events, offsetSeconds, device, screen}) => {
  const frame = useCurrentFrame();
  const {fps} = useVideoConfig();
  const t = frame / fps - offsetSeconds;

  const taps = events.filter((e) => e.kind === 'tap');
  const active = taps.filter((e) => t >= e.t && t < e.t + RIPPLE_FRAMES / fps);
  if (active.length === 0) return null;

  return (
    <>
      {active.map((event, i) => {
        const age = t - event.t;
        const p = interpolate(age, [0, RIPPLE_FRAMES / fps], [0, 1], {
          extrapolateLeft: 'clamp',
          extrapolateRight: 'clamp',
        });
        const pt = mapToScreen(event, device, screen);
        const r = 22 + p * 56;
        return (
          <div key={`${event.t}-${i}`} style={{position: 'absolute', left: 0, top: 0}}>
            <div
              style={{
                position: 'absolute',
                left: pt.x - r,
                top: pt.y - r,
                width: r * 2,
                height: r * 2,
                borderRadius: '50%',
                border: `4px solid ${C.accent}`,
                boxShadow: `0 0 0 3px rgba(255,255,255,0.85), 0 0 22px rgba(228,87,46,0.55)`,
                opacity: (1 - p) * 0.92,
                transform: `scale(${0.55 + 0.45 * p})`,
              }}
            />
            <div
              style={{
                position: 'absolute',
                left: pt.x - 12,
                top: pt.y - 12,
                width: 24,
                height: 24,
                borderRadius: '50%',
                background: C.white,
                border: `4px solid ${C.accent}`,
                boxShadow: '0 4px 12px rgba(196,63,22,0.4)',
                opacity: (1 - p * 0.85) * 0.98,
                transform: `scale(${0.85 + 0.15 * Math.sin(Math.min(1, p * 4) * Math.PI * 0.5)})`,
              }}
            />
          </div>
        );
      })}
    </>
  );
};
