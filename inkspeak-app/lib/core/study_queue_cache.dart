import 'models.dart';
import 'storage.dart';

class StudyQueueCache {
  static const _prefix = 'home_study_queue';

  static String _key(String environment, String userId) =>
      '${_prefix}_${environment}_$userId';

  static Future<StudyQueue?> load({
    required String environment,
    required String userId,
  }) async {
    final raw = await AppStorage.getJson(_key(environment, userId));
    if (raw is! Map) return null;
    final data = raw['data'];
    if (data is! Map) return null;
    try {
      return StudyQueue.fromJson(Map<String, dynamic>.from(data));
    } catch (_) {
      return null;
    }
  }

  static Future<void> save({
    required String environment,
    required String userId,
    required StudyQueue queue,
  }) {
    return AppStorage.setJson(_key(environment, userId), {
      'saved_at': DateTime.now().toUtc().toIso8601String(),
      'data': queue.toJson(),
    });
  }
}
