import 'dart:convert';

import 'package:flutter/foundation.dart';

import 'models.dart';
import 'speech_settings.dart';
import 'storage.dart';
import 'theme.dart';

const String _themeKey = 'app_theme';
const String _tokenKey = 'inkspeak_token';
const String _userKey = 'inkspeak_user';
const String _deviceIdKey = 'inkspeak_device_id';
const String _settingsLastSyncKey = 'settings_last_sync';

class ThemeController extends ChangeNotifier {
  AppThemeName _name = AppThemeName.light;

  AppThemeName get name => _name;
  InkTheme get theme => themeByName(_name);
  InkColors get colors => theme.colors;

  Future<void> load() async {
    final saved = await AppStorage.getString(_themeKey);
    _name = themeNameFrom(saved);
    notifyListeners();
  }

  Future<void> setTheme(AppThemeName next) async {
    if (_name == next) return;
    _name = next;
    await AppStorage.setString(_themeKey, next.name);
    notifyListeners();
  }
}

class AuthController extends ChangeNotifier {
  String? _token;
  User? _user;
  bool _ready = false;

  String? get token => _token;
  User? get user => _user;
  bool get ready => _ready;
  bool get isSignedIn => _token != null && _token!.isNotEmpty;

  Future<void> load() async {
    try {
      _token = await AppStorage.getString(_tokenKey);
      final rawUser = await AppStorage.getString(_userKey);
      if (rawUser != null && rawUser.isNotEmpty) {
        final decoded = jsonDecode(rawUser);
        if (decoded is Map) {
          _user =
              User.fromJson(decoded.map((k, v) => MapEntry(k.toString(), v)));
        }
      }
    } catch (_) {
      _token = null;
      _user = null;
    } finally {
      _ready = true;
      notifyListeners();
    }
  }

  Future<void> signIn(String token, User user) async {
    _token = token;
    _user = user;
    await AppStorage.setString(_tokenKey, token);
    await AppStorage.setJson(_userKey, user.toJson());
    notifyListeners();
  }

  Future<void> signOut() async {
    _token = null;
    _user = null;
    await AppStorage.remove(_tokenKey);
    await AppStorage.remove(_userKey);
    notifyListeners();
  }

  Future<String> deviceId() async {
    var id = await AppStorage.getString(_deviceIdKey);
    if (id == null || id.isEmpty) {
      id =
          'inkspeak-${DateTime.now().millisecondsSinceEpoch.toRadixString(36)}${identityHashCode(this).toRadixString(36)}';
      await AppStorage.setString(_deviceIdKey, id);
    }
    return id;
  }
}

class SpeechController extends ChangeNotifier {
  SpeechSettings _settings = SpeechSettings.defaults;
  SpeechSettings get settings => _settings;

  Future<void> load() async {
    _settings = await SpeechSettingsStore.load();
    notifyListeners();
  }

  Future<void> update(SpeechSettings next) async {
    _settings = next;
    await SpeechSettingsStore.save(next);
    notifyListeners();
  }

  Future<void> patch(SpeechSettings Function(SpeechSettings current) change) =>
      update(change(_settings));

  Future<void> reset() async {
    _settings = await SpeechSettingsStore.reset();
    notifyListeners();
  }
}

class SettingsSyncStore {
  static Future<DateTime?> loadLastSync() async {
    final raw = await AppStorage.getString(_settingsLastSyncKey);
    if (raw == null) return null;
    return DateTime.tryParse(raw);
  }

  static Future<void> saveLastSync(DateTime time) =>
      AppStorage.setString(_settingsLastSyncKey, time.toIso8601String());
}
