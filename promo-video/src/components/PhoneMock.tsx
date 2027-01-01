import React from 'react';
import {AbsoluteFill} from 'remotion';
import {C} from '../theme';

/** 设备屏幕比例（iPhone 竖屏约 9:19.5） */
const SCREEN_ASPECT = 9 / 19.5;
export const BEZEL = 14;

/**
 * 手机外框：金属中框、侧键、灵动岛与屏幕高光。
 * 屏幕内容通过 children 传入（录屏视频或占位屏）。
 */
export const PhoneMock: React.FC<{
  /** 手机整体高度（px） */
  height: number;
  /** 是否绘制外壳；false 时只保留屏幕裁剪 */
  showFrame?: boolean;
  children?: React.ReactNode;
}> = ({height, showFrame = true, children}) => {
  const screenWidth = Math.round(height * SCREEN_ASPECT);
  const screenHeight = height - BEZEL * 2;
  const radius = Math.round(screenWidth * 0.135);

  if (!showFrame) {
    return (
      <div
        style={{
          position: 'relative',
          width: screenWidth,
          height,
          overflow: 'hidden',
          borderRadius: 28,
          background: '#000',
        }}
      >
        {children}
      </div>
    );
  }

  const sideButton = (side: 'left' | 'right', top: number, h: number) => (
    <div
      style={{
        position: 'absolute',
        [side]: -5,
        top,
        width: 6,
        height: h,
        borderRadius: 3,
        background: `linear-gradient(180deg, ${C.phoneEdge}, #24242A)`,
        boxShadow: '0 2px 4px rgba(0,0,0,0.35)',
      }}
    />
  );

  return (
    <div
      style={{
        position: 'relative',
        height,
        width: screenWidth + BEZEL * 2,
        padding: BEZEL,
        borderRadius: radius + BEZEL + 6,
        background: `linear-gradient(150deg, #4A4A54 0%, ${C.phoneEdge} 18%, ${C.phoneBody} 45%, #0D0D10 100%)`,
        boxShadow:
          '0 70px 130px rgba(60,36,18,0.42), 0 24px 48px rgba(60,36,18,0.28), inset 0 0 0 2px rgba(255,255,255,0.12), inset 0 2px 2px rgba(255,255,255,0.22)',
        boxSizing: 'border-box',
        flexShrink: 0,
      }}
    >
      {/* 侧键 */}
      {sideButton('right', height * 0.22, height * 0.09)}
      {sideButton('left', height * 0.17, height * 0.05)}
      {sideButton('left', height * 0.245, height * 0.085)}
      {sideButton('left', height * 0.345, height * 0.085)}

      {/* 屏幕 */}
      <div
        style={{
          position: 'relative',
          width: screenWidth,
          height: screenHeight,
          borderRadius: radius,
          overflow: 'hidden',
          background: C.paper,
          transform: 'translateZ(0)',
          boxShadow: 'inset 0 0 0 1.5px rgba(0,0,0,0.55)',
        }}
      >
        {children}

        {/* 灵动岛 */}
        <div
          style={{
            position: 'absolute',
            top: 18,
            left: '50%',
            transform: 'translateX(-50%)',
            width: screenWidth * 0.29,
            height: 34,
            borderRadius: 999,
            background: '#050506',
            zIndex: 6,
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'flex-end',
            paddingRight: 12,
            boxSizing: 'border-box',
          }}
        >
          <div
            style={{
              width: 10,
              height: 10,
              borderRadius: 999,
              background: 'radial-gradient(circle at 35% 35%, #2C3550, #0B0F1C 70%)',
            }}
          />
        </div>

        {/* 屏幕高光 */}
        <AbsoluteFill
          style={{
            pointerEvents: 'none',
            background:
              'linear-gradient(118deg, rgba(255,255,255,0.18) 0%, rgba(255,255,255,0) 24%, rgba(255,255,255,0) 72%, rgba(255,255,255,0.08) 100%)',
            zIndex: 8,
          }}
        />
      </div>
    </div>
  );
};

/** 屏幕在画布坐标系里的矩形尺寸（供触控涟漪定位） */
export const phoneScreenRect = (height: number, showFrame: boolean) => {
  const screenWidth = Math.round(height * SCREEN_ASPECT);
  return showFrame
    ? {width: screenWidth, height: height - BEZEL * 2}
    : {width: screenWidth, height};
};
