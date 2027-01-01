import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/daily_trend_cache.dart';
import 'package:inkspeak_app/core/models.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  setUp(() {
    SharedPreferences.setMockInitialValues({});
  });

  test('daily trend cache round-trips and isolates environment and user',
      () async {
    const trend = [
      DailyTrendPoint(date: '2026-01-01', reviews: 12, accuracy: 0.75),
      DailyTrendPoint(date: '2026-01-02', reviews: 4, accuracy: 0.5),
    ];

    await DailyTrendCache.save(
      environment: 'dev',
      userId: 'user_1',
      trend: trend,
    );

    final loaded = await DailyTrendCache.load(
      environment: 'dev',
      userId: 'user_1',
    );
    expect(loaded, isNotNull);
    expect(loaded!.length, 2);
    expect(loaded.first.date, '2026-01-01');
    expect(loaded.first.reviews, 12);
    expect(loaded.first.accuracy, closeTo(0.75, 1e-9));
    expect(loaded.last.reviews, 4);

    expect(
      await DailyTrendCache.load(environment: 'production', userId: 'user_1'),
      isNull,
    );
    expect(
      await DailyTrendCache.load(environment: 'dev', userId: 'user_2'),
      isNull,
    );
  });
}
