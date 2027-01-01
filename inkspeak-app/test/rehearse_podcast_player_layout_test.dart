import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/api.dart';
import 'package:inkspeak_app/core/api_client.dart';
import 'package:inkspeak_app/core/controllers.dart';
import 'package:inkspeak_app/core/i18n.dart';
import 'package:inkspeak_app/core/theme.dart';
import 'package:inkspeak_app/screens/rehearse_podcast_player_screen.dart';
import 'package:provider/provider.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  testWidgets('expanded podcast stage adapts without overflowing', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(1125, 2001);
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
    final api = InkApi(
      InkApiClient(
        baseUrl: 'http://localhost:1',
        authBase: 'http://localhost:1',
        getToken: () async => null,
      ),
    );

    await tester.pumpWidget(
      MultiProvider(
        providers: [
          ChangeNotifierProvider<ThemeController>.value(value: theme),
          ChangeNotifierProvider<LocaleController>.value(value: locale),
          ChangeNotifierProvider<AuthController>.value(value: auth),
          ChangeNotifierProvider<SpeechController>.value(value: speech),
          Provider<InkApi>.value(value: api),
        ],
        child: MaterialApp(
          theme: buildInkTheme(themeByName(AppThemeName.light).colors),
          home: const RehearsePodcastPlayerScreen(
            deck: '第一册',
            episodeId: 'english_book1_main_10_3',
            initialTurn: 1,
          ),
        ),
      ),
    );
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 400));

    await tester.tap(find.text(tr('podcastAnchorName')));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 400));

    expect(tester.takeException(), isNull);
    expect(find.text(tr('podcastReplayLine')), findsOneWidget);
    expect(find.text(tr('podcastFullTranscript')), findsOneWidget);
  });
}
