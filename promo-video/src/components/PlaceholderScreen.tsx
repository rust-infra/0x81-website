import React from 'react';
import {AbsoluteFill} from 'remotion';
import {C} from '../theme';

/**
 * 手机内的占位屏：没有录屏素材时按进度模拟几个「记账」步骤，
 * 保证模板零素材也能渲染出片。
 */
export const PlaceholderScreen: React.FC<{progress: number}> = ({progress}) => {
  const pct = Math.min(1, Math.max(0, progress));
  const rows = [
    {label: 'Trip', value: 'Kyoto Trip', at: 0},
    {label: 'Today', value: 'JP¥4,200', at: 0.22},
    {label: 'Scan receipt', value: 'Recognized', at: 0.5},
    {label: 'AI log', value: 'Generated', at: 0.75},
  ];

  // 用进度连续插值每行入场，避免离散切换显得生硬
  const rowReveal = (at: number) => Math.min(1, Math.max(0, (pct - at) / 0.12));

  return (
    <AbsoluteFill
      style={{
        background: C.paper,
        display: 'flex',
        flexDirection: 'column',
        padding: '6% 7%',
        gap: '2.5%',
        fontFamily: '"SF Pro Display", "PingFang SC", system-ui, sans-serif',
      }}
    >
      <div style={{display: 'flex', justifyContent: 'space-between', color: C.inkSoft, fontSize: 20}}>
        <span>9:41</span>
        <span>5G · 100%</span>
      </div>
      <div style={{marginTop: '3%'}}>
        <div style={{color: C.inkSoft, fontSize: 18, letterSpacing: 1}}>Day 3 of 5</div>
        <div style={{color: C.ink, fontSize: 40, fontWeight: 800, marginTop: 4}}>Kyoto Trip</div>
        <div style={{color: C.inkSoft, fontSize: 18, marginTop: 4}}>3 people · settle in JPY</div>
      </div>

      <div
        style={{
          marginTop: '4%',
          borderRadius: 26,
          background: C.white,
          boxShadow: '0 10px 30px rgba(33,27,22,0.08)',
          padding: '5%',
          display: 'flex',
          flexDirection: 'column',
          gap: 14,
        }}
      >
        {rows.map((row) => {
          const r = rowReveal(row.at);
          const done = r > 0.02;
          return (
            <div
              key={row.label}
              style={{
                display: 'flex',
                justifyContent: 'space-between',
                alignItems: 'center',
                borderRadius: 16,
                padding: '12px 14px',
                background: done ? '#F6F1E6' : 'transparent',
                border: `1.5px solid ${done ? 'transparent' : '#E6DFD2'}`,
                color: done ? C.ink : C.inkSoft,
                fontSize: 21,
                fontWeight: done ? 700 : 500,
                opacity: done ? 0.25 + 0.75 * r : 0.35,
                transform: `translateY(${(1 - r) * 6}px)`,
              }}
            >
              <span>{row.label}</span>
              <span style={{color: done ? C.accent : C.inkSoft, fontWeight: 800}}>{row.value}</span>
            </div>
          );
        })}
      </div>

      <div
        style={{
          marginTop: 'auto',
          display: 'flex',
          gap: 12,
          alignItems: 'center',
          background: C.codeBg,
          borderRadius: 999,
          padding: '14px 18px',
          color: C.inkSoft,
          fontSize: 20,
        }}
      >
        <span
          style={{
            width: 24,
            height: 24,
            borderRadius: 999,
            background: `conic-gradient(${C.accent} ${pct * 360}deg, #E6DFD2 0deg)`,
            flexShrink: 0,
          }}
        />
        Say something to Musubi…
      </div>
    </AbsoluteFill>
  );
};
