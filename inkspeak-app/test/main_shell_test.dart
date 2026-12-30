import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/api.dart';
import 'package:inkspeak_app/core/api_client.dart';
import 'package:inkspeak_app/core/controllers.dart';
import 'package:inkspeak_app/core/i18n.dart';
import 'package:inkspeak_app/core/models.dart';
import 'package:inkspeak_app/core/podcast_service.dart';
import 'package:inkspeak_app/core/theme.dart';
import 'package:inkspeak_app/screens/main_shell.dart';
import 'package:provider/provider.dart';
import 'package:shared_preferences/shared_preferences.dart';

class _PendingConfigApi extends InkApi {
  _PendingConfigApi()
      : super(
          InkApiClient(
            baseUrl: 'http://localhost:1',
            authBase: 'http://localhost:1',
            getToken: () async => null,
          ),
        );

  final config = Completer<AppRemoteConfig>();

  @override
  Future<AppRemoteConfig> getAppConfig() => config.future;

  @override
  Future<StudyQueue> getStudyQueue() async => StudyQueue.empty;
}

void main() {
  testWidgets('Podcast entry opens before /api/config resolves', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(1206, 2622);
    tester.view.devicePixelRatio = 3.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    SharedPreferences.setMockInitialValues({});
    final theme = ThemeController();
    final locale = LocaleController();
    final auth = AuthController();
    final speech = SpeechController();
    await theme.load();
    await locale.load();
    await auth.load();
    await speech.load();
    final api = _PendingConfigApi();

    await tester.pumpWidget(
      MultiProvider(
        providers: [
          ChangeNotifierProvider<ThemeController>.value(value: theme),
          ChangeNotifierProvider<LocaleController>.value(value: locale),
          ChangeNotifierProvider<AuthController>.value(value: auth),
          ChangeNotifierProvider<SpeechController>.value(value: speech),
          Provider<InkApi>.value(value: api),
          ChangeNotifierProvider<PodcastPlayerController>.value(
            value: PodcastPlayerController.instance,
          ),
        ],
        child: MaterialApp(
          theme: buildInkTheme(themeByName(AppThemeName.light).colors),
          home: const MainShell(),
        ),
      ),
    );
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 100));
    expect(api.config.isCompleted, isFalse);

    await tester.tap(find.text(tr('podcastTitle')));
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pump(const Duration(milliseconds: 100));

    expect(find.text(tr('podcastPlayAll')), findsOneWidget);
  });
}
