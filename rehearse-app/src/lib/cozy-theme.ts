import type { ThemeName } from './theme';

/**
 * Cozy Diorama 暖色主题 token。
 *
 * 首页（演练 Tab）、底部 Tab 栏以及全部更新后的页面共用这一套 token；
 * `theme.ts` 的 THEMES 与之对齐，保证尚未单独改版的共享组件也拿到同一套暖色。
 * 深色主题沿用同一套结构，只替换为暖暗色。
 */
export interface CozyPalette {
  isDark: boolean;
  paper: string;
  card: string;
  cardBorder: string;
  ink: string;
  inkSoft: string;
  inkMuted: string;
  line: string;
  perforation: string;
  shadow: string;
  shadowOpacity: number;
  glassBg: string;
  glassBorder: string;
  chipBg: string;
  cardAlt: string;
  accent: string;
  accentDeep: string;
  accentSoft: string;
  highlightSoft: string;
  brandBg: string;
  brandFg: string;
  ctaBg: string;
  ctaText: string;
  mode1Bg: string;
  mode2Bg: string;
  mode3Bg: string;
  tileBorder: string;
  amber: string;
  amberDeep: string;
  amberSoft: string;
  sky: string;
  skyDeep: string;
  skySoft: string;
  sage: string;
  sageDeep: string;
  sageSoft: string;
  violet: string;
  violetDeep: string;
  violetSoft: string;
  journalTints: ReadonlyArray<{ bg: string; stamp: string }>;
  noticeBg: string;
  noticeBorder: string;
  tabBg: string;
  tabBorder: string;
  tabActiveBg: string;
  tabActiveFg: string;
  tabInactive: string;
  tabShadowOpacity: number;
  glowPeach: string;
  glowSky: string;
  artFallback: string;
}

const LIGHT: CozyPalette = {
  isDark: false,
  paper: '#F7F3EA',
  card: '#FFFDF8',
  cardBorder: 'rgba(122,91,55,0.10)',
  ink: '#1F1B17',
  inkSoft: '#5F574D',
  inkMuted: '#7C7163',
  line: '#ECE4D7',
  perforation: 'rgba(155,128,96,0.36)',
  shadow: '#5C3C1C',
  shadowOpacity: 0.14,
  glassBg: 'rgba(255,253,248,0.88)',
  glassBorder: 'rgba(255,255,255,0.72)',
  chipBg: '#F6F0E5',
  cardAlt: '#FBF8F2',
  accent: '#D9573F',
  accentDeep: '#BE452F',
  accentSoft: '#FBE7DC',
  highlightSoft: '#F9E2D6',
  brandBg: '#D9573F',
  brandFg: '#FFF6E9',
  ctaBg: '#1D1B19',
  ctaText: '#FFF9EF',
  mode1Bg: '#FFF5EC',
  mode2Bg: '#F1F8FD',
  mode3Bg: '#F7F3FD',
  tileBorder: 'rgba(122,91,55,0.10)',
  amber: '#E29A42',
  amberDeep: '#A86A1F',
  amberSoft: '#FAEFDB',
  sky: '#6FA9D6',
  skyDeep: '#3F79A8',
  skySoft: '#E7F2FB',
  sage: '#7FA88B',
  sageDeep: '#4F7459',
  sageSoft: '#E9F1E5',
  violet: '#9A8BCB',
  violetDeep: '#6C5BA6',
  violetSoft: '#EFEBFA',
  journalTints: [
    { bg: '#FFEFE2', stamp: '#BE452F' },
    { bg: '#EAF4FC', stamp: '#3F79A8' },
    { bg: '#EAF2E6', stamp: '#4F7459' },
    { bg: '#F1ECFA', stamp: '#6C5BA6' },
  ],
  noticeBg: '#FAEFDB',
  noticeBorder: 'rgba(226,154,66,0.35)',
  tabBg: 'rgba(255,253,248,0.97)',
  tabBorder: 'rgba(122,91,55,0.13)',
  tabActiveBg: '#1D1B19',
  tabActiveFg: '#FFF9EF',
  tabInactive: '#7C7163',
  tabShadowOpacity: 0.16,
  glowPeach: '#FFD6A6',
  glowSky: '#C0E1F7',
  artFallback: '#F4DDBC',
};

const DARK: CozyPalette = {
  isDark: true,
  paper: '#171411',
  card: '#231F1A',
  cardBorder: 'rgba(255,244,230,0.09)',
  ink: '#F2EADD',
  inkSoft: '#C4B8A7',
  inkMuted: '#9D907E',
  line: '#3A332A',
  perforation: 'rgba(210,190,160,0.25)',
  shadow: '#000000',
  shadowOpacity: 0.35,
  glassBg: 'rgba(35,31,26,0.86)',
  glassBorder: 'rgba(255,244,230,0.10)',
  chipBg: 'rgba(255,244,230,0.07)',
  cardAlt: 'rgba(255,244,230,0.05)',
  accent: '#EE7A61',
  accentDeep: '#F39A84',
  accentSoft: 'rgba(238,122,97,0.18)',
  highlightSoft: 'rgba(238,122,97,0.20)',
  brandBg: '#D9573F',
  brandFg: '#FFF6E9',
  ctaBg: '#F2EADD',
  ctaText: '#1B1713',
  mode1Bg: '#2B2119',
  mode2Bg: '#1E2830',
  mode3Bg: '#252134',
  tileBorder: 'rgba(255,244,230,0.08)',
  amber: '#EAB05F',
  amberDeep: '#F0BF7D',
  amberSoft: 'rgba(234,176,95,0.16)',
  sky: '#8ABCE5',
  skyDeep: '#A5D0F0',
  skySoft: 'rgba(138,188,229,0.15)',
  sage: '#93BCA0',
  sageDeep: '#A8CEB3',
  sageSoft: 'rgba(147,188,160,0.15)',
  violet: '#B4A6E0',
  violetDeep: '#C5BAEB',
  violetSoft: 'rgba(180,166,224,0.16)',
  journalTints: [
    { bg: '#33241B', stamp: '#F39A84' },
    { bg: '#1C2A34', stamp: '#A5D0F0' },
    { bg: '#202B22', stamp: '#A8CEB3' },
    { bg: '#282338', stamp: '#C5BAEB' },
  ],
  noticeBg: 'rgba(234,176,95,0.12)',
  noticeBorder: 'rgba(234,176,95,0.28)',
  tabBg: 'rgba(35,31,26,0.97)',
  tabBorder: 'rgba(255,244,230,0.10)',
  tabActiveBg: '#F2EADD',
  tabActiveFg: '#1B1713',
  tabInactive: '#9D907E',
  tabShadowOpacity: 0.4,
  glowPeach: '#4A321F',
  glowSky: '#1E2D3B',
  artFallback: '#3A2A1B',
};

export function getHomeColors(themeName: ThemeName): CozyPalette {
  return themeName === 'dark' ? DARK : LIGHT;
}
