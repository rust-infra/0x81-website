import 'package:flutter/foundation.dart';

import 'storage.dart';
import 'translations.dart';

const String _langKey = 'app_language';

String _currentLanguage = 'zh-CN';

String get currentLanguageCode => _currentLanguage;

String tr(String key, [Map<String, Object?>? params]) =>
    translateKey(_currentLanguage, key, params);

class LocaleController extends ChangeNotifier {
  AppLanguage _language = AppLanguage.zhCN;

  AppLanguage get language => _language;
  String get code => _language.code;

  Future<void> load() async {
    final saved = await AppStorage.getString(_langKey);
    _language = AppLanguageCode.fromCode(saved);
    _currentLanguage = _language.code;
    notifyListeners();
  }

  Future<void> setLanguage(AppLanguage next) async {
    if (_language == next) return;
    _language = next;
    _currentLanguage = next.code;
    await AppStorage.setString(_langKey, next.code);
    notifyListeners();
  }

  Future<void> setLanguageCode(String code) =>
      setLanguage(AppLanguageCode.fromCode(code));
}
