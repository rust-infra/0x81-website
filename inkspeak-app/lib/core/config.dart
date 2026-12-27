import 'dart:io' show Platform;

import 'package:flutter/foundation.dart' show kIsWeb, kReleaseMode;

/// Runtime configuration.
///
/// Production builds inject `API_URL` / `AUTH_URL` via `--dart-define`.
/// Local development falls back to the backend on port 4323 (Android emulator
/// reaches the host through 10.0.2.2).
class AppConfig {
  static const String _apiUrl = String.fromEnvironment('API_URL');
  static const String _authUrl = String.fromEnvironment('AUTH_URL');
  static const String _rehearseApiUrl = String.fromEnvironment(
    'REHEARSE_API_URL',
  );
  static const String _googleClientId =
      String.fromEnvironment('GOOGLE_CLIENT_ID');
  static const String _googleRedirectUri = String.fromEnvironment(
    'GOOGLE_REDIRECT_URI',
    defaultValue: 'com.googleusercontent.apps.inkspeak:/oauth2redirect',
  );

  static String get apiBase {
    if (_apiUrl.isNotEmpty) return _apiUrl;
    if (kReleaseMode) {
      throw StateError(
        'API_URL must be set via --dart-define for release builds',
      );
    }
    if (!kIsWeb && Platform.isAndroid) return 'http://10.0.2.2:4323';
    return 'http://localhost:4323';
  }

  static String get authBase => _authUrl.isNotEmpty ? _authUrl : apiBase;

  /// Rehearse backend (course podcast translations/clips/poster, port 4324).
  static String get rehearseApiBase {
    if (_rehearseApiUrl.isNotEmpty) return _rehearseApiUrl;
    if (kReleaseMode) {
      throw StateError(
        'REHEARSE_API_URL must be set via --dart-define for release builds',
      );
    }
    if (!kIsWeb && Platform.isAndroid) return 'http://10.0.2.2:4324';
    return 'http://localhost:4324';
  }

  static String get googleClientId => _googleClientId;

  static String get googleRedirectUri => _googleRedirectUri;
}
