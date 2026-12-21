// 主题配置。
//
// 只保留 light / dark 两套，不跟系统主题、不做多套皮肤。

export type ThemeName = 'light' | 'dark';

export interface ThemeColors {
  paper: string;
  paperGradient: string;
  card: string;
  ink: string;
  inkLight: string;
  inkMuted: string;
  accent: string;
  accentLight: string;
  border: string;
  navBg: string;
  navText: string;
  studyBg: string;
  studyCard: string;
  studyText: string;
  studyMuted: string;
  progressBar: string;
  tagBg: string;
  tagText: string;
  buttonBg: string;
  buttonText: string;
  divider: string;
  hoverBg: string;
  inputBg: string;
}

export interface Theme {
  name: ThemeName;
  label: string;
  description: string;
  preview: string;
  colors: ThemeColors;
}

// 2026-12-20：全 App 统一为 Cozy Diorama 暖色主题。
// 色值直接对齐 `src/lib/cozy-theme.ts` 的 LIGHT / DARK token（暖纸、纸卡、朱砂、
// 琥珀、天蓝、鼠尾草、雾紫），浅深同源。首页仍从 cozy-theme 取更细的语义色，
// 这里保证其余页面 / 共享组件拿到的是同一套暖色，而不是旧版冷蓝灰。
export const THEMES: Theme[] = [
  {
    name: 'light',
    label: '浅色',
    description: '暖纸与朱砂，适合白天',
    preview: '#F7F3EA',
    colors: {
      paper: '#F7F3EA',
      paperGradient: '#F7F3EA',
      card: '#FFFDF8',
      ink: '#1F1B17',
      inkLight: '#5F574D',
      inkMuted: '#7C7163',
      accent: '#D9573F',
      accentLight: '#FBE7DC',
      border: '#ECE4D7',
      navBg: '#FFFDF8',
      navText: '#5F574D',
      studyBg: '#F7F3EA',
      studyCard: '#FFFDF8',
      studyText: '#1F1B17',
      studyMuted: '#7C7163',
      progressBar: '#D9573F',
      tagBg: '#F6F0E5',
      tagText: '#5F574D',
      buttonBg: '#1D1B19',
      buttonText: '#FFF9EF',
      divider: '#ECE4D7',
      hoverBg: '#F6F0E5',
      inputBg: '#FBF8F2',
    },
  },
  {
    name: 'dark',
    label: '深色',
    description: '暖暗纸色，夜间护眼',
    preview: '#171411',
    colors: {
      paper: '#171411',
      paperGradient: '#171411',
      card: '#231F1A',
      ink: '#F2EADD',
      inkLight: '#C4B8A7',
      inkMuted: '#9D907E',
      accent: '#EE7A61',
      accentLight: 'rgba(238,122,97,0.18)',
      border: '#3A332A',
      navBg: '#231F1A',
      navText: '#C4B8A7',
      studyBg: '#171411',
      studyCard: '#231F1A',
      studyText: '#F2EADD',
      studyMuted: '#9D907E',
      progressBar: '#EE7A61',
      tagBg: 'rgba(255,244,230,0.07)',
      tagText: '#C4B8A7',
      buttonBg: '#F2EADD',
      buttonText: '#1B1713',
      divider: '#3A332A',
      hoverBg: 'rgba(255,244,230,0.05)',
      inputBg: 'rgba(255,244,230,0.05)',
    },
  },
];

/**
 * 把旧版本存下来的主题名映射到新名字。
 *
 * 老版本有 4 套（`xuanzhi` / `shenyemo` / `dailan` / `fense`）。用户本地
 * `app_theme` 里可能还存着这些值；直接丢弃会让升级后主题「跳回默认」，
 * 所以按明暗归类迁移，而不是当成非法值。
 */
export function migrateThemeName(saved: string | null | undefined): ThemeName | null {
  switch (saved) {
    case 'light':
    case 'dark':
      return saved;
    case 'xuanzhi':
    case 'dailan':
    case 'fense':
      return 'light';
    case 'shenyemo':
      return 'dark';
    default:
      return null;
  }
}
