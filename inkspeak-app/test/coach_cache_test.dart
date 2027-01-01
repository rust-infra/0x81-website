import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/coach_cache.dart';
import 'package:inkspeak_app/core/models.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  setUp(() {
    SharedPreferences.setMockInitialValues({});
  });

  test('coach cache round-trips and isolates environment, user, and locale',
      () async {
    const quota = CoachQuotaStatus(
      limit: 10,
      used: 3,
      remaining: 7,
      resetsAt: '2026-01-02T00:00:00+08:00',
      enabled: true,
      llmConfigured: true,
      sttConfigured: false,
      ttsConfigured: true,
    );
    const scenario = CoachScenario(
      id: 'standup_update',
      source: 'preset',
      category: 'engineering',
      title: '每日站会',
      description: '向同事汇报进展',
      persona: CoachPersona(
        name: 'Alex',
        role: 'Tech Lead',
        locale: 'en-US',
        tone: 'friendly',
      ),
      setting: 'meeting',
      openingLine: 'Morning! How is the feature going?',
      openingNextLines: [
        CoachExpression(
          en: 'We are on track.',
          zh: '进展顺利。',
        ),
      ],
      focusPoints: ['state progress', 'raise blockers'],
      difficulty: 'core',
      maxTurns: 10,
    );

    await CoachCache.save(
      environment: 'dev',
      userId: 'user_1',
      locale: 'zh-CN',
      quota: quota,
      scenarios: const [scenario],
    );

    final loaded = await CoachCache.load(
      environment: 'dev',
      userId: 'user_1',
      locale: 'zh-CN',
    );
    expect(loaded, isNotNull);
    expect(loaded!.quota.remaining, 7);
    expect(loaded.quota.ttsConfigured, isTrue);
    expect(loaded.scenarios.single.id, 'standup_update');
    expect(loaded.scenarios.single.title, '每日站会');
    expect(loaded.scenarios.single.openingNextLines!.single.zh, '进展顺利。');

    expect(
      await CoachCache.load(
        environment: 'production',
        userId: 'user_1',
        locale: 'zh-CN',
      ),
      isNull,
    );
    expect(
      await CoachCache.load(
        environment: 'dev',
        userId: 'user_2',
        locale: 'zh-CN',
      ),
      isNull,
    );
    expect(
      await CoachCache.load(
        environment: 'dev',
        userId: 'user_1',
        locale: 'en',
      ),
      isNull,
    );
  });
}
