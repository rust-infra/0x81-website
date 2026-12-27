import 'package:flutter/widgets.dart';
import 'package:provider/provider.dart';

import 'api.dart';
import 'controllers.dart';
import 'i18n.dart';
import 'theme.dart';

extension InkBuildContext on BuildContext {
  InkColors get ink => watch<ThemeController>().colors;

  /// Read-only ink colors for event handlers / async callbacks where
  /// `watch<T>()` would throw (provider disallows listening outside build).
  InkColors get inkRead => read<ThemeController>().colors;
  InkTheme get inkTheme => watch<ThemeController>().theme;
  ThemeController get themeController => read<ThemeController>();
  LocaleController get localeController => read<LocaleController>();
  AuthController get authController => read<AuthController>();
  SpeechController get speechController => read<SpeechController>();
  InkApi get api => read<InkApi>();
  String get langCode => watch<LocaleController>().code;
  String get language => langCode;
}
