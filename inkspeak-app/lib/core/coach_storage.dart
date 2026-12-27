import 'models.dart';
import 'storage.dart';

const _scenariosKey = 'coach_custom_scenarios_v1';
const _historyKey = 'coach_history_v1';
const _profilesKey = 'coach_interview_profiles_v1';
const _prefsKey = 'coach_prefs_v1';
const _draftKey = 'coach_session_draft_v1';

class CoachStorage {
  static Future<List<CoachScenario>> loadCustomScenarios() async {
    final raw = await AppStorage.getJson(_scenariosKey);
    if (raw is! List) return [];
    return raw
        .whereType<Map>()
        .map((e) =>
            CoachScenario.fromJson(e.map((k, v) => MapEntry(k.toString(), v))))
        .toList();
  }

  static Future<void> saveCustomScenario(CoachScenario scenario) async {
    final list = await loadCustomScenarios();
    list.removeWhere((item) => item.id == scenario.id);
    list.add(scenario.copyWith(source: 'custom'));
    await AppStorage.setJson(
        _scenariosKey, list.map((e) => e.toJson()).toList());
  }

  static Future<void> deleteCustomScenario(String id) async {
    final list = await loadCustomScenarios();
    list.removeWhere((item) => item.id == id);
    await AppStorage.setJson(
        _scenariosKey, list.map((e) => e.toJson()).toList());
  }

  static Future<List<CoachHistoryRecord>> loadHistory() async {
    final raw = await AppStorage.getJson(_historyKey);
    if (raw is! List) return [];
    final records = raw
        .whereType<Map>()
        .map((e) => CoachHistoryRecord.fromJson(
              e.map((k, v) => MapEntry(k.toString(), v)),
            ))
        .toList();
    records.sort((a, b) => b.updatedAt.compareTo(a.updatedAt));
    return records;
  }

  static Future<void> saveHistory(CoachHistoryRecord record) async {
    final list = await loadHistory();
    list.removeWhere((item) => item.id == record.id);
    list.add(record);
    list.sort((a, b) => b.updatedAt.compareTo(a.updatedAt));
    await AppStorage.setJson(_historyKey, list.map((e) => e.toJson()).toList());
  }

  static Future<void> deleteHistory(String id) async {
    final list = await loadHistory();
    list.removeWhere((item) => item.id == id);
    await AppStorage.setJson(_historyKey, list.map((e) => e.toJson()).toList());
  }

  static Future<void> clearHistory() => AppStorage.remove(_historyKey);

  static Future<List<InterviewProfileRecord>> loadInterviewProfiles() async {
    final raw = await AppStorage.getJson(_profilesKey);
    if (raw is! List) return [];
    final records = raw
        .whereType<Map>()
        .map((e) => InterviewProfileRecord.fromJson(
              e.map((k, v) => MapEntry(k.toString(), v)),
            ))
        .toList();
    records.sort((a, b) => b.updatedAt.compareTo(a.updatedAt));
    return records;
  }

  static Future<void> saveInterviewProfile(
      InterviewProfileRecord record) async {
    final list = await loadInterviewProfiles();
    list.removeWhere((item) => item.id == record.id);
    list.add(record);
    list.sort((a, b) => b.updatedAt.compareTo(a.updatedAt));
    await AppStorage.setJson(
        _profilesKey, list.map((e) => e.toJson()).toList());
  }

  static Future<void> deleteInterviewProfile(String id) async {
    final list = await loadInterviewProfiles();
    list.removeWhere((item) => item.id == id);
    await AppStorage.setJson(
        _profilesKey, list.map((e) => e.toJson()).toList());
  }

  static Future<CoachPrefs> loadPrefs() async {
    final raw = await AppStorage.getJson(_prefsKey);
    if (raw is Map) {
      return CoachPrefs.fromJson(raw.map((k, v) => MapEntry(k.toString(), v)));
    }
    return const CoachPrefs();
  }

  static Future<void> savePrefs(CoachPrefs prefs) =>
      AppStorage.setJson(_prefsKey, prefs.toJson());

  static Future<CoachSessionDraft?> loadSessionDraft() async {
    final raw = await AppStorage.getJson(_draftKey);
    if (raw is Map) {
      return CoachSessionDraft.fromJson(
          raw.map((k, v) => MapEntry(k.toString(), v)));
    }
    return null;
  }

  static Future<void> saveSessionDraft(CoachSessionDraft draft) =>
      AppStorage.setJson(_draftKey, draft.toJson());

  static Future<void> clearSessionDraft() => AppStorage.remove(_draftKey);
}
