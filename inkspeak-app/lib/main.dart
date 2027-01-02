import 'dart:async';

import 'package:audio_session/audio_session.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import 'core/api.dart';
import 'core/api_client.dart';
import 'core/config.dart';
import 'core/controllers.dart';
import 'core/i18n.dart';
import 'core/page_transitions.dart';
import 'core/podcast_service.dart';
import 'core/promo.dart';
import 'core/theme.dart';
import 'screens/login_screen.dart';
import 'screens/main_shell.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  try {
    final session = await AudioSession.instance;
    await session.configure(const AudioSessionConfiguration.music());
  } catch (_) {
    // Audio session configuration is best-effort.
  }

  // 演示模式（-promo <scene>）：先装种子，再读控制器，保证登录态就绪。
  await PromoSession.instance.boot();

  final themeController = ThemeController();
  final localeController = LocaleController();
  final authController = AuthController();
  final speechController = SpeechController();
  await Future.wait([
    themeController.load(),
    localeController.load(),
    authController.load(),
    speechController.load(),
    AppConfig.loadEnvironment(),
  ]);

  final api = PromoSession.instance.active
      ? PromoApi()
      : InkApi(
          InkApiClient(
            baseUrl: AppConfig.apiBase,
            authBase: AppConfig.authBase,
            httpBase: AppConfig.httpApiBase,
            getToken: () async => authController.token,
          ),
        );

  runApp(
    MultiProvider(
      providers: [
        ChangeNotifierProvider.value(value: themeController),
        ChangeNotifierProvider.value(value: localeController),
        ChangeNotifierProvider.value(value: authController),
        ChangeNotifierProvider.value(value: speechController),
        Provider<InkApi>.value(value: api),
        ChangeNotifierProvider<PodcastPlayerController>.value(
          value: PodcastPlayerController.instance,
        ),
      ],
      child: const InkSpeakApp(),
    ),
  );

  if (PromoSession.instance.active) {
    unawaited(PromoDirector.instance.run());
  }
}

Future<void> restartInkSpeakApp() async {
  // 演示模式（-promo <scene>）：先装种子，再读控制器，保证登录态就绪。
  await PromoSession.instance.boot();

  final themeController = ThemeController();
  final localeController = LocaleController();
  final authController = AuthController();
  final speechController = SpeechController();
  await Future.wait([
    themeController.load(),
    localeController.load(),
    authController.load(),
    speechController.load(),
    AppConfig.loadEnvironment(),
  ]);

  final api = PromoSession.instance.active
      ? PromoApi()
      : InkApi(
          InkApiClient(
            baseUrl: AppConfig.apiBase,
            authBase: AppConfig.authBase,
            httpBase: AppConfig.httpApiBase,
            getToken: () async => authController.token,
          ),
        );

  runApp(
    MultiProvider(
      providers: [
        ChangeNotifierProvider.value(value: themeController),
        ChangeNotifierProvider.value(value: localeController),
        ChangeNotifierProvider.value(value: authController),
        ChangeNotifierProvider.value(value: speechController),
        Provider<InkApi>.value(value: api),
        ChangeNotifierProvider<PodcastPlayerController>.value(
          value: PodcastPlayerController.instance,
        ),
      ],
      child: const InkSpeakApp(),
    ),
  );

  if (PromoSession.instance.active) {
    unawaited(PromoDirector.instance.run());
  }
}

class InkSpeakApp extends StatelessWidget {
  const InkSpeakApp({super.key});

  @override
  Widget build(BuildContext context) {
    final themeController = context.watch<ThemeController>();
    return MaterialApp(
      title: 'InkSpeak',
      debugShowCheckedModeBanner: false,
      theme: buildInkTheme(themeController.colors),
      builder: (context, child) =>
          PromoFlash.wrap(child ?? const SizedBox.shrink()),
      home: const _RootGate(),
    );
  }
}

class _RootGate extends StatelessWidget {
  const _RootGate();

  @override
  Widget build(BuildContext context) {
    final auth = context.watch<AuthController>();
    final colors = context.watch<ThemeController>().colors;
    final Widget page;
    if (!auth.ready) {
      page = Scaffold(
        key: const ValueKey('root-loading'),
        backgroundColor: colors.paper,
        body: Center(
          child: CircularProgressIndicator(
            color: colors.accent,
            strokeWidth: 2.5,
          ),
        ),
      );
    } else if (auth.isSignedIn) {
      page = const MainShell(key: ValueKey('root-shell'));
    } else {
      page = const LoginScreen(key: ValueKey('root-login'));
    }
    return CozySwitcher(
      duration: const Duration(milliseconds: 380),
      offset: const Offset(0, 0.02),
      scale: 0.985,
      fit: StackFit.expand,
      child: page,
    );
  }
}
