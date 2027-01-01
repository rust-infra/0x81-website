import 'models.dart';
import 'storage.dart';

class CoachCacheEntry {
  const CoachCacheEntry({required this.quota, required this.scenarios});

  final CoachQuotaStatus quota;
  final List<CoachScenario> scenarios;
}

class CoachCache {
  static const _prefix = 'coach_home';

  static String _key(String environment, String userId, String locale) =>
      '${_prefix}_${environment}_${userId}_$locale';

  static Future<CoachCacheEntry?> load({
    required String environment,
    required String userId,
    required String locale,
  }) async {
    final raw = await AppStorage.getJson(_key(environment, userId, locale));
    if (raw is! Map) return null;
    final quota = raw['quota'];
    final scenarios = raw['scenarios'];
    if (quota is! Map || scenarios is! List) return null;
    try {
      return CoachCacheEntry(
        quota: CoachQuotaStatus.fromJson(
            quota.map((k, v) => MapEntry(k.toString(), v))),
        scenarios: scenarios
            .whereType<Map>()
            .map((e) => CoachScenario.fromJson(
                e.map((k, v) => MapEntry(k.toString(), v))))
            .toList(),
      );
    } catch (_) {
      return null;
    }
  }

  static Future<void> save({
    required String environment,
    required String userId,
    required String locale,
    required CoachQuotaStatus quota,
    required List<CoachScenario> scenarios,
  }) {
    return AppStorage.setJson(_key(environment, userId, locale), {
      'saved_at': DateTime.now().toUtc().toIso8601String(),
      'quota': quota.toJson(),
      'scenarios': scenarios.map((e) => e.toJson()).toList(),
    });
  }
}
