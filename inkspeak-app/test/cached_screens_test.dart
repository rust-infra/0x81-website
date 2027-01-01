import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/api.dart';
import 'package:inkspeak_app/core/api_client.dart';
import 'package:inkspeak_app/core/coach_cache.dart';
import 'package:inkspeak_app/core/config.dart';
import 'package:inkspeak_app/core/controllers.dart';
import 'package:inkspeak_app/core/daily_trend_cache.dart';
import 'package:inkspeak_app/core/i18n.dart';
import 'package:inkspeak_app/core/models.dart';
import 'package:inkspeak_app/core/study_queue_cache.dart';
import 'package:inkspeak_app/core/theme.dart';
import 'package:inkspeak_app/screens/coach_screen.dart';
import 'package:inkspeak_app/screens/stats_screen.dart';
import 'package:provider/provider.dart';
import 'package:shared_preferences/shared_preferences.dart';

class _PendingStatsApi extends InkApi {
  _PendingStatsApi()
      : super(
          InkApiClient(
            baseUrl: 'http://localhost:1',
            authBase: 'http://localhost:1',
            getToken: () async => null,
          ),
        );

  final queue = Completer<StudyQueue>();
  final trend = Completer<List<DailyTrendPoint>>();

  @override
  Future<StudyQueue> getStudyQueue() => queue.future;

  @override
  Future<List<DailyTrendPoint>> getDailyTrend({int days = 7}) => trend.future;
}

class _PendingCoachApi extends InkApi {
  _PendingCoachApi()
      : super(
          InkApiClient(
            baseUrl: 'http://localhost:1',
            authBase: 'http://localhost:1',
            getToken: () async => null,
          ),
        );

  final quota = Completer<CoachQuotaStatus>();
  final scenarios = Completer<List<CoachScenario>>();

  @override
  Future<CoachQuotaStatus> getCoachQuota() => quota.future;

  @override
  Future<List<CoachScenario>> listCoachScenarios(String locale) =>
      scenarios.future;
}

Future<({ThemeController theme, LocaleController locale, AuthController auth})>
    _setUpControllers() async {
  final theme = ThemeController();
  final locale = LocaleController();
  final auth = AuthController();
  await theme.load();
  await locale.load();
  await auth.load();
  await auth.signIn(
    'token',
    const User(
      id: 'user_1',
      name: 'Tester',
      email: '',
      avatar: '',
      provider: 'test',
    ),
  );
  return (theme: theme, locale: locale, auth: auth);
}

Widget _wrap({
  required ThemeController theme,
  required LocaleController locale,
  required AuthController auth,
  required InkApi api,
  required Widget home,
}) {
  return MultiProvider(
    providers: [
      ChangeNotifierProvider<ThemeController>.value(value: theme),
      ChangeNotifierProvider<LocaleController>.value(value: locale),
      ChangeNotifierProvider<AuthController>.value(value: auth),
      Provider<InkApi>.value(value: api),
    ],
    child: MaterialApp(
      theme: buildInkTheme(theme.colors),
      home: Scaffold(body: home),
    ),
  );
}

void main() {
  testWidgets('StatsScreen renders cached data before network returns',
      (tester) async {
    tester.view.physicalSize = const Size(1206, 2622);
    tester.view.devicePixelRatio = 3.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    SharedPreferences.setMockInitialValues({});
    final controllers = await _setUpControllers();
    final environment = AppConfig.environment.name;
    await StudyQueueCache.save(
      environment: environment,
      userId: 'user_1',
      queue: const StudyQueue(
        cards: [],
        dueCount: 3,
        newCount: 2,
        totalCards: 42,
        todayReviewed: 7,
      ),
    );
    await DailyTrendCache.save(
      environment: environment,
      userId: 'user_1',
      trend: const [
        DailyTrendPoint(date: '2026-01-01', reviews: 5, accuracy: 0.8),
      ],
    );

    final api = _PendingStatsApi();
    await tester.pumpWidget(_wrap(
      theme: controllers.theme,
      locale: controllers.locale,
      auth: controllers.auth,
      api: api,
      home: const StatsScreen(),
    ));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 100));
    await tester.pump(const Duration(milliseconds: 400));

    expect(api.queue.isCompleted, isFalse);
    expect(find.byKey(const ValueKey('stats-loading')), findsNothing);
    expect(find.byKey(const ValueKey('stats-content')), findsOneWidget);
    expect(find.text('42'), findsOneWidget);
    expect(find.text(tr('totalWords')), findsOneWidget);
  });

  testWidgets('CoachScreen renders cached catalog before network returns',
      (tester) async {
    tester.view.physicalSize = const Size(1206, 2622);
    tester.view.devicePixelRatio = 3.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    SharedPreferences.setMockInitialValues({});
    final controllers = await _setUpControllers();
    await CoachCache.save(
      environment: AppConfig.environment.name,
      userId: 'user_1',
      locale: controllers.locale.code,
      quota: const CoachQuotaStatus(
        limit: 10,
        used: 3,
        remaining: 7,
        resetsAt: '2026-01-02T00:00:00+08:00',
        enabled: true,
        llmConfigured: true,
        sttConfigured: false,
        ttsConfigured: false,
      ),
      scenarios: const [
        CoachScenario(
          id: 'standup_update',
          source: 'preset',
          category: 'engineering',
          title: 'Cached Standup',
          description: 'Cached description',
          persona: CoachPersona(
            name: 'Alex',
            role: 'Tech Lead',
            locale: 'en-US',
            tone: 'friendly',
          ),
          setting: 'meeting',
          openingLine: 'Morning!',
          focusPoints: ['state progress'],
          difficulty: 'core',
          maxTurns: 10,
        ),
      ],
    );

    final api = _PendingCoachApi();
    await tester.pumpWidget(_wrap(
      theme: controllers.theme,
      locale: controllers.locale,
      auth: controllers.auth,
      api: api,
      home: const CoachScreen(),
    ));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 100));
    await tester.pump(const Duration(milliseconds: 400));

    expect(api.quota.isCompleted, isFalse);
    expect(find.byKey(const ValueKey('coach-loading')), findsNothing);
    expect(find.byKey(const ValueKey('coach-list')), findsOneWidget);
    expect(find.text('Cached Standup'), findsOneWidget);
  });
}
