import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

import 'page_transitions.dart';

/// Focus Walk Cozy Diorama design tokens, ported from
/// `rehearse-app/src/lib/cozy-theme.ts` (light / dark share one structure).
enum AppThemeName { light, dark }

class CozyTint {
  const CozyTint({required this.bg, required this.stamp});

  final Color bg;
  final Color stamp;
}

class InkColors {
  const InkColors({
    required this.isDark,
    required this.paper,
    required this.card,
    required this.cardBorder,
    required this.ink,
    required this.inkLight,
    required this.inkMuted,
    required this.line,
    required this.accent,
    required this.accentDeep,
    required this.accentLight,
    required this.accentSoft,
    required this.highlightSoft,
    required this.amber,
    required this.amberDeep,
    required this.amberSoft,
    required this.sky,
    required this.skyDeep,
    required this.skySoft,
    required this.sage,
    required this.sageDeep,
    required this.sageSoft,
    required this.violet,
    required this.violetDeep,
    required this.violetSoft,
    required this.border,
    required this.divider,
    required this.navBg,
    required this.navText,
    required this.studyBg,
    required this.studyCard,
    required this.studyText,
    required this.studyMuted,
    required this.progressBar,
    required this.tagBg,
    required this.tagText,
    required this.buttonBg,
    required this.buttonText,
    required this.ctaBg,
    required this.ctaText,
    required this.brandBg,
    required this.brandFg,
    required this.hoverBg,
    required this.inputBg,
    required this.chipBg,
    required this.cardAlt,
    required this.glassBg,
    required this.glassBorder,
    required this.noticeBg,
    required this.noticeBorder,
    required this.tabBg,
    required this.tabBorder,
    required this.tabActiveBg,
    required this.tabActiveFg,
    required this.tabInactive,
    required this.shadow,
    required this.shadowOpacity,
    required this.tabShadowOpacity,
    required this.glowPeach,
    required this.glowSky,
    required this.artFallback,
    required this.mode1Bg,
    required this.mode2Bg,
    required this.mode3Bg,
    required this.journalTints,
  });

  final bool isDark;
  final Color paper;
  final Color card;
  final Color cardBorder;
  final Color ink;
  final Color inkLight;
  final Color inkMuted;
  final Color line;
  final Color accent;
  final Color accentDeep;
  final Color accentLight;
  final Color accentSoft;
  final Color highlightSoft;
  final Color amber;
  final Color amberDeep;
  final Color amberSoft;
  final Color sky;
  final Color skyDeep;
  final Color skySoft;
  final Color sage;
  final Color sageDeep;
  final Color sageSoft;
  final Color violet;
  final Color violetDeep;
  final Color violetSoft;
  final Color border;
  final Color divider;
  final Color navBg;
  final Color navText;
  final Color studyBg;
  final Color studyCard;
  final Color studyText;
  final Color studyMuted;
  final Color progressBar;
  final Color tagBg;
  final Color tagText;
  final Color buttonBg;
  final Color buttonText;
  final Color ctaBg;
  final Color ctaText;
  final Color brandBg;
  final Color brandFg;
  final Color hoverBg;
  final Color inputBg;
  final Color chipBg;
  final Color cardAlt;
  final Color glassBg;
  final Color glassBorder;
  final Color noticeBg;
  final Color noticeBorder;
  final Color tabBg;
  final Color tabBorder;
  final Color tabActiveBg;
  final Color tabActiveFg;
  final Color tabInactive;
  final Color shadow;
  final double shadowOpacity;
  final double tabShadowOpacity;
  final Color glowPeach;
  final Color glowSky;
  final Color artFallback;
  final Color mode1Bg;
  final Color mode2Bg;
  final Color mode3Bg;
  final List<CozyTint> journalTints;

  Color get inkSoft => inkLight;
  Color get perforation => inkMuted.withOpacity(isDark ? 0.25 : 0.36);
  Color get tileBorder => cardBorder;
}

class InkTheme {
  const InkTheme({
    required this.name,
    required this.labelKey,
    required this.descKey,
    required this.preview,
    required this.colors,
  });

  final AppThemeName name;
  final String labelKey;
  final String descKey;
  final Color preview;
  final InkColors colors;
}

const _light = InkColors(
  isDark: false,
  paper: Color(0xFFF7F3EA),
  card: Color(0xFFFFFDF8),
  cardBorder: Color(0x1A7A5B37),
  ink: Color(0xFF1F1B17),
  inkLight: Color(0xFF5F574D),
  inkMuted: Color(0xFF7C7163),
  line: Color(0xFFECE4D7),
  accent: Color(0xFFD9573F),
  accentDeep: Color(0xFFBE452F),
  accentLight: Color(0xFFFBE7DC),
  accentSoft: Color(0xFFFBE7DC),
  highlightSoft: Color(0xFFF9E2D6),
  amber: Color(0xFFE29A42),
  amberDeep: Color(0xFFA86A1F),
  amberSoft: Color(0xFFFAEFDB),
  sky: Color(0xFF6FA9D6),
  skyDeep: Color(0xFF3F79A8),
  skySoft: Color(0xFFE7F2FB),
  sage: Color(0xFF7FA88B),
  sageDeep: Color(0xFF4F7459),
  sageSoft: Color(0xFFE9F1E5),
  violet: Color(0xFF9A8BCB),
  violetDeep: Color(0xFF6C5BA6),
  violetSoft: Color(0xFFEFEBFA),
  border: Color(0xFFECE4D7),
  divider: Color(0xFFECE4D7),
  navBg: Color(0xF7FFFDF8),
  navText: Color(0xFF7C7163),
  studyBg: Color(0xFFF7F3EA),
  studyCard: Color(0xFFFFFDF8),
  studyText: Color(0xFF1F1B17),
  studyMuted: Color(0xFF7C7163),
  progressBar: Color(0xFFD9573F),
  tagBg: Color(0xFFF6F0E5),
  tagText: Color(0xFF5F574D),
  buttonBg: Color(0xFF1D1B19),
  buttonText: Color(0xFFFFF9EF),
  ctaBg: Color(0xFF1D1B19),
  ctaText: Color(0xFFFFF9EF),
  brandBg: Color(0xFFD9573F),
  brandFg: Color(0xFFFFF6E9),
  hoverBg: Color(0xFFF6F0E5),
  inputBg: Color(0xFFFBF8F2),
  chipBg: Color(0xFFF6F0E5),
  cardAlt: Color(0xFFFBF8F2),
  glassBg: Color(0xE0FFFDF8),
  glassBorder: Color(0xB8FFFFFF),
  noticeBg: Color(0xFFFAEFDB),
  noticeBorder: Color(0x59E29A42),
  tabBg: Color(0xF7FFFDF8),
  tabBorder: Color(0x217A5B37),
  tabActiveBg: Color(0xFF1D1B19),
  tabActiveFg: Color(0xFFFFF9EF),
  tabInactive: Color(0xFF7C7163),
  shadow: Color(0xFF5C3C1C),
  shadowOpacity: 0.14,
  tabShadowOpacity: 0.16,
  glowPeach: Color(0xFFFFD6A6),
  glowSky: Color(0xFFC0E1F7),
  artFallback: Color(0xFFF4DDBC),
  mode1Bg: Color(0xFFFFF5EC),
  mode2Bg: Color(0xFFF1F8FD),
  mode3Bg: Color(0xFFF7F3FD),
  journalTints: [
    CozyTint(bg: Color(0xFFFFEFE2), stamp: Color(0xFFBE452F)),
    CozyTint(bg: Color(0xFFEAF4FC), stamp: Color(0xFF3F79A8)),
    CozyTint(bg: Color(0xFFEAF2E6), stamp: Color(0xFF4F7459)),
    CozyTint(bg: Color(0xFFF1ECFA), stamp: Color(0xFF6C5BA6)),
  ],
);

const _dark = InkColors(
  isDark: true,
  paper: Color(0xFF171411),
  card: Color(0xFF231F1A),
  cardBorder: Color(0x17FFF4E6),
  ink: Color(0xFFF2EADD),
  inkLight: Color(0xFFC4B8A7),
  inkMuted: Color(0xFF9D907E),
  line: Color(0xFF3A332A),
  accent: Color(0xFFEE7A61),
  accentDeep: Color(0xFFF39A84),
  accentLight: Color(0x2EEE7A61),
  accentSoft: Color(0x2EEE7A61),
  highlightSoft: Color(0x33EE7A61),
  amber: Color(0xFFEAB05F),
  amberDeep: Color(0xFFF0BF7D),
  amberSoft: Color(0x29EAB05F),
  sky: Color(0xFF8ABCE5),
  skyDeep: Color(0xFFA5D0F0),
  skySoft: Color(0x268ABCE5),
  sage: Color(0xFF93BCA0),
  sageDeep: Color(0xFFA8CEB3),
  sageSoft: Color(0x2693BCA0),
  violet: Color(0xFFB4A6E0),
  violetDeep: Color(0xFFC5BAEB),
  violetSoft: Color(0x29B4A6E0),
  border: Color(0xFF3A332A),
  divider: Color(0xFF3A332A),
  navBg: Color(0xF7231F1A),
  navText: Color(0xFF9D907E),
  studyBg: Color(0xFF171411),
  studyCard: Color(0xFF231F1A),
  studyText: Color(0xFFF2EADD),
  studyMuted: Color(0xFF9D907E),
  progressBar: Color(0xFFEE7A61),
  tagBg: Color(0x12FFF4E6),
  tagText: Color(0xFFC4B8A7),
  buttonBg: Color(0xFFF2EADD),
  buttonText: Color(0xFF1B1713),
  ctaBg: Color(0xFFF2EADD),
  ctaText: Color(0xFF1B1713),
  brandBg: Color(0xFFD9573F),
  brandFg: Color(0xFFFFF6E9),
  hoverBg: Color(0x0DFFF4E6),
  inputBg: Color(0x0DFFF4E6),
  chipBg: Color(0x12FFF4E6),
  cardAlt: Color(0x0DFFF4E6),
  glassBg: Color(0xDB231F1A),
  glassBorder: Color(0x1AFFF4E6),
  noticeBg: Color(0x1FEAB05F),
  noticeBorder: Color(0x47EAB05F),
  tabBg: Color(0xF7231F1A),
  tabBorder: Color(0x1AFFF4E6),
  tabActiveBg: Color(0xFFF2EADD),
  tabActiveFg: Color(0xFF1B1713),
  tabInactive: Color(0xFF9D907E),
  shadow: Color(0xFF000000),
  shadowOpacity: 0.35,
  tabShadowOpacity: 0.4,
  glowPeach: Color(0xFF4A321F),
  glowSky: Color(0xFF1E2D3B),
  artFallback: Color(0xFF3A2A1B),
  mode1Bg: Color(0xFF2B2119),
  mode2Bg: Color(0xFF1E2830),
  mode3Bg: Color(0xFF252134),
  journalTints: [
    CozyTint(bg: Color(0xFF33241B), stamp: Color(0xFFF39A84)),
    CozyTint(bg: Color(0xFF1C2A34), stamp: Color(0xFFA5D0F0)),
    CozyTint(bg: Color(0xFF202B22), stamp: Color(0xFFA8CEB3)),
    CozyTint(bg: Color(0xFF282338), stamp: Color(0xFFC5BAEB)),
  ],
);

const inkThemes = <InkTheme>[
  InkTheme(
    name: AppThemeName.light,
    labelKey: 'themeLight',
    descKey: 'themeLightDesc',
    preview: Color(0xFFF7F3EA),
    colors: _light,
  ),
  InkTheme(
    name: AppThemeName.dark,
    labelKey: 'themeDark',
    descKey: 'themeDarkDesc',
    preview: Color(0xFF171411),
    colors: _dark,
  ),
];

InkTheme themeByName(AppThemeName name) => inkThemes
    .firstWhere((theme) => theme.name == name, orElse: () => inkThemes.first);

/// Migrates old four-ink theme names (and rehearse light/dark names) to the
/// Cozy Diorama light/dark pair.
AppThemeName themeNameFrom(String? value) {
  switch (value) {
    case 'dark':
    case 'shenyemo':
      return AppThemeName.dark;
    case 'light':
    case 'xuanzhi':
    case 'dailan':
    case 'fense':
    default:
      return AppThemeName.light;
  }
}

/// Cozy Diorama uses rounded system sans headings, not serif.
TextStyle serifText({
  double? fontSize,
  FontWeight? fontWeight,
  Color? color,
  double? height,
  double? letterSpacing,
}) =>
    TextStyle(
      fontSize: fontSize,
      fontWeight: fontWeight ?? FontWeight.w800,
      color: color,
      height: height,
      letterSpacing: letterSpacing ?? -0.1,
    );

ThemeData buildInkTheme(InkColors c) {
  final brightness = c.isDark ? Brightness.dark : Brightness.light;
  final scheme = ColorScheme(
    brightness: brightness,
    primary: c.accent,
    onPrimary: Colors.white,
    secondary: c.amber,
    onSecondary: c.ink,
    tertiary: c.sky,
    onTertiary: c.ink,
    error: c.accentDeep,
    onError: Colors.white,
    surface: c.paper,
    onSurface: c.ink,
  );
  final baseText = Typography.material2021(platform: defaultTargetPlatform)
      .black
      .apply(bodyColor: c.ink, displayColor: c.ink);
  return ThemeData(
    useMaterial3: true,
    brightness: brightness,
    colorScheme: scheme,
    scaffoldBackgroundColor: c.paper,
    canvasColor: c.paper,
    cardColor: c.card,
    dividerColor: c.divider,
    splashFactory: InkSparkle.splashFactory,
    pageTransitionsTheme: const PageTransitionsTheme(
      builders: {
        TargetPlatform.android: CozyPageTransitionsBuilder(),
        TargetPlatform.iOS: CozyCupertinoPageTransitionsBuilder(),
        TargetPlatform.macOS: CozyCupertinoPageTransitionsBuilder(),
        TargetPlatform.windows: CozyPageTransitionsBuilder(),
        TargetPlatform.linux: CozyPageTransitionsBuilder(),
        TargetPlatform.fuchsia: CozyPageTransitionsBuilder(),
      },
    ),
    textTheme: baseText.copyWith(
      displayLarge:
          baseText.displayLarge?.copyWith(fontWeight: FontWeight.w800),
      displayMedium:
          baseText.displayMedium?.copyWith(fontWeight: FontWeight.w800),
      displaySmall:
          baseText.displaySmall?.copyWith(fontWeight: FontWeight.w800),
      headlineLarge:
          baseText.headlineLarge?.copyWith(fontWeight: FontWeight.w800),
      headlineMedium:
          baseText.headlineMedium?.copyWith(fontWeight: FontWeight.w800),
      headlineSmall:
          baseText.headlineSmall?.copyWith(fontWeight: FontWeight.w800),
      titleLarge: baseText.titleLarge?.copyWith(fontWeight: FontWeight.w800),
      titleMedium: baseText.titleMedium?.copyWith(fontWeight: FontWeight.w700),
      titleSmall: baseText.titleSmall?.copyWith(fontWeight: FontWeight.w700),
      labelLarge: baseText.labelLarge?.copyWith(fontWeight: FontWeight.w700),
    ),
    appBarTheme: AppBarTheme(
      backgroundColor: c.paper,
      foregroundColor: c.ink,
      elevation: 0,
      scrolledUnderElevation: 0,
      centerTitle: false,
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: c.cardAlt,
      hintStyle: TextStyle(color: c.inkMuted, fontWeight: FontWeight.w500),
      contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
      border: OutlineInputBorder(
        borderRadius: BorderRadius.circular(16),
        borderSide: BorderSide(color: c.cardBorder),
      ),
      enabledBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(16),
        borderSide: BorderSide(color: c.cardBorder),
      ),
      focusedBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(16),
        borderSide: BorderSide(color: c.accent, width: 1.5),
      ),
    ),
    snackBarTheme: SnackBarThemeData(
      backgroundColor: c.ctaBg,
      contentTextStyle:
          TextStyle(color: c.ctaText, fontWeight: FontWeight.w600),
      behavior: SnackBarBehavior.floating,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(28)),
      ),
    ),
    dialogTheme: DialogTheme(
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(24)),
    ),
    dividerTheme: DividerThemeData(color: c.line, thickness: 1),
    switchTheme: SwitchThemeData(
      thumbColor: WidgetStateProperty.resolveWith(
        (states) =>
            states.contains(WidgetState.selected) ? Colors.white : c.inkMuted,
      ),
      trackColor: WidgetStateProperty.resolveWith(
        (states) => states.contains(WidgetState.selected) ? c.accent : c.border,
      ),
    ),
  );
}
