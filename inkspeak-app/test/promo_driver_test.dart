import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/api.dart';
import 'package:inkspeak_app/core/controllers.dart';
import 'package:inkspeak_app/core/i18n.dart';
import 'package:inkspeak_app/core/models.dart';
import 'package:inkspeak_app/core/promo.dart';
import 'package:inkspeak_app/core/speech_settings.dart';
import 'package:inkspeak_app/core/theme.dart';
import 'package:provider/provider.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'package:inkspeak_app/screens/home_screen.dart';

class _FakeApi extends PromoApi {
  int queueCalls = 0;

  @override
  Future<StudyQueue> getStudyQueue() async {
    queueCalls += 1;
    return super.getStudyQueue();
  }
}

void main() {
  setUp(() {
    SharedPreferences.setMockInitialValues({});
    resetPromoForTest();
  });

  test('scenes expose stable ids and durations', () {
    expect(PromoScenes.byId('home'), isNotNull);
    expect(PromoScenes.byId('study'), isNotNull);
    expect(PromoScenes.byId('full'), isNotNull);
    expect(PromoScenes.byId('nope'), isNull);
    for (final scene in PromoScenes.all) {
      expect(scene.duration, scene.beat + 2);
      expect(scene.beat, greaterThan(0));
    }
  });

  test('seed writes token, user and preferences', () async {
    await PromoSeed.install();
    final prefs = await SharedPreferences.getInstance();
    expect(prefs.getString('inkspeak_token'), PromoSeed.token);
    expect(prefs.getString('app_theme'), 'light');
    expect(prefs.getString('app_language'), 'en');
    expect(prefs.getString('inkspeak_environment'), 'dev');
    expect(prefs.getString('study_mode'), 'en-zh');
    expect(prefs.getString('study_speak'), '1');
    final user = prefs.getString('inkspeak_user') ?? '';
    expect(user, contains('promo_user'));

    final speech = await SpeechSettingsStore.load();
    expect(speech.provider, 'edge');
    expect(speech.edgeVoice, 'en-US-AriaNeural');
    expect(speech.edgeZhVoice, 'zh-CN-XiaoxiaoNeural');
  });

  test('PromoApi returns seed data without network', () async {
    final api = _FakeApi();
    final queue = await api.getStudyQueue();
    expect(queue.cards, hasLength(3));
    expect(queue.dueCount, 3);
    expect(api.queueCalls, 1);
    final queue2 = await api.getStudyQueue();
    expect(queue2.totalCards, 42);
    final trend = await api.getDailyTrend(days: 7);
    expect(trend, hasLength(7));
    final quota = await api.getCoachQuota();
    expect(quota.remaining, 7);
    final scenarios = await api.listCoachScenarios('zh-CN');
    expect(scenarios, isNotEmpty);
    final config = await api.getAppConfig();
    expect(config.podcast.appEnabled, isTrue);
  });

  test('timeline records taps and marks', () {
    PromoTimeline.start();
    PromoTimeline.tap(const Offset(100, 200), 'btn');
    PromoTimeline.mark('done');
    expect(PromoTimeline.syncAtSeconds, isNotNull);
  });

  testWidgets('promo flash wraps a child and toggles overlay',
      (tester) async {
    PromoFlash.visible.value = false;
    await tester.pumpWidget(
      MaterialApp(
        home: PromoFlash.wrap(const Scaffold(body: Text('hello'))),
      ),
    );
    expect(find.text('hello'), findsOneWidget);

    PromoFlash.visible.value = true;
    await tester.pump();
    final boxes = tester.widgetList<ColoredBox>(find.byType(ColoredBox));
    expect(
      boxes.any((box) => box.color == const Color(0xFFFF00FF)),
      isTrue,
    );
    PromoFlash.visible.value = false;
    await tester.pump();
  });

  testWidgets('home screen renders with PromoApi seed queue', (tester) async {
    tester.view.physicalSize = const Size(1206, 2622);
    tester.view.devicePixelRatio = 3.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    final theme = ThemeController();
    final locale = LocaleController();
    final auth = AuthController();
    final speech = SpeechController();
    await theme.load();
    await locale.load();
    await auth.load();
    await speech.load();
    await auth.signIn(
      PromoSeed.token,
      const User(
        id: PromoSeed.userId,
        name: 'Tester',
        email: '',
        avatar: '',
        provider: 'local',
      ),
    );

    final api = PromoApi();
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
          theme: buildInkTheme(theme.colors),
          home: const HomeScreen(),
        ),
      ),
    );
    await tester.pump(const Duration(milliseconds: 100));
    await tester.pump(const Duration(milliseconds: 100));
    await tester.pump(const Duration(milliseconds: 100));

    // HomeScreen 异步加载 queue；等它完成后应显示「开始学习」。
    expect(find.text(tr('startStudy')), findsOneWidget);
  });
}
