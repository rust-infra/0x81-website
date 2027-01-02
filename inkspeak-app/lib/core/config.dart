import 'dart:io' show Platform;

import 'package:flutter/foundation.dart' show kIsWeb, kReleaseMode;

import 'storage.dart';

enum InkEnvironment { dev, production }

const String _environmentKey = 'inkspeak_environment';
const String _productionApiUrl = 'https://api.0x81.uk';
const String _productionAuthUrl = 'https://auth.0x81.uk';
const String _productionHttpApiUrl = 'https://inkspeak.0x81.uk';

/// Runtime configuration.
///
/// Production builds inject `API_URL` / `AUTH_URL` via `--dart-define`.
/// Local development falls back to the backend on port 4323 (Android emulator
/// reaches the host through 10.0.2.2).
class AppConfig {
  static const String _apiUrl = String.fromEnvironment('API_URL');
  static const String _authUrl = String.fromEnvironment('AUTH_URL');
  static const String _httpApiUrl = String.fromEnvironment('HTTP_API_URL');
  static const String _googleClientId =
      String.fromEnvironment('GOOGLE_CLIENT_ID');
  static const String _googleRedirectUri = String.fromEnvironment(
    'GOOGLE_REDIRECT_URI',
    defaultValue: 'com.googleusercontent.apps.inkspeak:/oauth2redirect',
  );

  static InkEnvironment _environment = InkEnvironment.dev;

  static InkEnvironment get environment => _environment;
  static bool get canSwitchEnvironment => !kReleaseMode;

  static Future<InkEnvironment> loadEnvironment() async {
    if (kReleaseMode) {
      _environment = InkEnvironment.production;
      return _environment;
    }
    final saved = await AppStorage.getString(_environmentKey);
    _environment =
        saved == 'production' ? InkEnvironment.production : InkEnvironment.dev;
    return _environment;
  }

  static Future<void> setEnvironment(InkEnvironment next) async {
    if (!canSwitchEnvironment || next == _environment) return;
    _environment = next;
    await AppStorage.setString(_environmentKey, next.name);
  }

  static String devApiBase() {
    if (_apiUrl.isNotEmpty) return _apiUrl;
    if (!kIsWeb && Platform.isAndroid) return 'http://10.0.2.2:8080';
    return 'http://localhost:8080';
  }

  static String devAuthBase() {
    if (_authUrl.isNotEmpty) return _authUrl;
    if (!kIsWeb && Platform.isAndroid) return 'http://10.0.2.2:4329';
    return 'http://localhost:4329';
  }

  static String devHttpApiBase() {
    if (_httpApiUrl.isNotEmpty) return _httpApiUrl;
    if (!kIsWeb && Platform.isAndroid) return 'http://10.0.2.2:4330';
    return 'http://localhost:4330';
  }

  static String get apiBase {
    if (kReleaseMode) {
      return _apiUrl.isNotEmpty ? _apiUrl : _productionApiUrl;
    }
    return _environment == InkEnvironment.production
        ? _productionApiUrl
        : devApiBase();
  }

  static String get authBase {
    if (kReleaseMode) {
      return _authUrl.isNotEmpty ? _authUrl : _productionAuthUrl;
    }
    return _environment == InkEnvironment.production
        ? _productionAuthUrl
        : devAuthBase();
  }

  /// Internal HTTP compatibility endpoints (STT/TTS/audio/clips/poster).
  static String get httpApiBase {
    if (kReleaseMode) {
      return _httpApiUrl.isNotEmpty ? _httpApiUrl : _productionHttpApiUrl;
    }
    return _environment == InkEnvironment.production
        ? _productionHttpApiUrl
        : devHttpApiBase();
  }

  static String get googleClientId => _googleClientId;

  static String get googleRedirectUri => _googleRedirectUri;
}
