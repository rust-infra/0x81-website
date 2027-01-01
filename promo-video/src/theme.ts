/**
 * 竖版演示视频的版式常量。
 * 画布 1080 × 1350（4:5，X / 小红书竖屏信息流比例）。
 */
export const WIDTH = 1080;
export const HEIGHT = 1350;
export const FPS = 60;

/** 配色：跟随 InkSpeak 的暖米色 + 珊瑚橙 */
export const C = {
  paper: '#FBF4E8',
  paperDeep: '#F6E7D2',
  cream: '#FFF9EF',
  ink: '#211B16',
  inkSoft: '#6B6259',
  inkFaint: '#9A9086',
  accent: '#E4572E',
  accentDeep: '#C43F16',
  accentSoft: '#F9C7B4',
  accentPale: '#FCE3D8',
  amber: '#F6C453',
  amberPale: '#FCEBC0',
  green: '#7FAE8C',
  greenPale: '#DDEEDF',
  blue: '#7FA8D9',
  bluePale: '#DCE8F7',
  phoneBody: '#1B1B1F',
  phoneEdge: '#3A3A42',
  codeBg: '#F1ECE2',
  white: '#FFFFFF',
} as const;

/** 纸面上的细颗粒 / 渐变（纯 CSS，避免额外资产） */
export const paperBackground = [
  `radial-gradient(1200px 760px at 12% -8%, rgba(246, 196, 83, 0.34), transparent 62%)`,
  `radial-gradient(900px 640px at 108% 108%, rgba(228, 87, 46, 0.18), transparent 58%)`,
  `linear-gradient(180deg, ${C.paper} 0%, ${C.paperDeep} 100%)`,
].join(', ');

export const fontStack =
  '"SF Pro Display", "PingFang SC", "Hiragino Sans GB", "Noto Sans SC", Inter, system-ui, sans-serif';

export const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));

/** 0→1 的缓出三次曲线 */
export const easeOutCubic = (x: number) => 1 - Math.pow(1 - clamp(x, 0, 1), 3);

/** 0→1 的缓入缓出 */
export const easeInOutCubic = (x: number) => {
  const t = clamp(x, 0, 1);
  return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
};
