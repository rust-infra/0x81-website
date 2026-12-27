import 'dart:convert';

import 'package:shared_preferences/shared_preferences.dart';

class AppStorage {
  static Future<SharedPreferences> get _prefs =>
      SharedPreferences.getInstance();

  static Future<String?> getString(String key) async =>
      (await _prefs).getString(key);

  static Future<void> setString(String key, String value) async {
    await (await _prefs).setString(key, value);
  }

  static Future<void> remove(String key) async {
    await (await _prefs).remove(key);
  }

  static Future<dynamic> getJson(String key) async {
    final raw = await getString(key);
    if (raw == null || raw.isEmpty) return null;
    try {
      return jsonDecode(raw);
    } catch (_) {
      return null;
    }
  }

  static Future<void> setJson(String key, Object? value) async {
    await setString(key, jsonEncode(value));
  }
}
