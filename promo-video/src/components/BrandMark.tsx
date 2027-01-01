import React from 'react';
import {C} from '../theme';

/** InkSpeak 品牌图标：珊瑚色圆角块 + 白色麦克风 */
export const BrandMark: React.FC<{size?: number; glow?: boolean}> = ({size = 44, glow = true}) => (
  <div
    style={{
      width: size,
      height: size,
      borderRadius: size * 0.3,
      background: `linear-gradient(145deg, #F0764E 0%, ${C.accent} 55%, ${C.accentDeep} 100%)`,
      boxShadow: glow
        ? `0 ${size * 0.16}px ${size * 0.4}px rgba(228,87,46,0.35), inset 0 1px 0 rgba(255,255,255,0.35)`
        : 'none',
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      flexShrink: 0,
    }}
  >
    <svg width={size * 0.56} height={size * 0.56} viewBox="0 0 24 24" fill="none">
      <rect x="9" y="2.5" width="6" height="11" rx="3" fill="#fff" />
      <path d="M5.6 11.2a6.4 6.4 0 0 0 12.8 0" stroke="#fff" strokeWidth="2.1" strokeLinecap="round" />
      <path d="M12 17.6v3.4" stroke="#fff" strokeWidth="2.1" strokeLinecap="round" />
      <path d="M8.6 21h6.8" stroke="#fff" strokeWidth="2.1" strokeLinecap="round" />
    </svg>
  </div>
);
