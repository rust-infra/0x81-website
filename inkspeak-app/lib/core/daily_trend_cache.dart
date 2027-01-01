import 'models.dart';
import 'storage.dart';

class DailyTrendCache {
  static const _prefix = 'study_daily_trend';

  static String _key(String environment, String userId) =>
      '${_prefix}_${environment}_$userId';

  static Future<List<DailyTrendPoint>?> load({
    required String environment,
    required String userId,
  }) async {
    final raw = await AppStorage.getJson(_key(environment, userId));
    if (raw is! Map) return null;
    final data = raw['data'];
    if (data is! List) return null;
    try {
      return data
          .whereType<Map>()
          .map((e) =>
              DailyTrendPoint.fromJson(e.map((k, v) => MapEntry(k.toString(), v))))
          .toList();
    } catch (_) {
      return null;
    }
  }

  static Future<void> save({
    required String environment,
    required String userId,
    required List<DailyTrendPoint> trend,
  }) {
    return AppStorage.setJson(_key(environment, userId), {
      'saved_at': DateTime.now().toUtc().toIso8601String(),
      'data': trend.map((e) => e.toJson()).toList(),
    });
  }
}
