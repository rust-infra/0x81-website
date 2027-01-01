import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:path_provider/path_provider.dart';

import '../widgets/common.dart';
import 'api.dart';
import 'api_client.dart';
import 'i18n.dart';
import 'models.dart';
import 'speech_settings.dart';
import 'storage.dart';

// 调试用演示驱动：由 `-promo <scene>` 启动参数触发。
//
// 与 nyatabi-app 的 PromoScene / PromoDirector 同一套协议：
//   1. PromoSession.boot() 解析 -promo <id>；
//   2. PromoSeed.install() 写登录态到 SharedPreferences（绕过登录）；
//   3. PromoDirector.run() 等首页就绪 → 闪一帧纯洋红（#FF00FF）作为录屏同步标记
//      → 按场景脚本模拟点击；
//   4. 结束时把事件时间线写到 <Documents>/promo-timeline.json。
//
// 只在 Debug 构建里生效（kDebugMode）；Release 构建直接返回。

const String promoChannelName = 'inkspeak/promo';

/// 启动参数通道（由 ios/Runner/AppDelegate.swift 提供）。
class PromoDriver {
  PromoDriver._();

  static const MethodChannel _channel = MethodChannel(promoChannelName);

  static const String _defineScene = String.fromEnvironment('PROMO_SCENE');

  static Future<List<String>> launchArgs() async {
    try {
      final args = await _channel.invokeMethod<List<Object?>>('arguments');
      final list = args?.map((e) => e.toString()).toList() ?? const <String>[];
      if (list.isNotEmpty) return list;
    } catch (_) {
      // 非 iOS 平台或测试环境：回退到 --dart-define=PROMO_SCENE=...
    }
    if (_defineScene.isNotEmpty) return <String>['-promo', _defineScene];
    return const <String>[];
  }
}

/// 演示场景定义。
class PromoScene {
  const PromoScene({
    required this.id,
    required this.beat,
    required this.script,
  });

  final String id;

  /// 脚本预计占用的秒数（录屏脚本可用 `-promo list` 读取）。
  final double beat;

  final Future<void> Function(PromoDirector director) script;

  double get duration => beat + 2;
}

class PromoScenes {
  PromoScenes._();

  static const List<PromoScene> all = [
    PromoScene(id: 'home', beat: 3, script: _home),
    PromoScene(id: 'study', beat: 16, script: _study),
    PromoScene(id: 'stats', beat: 4, script: _stats),
    PromoScene(id: 'coach', beat: 5, script: _coach),
    PromoScene(id: 'podcast', beat: 5, script: _podcast),
    PromoScene(id: 'settings', beat: 4, script: _settings),
    PromoScene(id: 'full', beat: 20, script: _full),
  ];

  static PromoScene? byId(String id) {
    for (final scene in all) {
      if (scene.id == id) return scene;
    }
    return null;
  }
}

/// 解析 `-promo <id>` 并安装演示种子。
class PromoSession {
  PromoSession._();

  static final PromoSession instance = PromoSession._();

  String? sceneId;
  bool active = false;
  bool _booted = false;
  final bool _testing = false;

  @visibleForTesting
  void setBooted(bool value) {
    _booted = value;
  }

  /// 在 `main()` 中、构建 InkApi 之前调用。
  Future<void> boot() async {
    if (!kDebugMode || _booted) return;
    _booted = true;
    final args = await PromoDriver.launchArgs();
    final index = args.indexOf('-promo');
    if (index < 0 || index + 1 >= args.length) return;
    final id = args[index + 1];
    if (id == 'list') {
      for (final scene in PromoScenes.all) {
        debugPrint('${scene.id}\t${scene.duration}');
      }
      if (!_testing) exit(0);
      return;
    }
    if (PromoScenes.byId(id) == null) return;
    sceneId = id;
    active = true;
    await PromoSeed.install();
  }
}

/// 写入演示种子：登录态、主题、语言、语音。
class PromoSeed {
  PromoSeed._();

  static const token = 'promo-token';
  static const userId = 'promo_user';

  /// 演示语音走 Edge（dev 后端 `/api/coach/tts` 显式 `provider=edge`），
  /// 不用系统 TTS；英文讲解统一用英文女声。
  static const speechProvider = 'edge';
  static const edgeEnVoice = 'en-US-AriaNeural';
  static const edgeZhVoice = 'zh-CN-XiaoxiaoNeural';

  static Future<void> install() async {
    await AppStorage.setString('inkspeak_token', token);
    await AppStorage.setString(
      'inkspeak_user',
      jsonEncode({
        'id': userId,
        'name': 'Tester',
        'email': '',
        'avatar': '',
        'provider': 'local',
      }),
    );
    await AppStorage.setString('app_theme', 'light');
    await AppStorage.setString('app_language', 'en');
    await AppStorage.setString('inkspeak_environment', 'dev');
    await SpeechSettingsStore.save(
      SpeechSettings.defaults.copyWith(
        provider: speechProvider,
        edgeVoice: edgeEnVoice,
        edgeZhVoice: edgeZhVoice,
      ),
    );
    // 学习页固定英文→英文释义：卡片正面与例句都用英文语音朗读。
    await AppStorage.setString('study_mode', 'en-zh');
    await AppStorage.setString('study_speak', '1');
  }
}

/// 本地演示 API：所有请求返回种子数据，录屏不依赖后端。
class PromoApi extends InkApi {
  PromoApi()
      : super(
          InkApiClient(
            baseUrl: 'http://127.0.0.1:1',
            authBase: 'http://127.0.0.1:1',
            getToken: () async => PromoSeed.token,
          ),
        );

  static final StudyQueue _queue = StudyQueue(
    cards: [
      _card(
        'card_1',
        'concurrency',
        'happening at the same time',
        '/kənˈkʌrənsi/',
        'Concurrency is hard to reason about.',
        '',
      ),
      _card(
        'card_2',
        'idempotent',
        'same result when repeated',
        '/ˌaɪdəmˈpoʊtənt/',
        'Make the endpoint idempotent so retries are safe.',
        '',
      ),
      _card(
        'card_3',
        'backpressure',
        'slowing down under load',
        '/ˈbækˌprɛʃər/',
        'The queue applies backpressure when it is full.',
        '',
      ),
    ],
    dueCount: 3,
    newCount: 5,
    totalCards: 42,
    todayReviewed: 7,
  );

  static StudyCard _card(
    String id,
    String front,
    String back,
    String pronunciation,
    String sentenceEn,
    String translationZh,
  ) {
    return StudyCard(
      card: VocabCard(
        id: id,
        deckId: 'deck_inbox',
        front: front,
        back: back,
        pronunciation: pronunciation,
        tags: const ['system'],
        examples: [
          CardExample(
            id: '${id}_ex',
            sentenceEn: sentenceEn,
            translationZh: translationZh,
          ),
        ],
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
      ),
      progress: null,
    );
  }

  @override
  Future<StudyQueue> getStudyQueue() async => _queue;

  @override
  Future<List<StudyCard>> listStudyCards(String deckId) async => _queue.cards;

  @override
  Future<AppRemoteConfig> getAppConfig() async => const AppRemoteConfig(
        podcast: PodcastConfig(
          appEnabled: true,
          webEnabled: true,
          youtubeApiKey: '',
        ),
      );

  @override
  Future<List<DailyTrendPoint>> getDailyTrend({int days = 7}) async {
    final now = DateTime.now();
    return List.generate(days, (i) {
      final date = now.subtract(Duration(days: days - 1 - i));
      final key = '${date.year.toString().padLeft(4, '0')}-'
          '${date.month.toString().padLeft(2, '0')}-'
          '${date.day.toString().padLeft(2, '0')}';
      return DailyTrendPoint(
        date: key,
        reviews: 4 + (i * 3) % 11,
        accuracy: 0.72 + (i % 5) * 0.05,
      );
    });
  }

  @override
  Future<CoachQuotaStatus> getCoachQuota() async => const CoachQuotaStatus(
        limit: 10,
        used: 3,
        remaining: 7,
        resetsAt: '2026-01-02T00:00:00Z',
        enabled: true,
        llmConfigured: true,
        sttConfigured: false,
        ttsConfigured: false,
      );

  @override
  Future<List<CoachScenario>> listCoachScenarios(String locale) async => const [
        CoachScenario(
          id: 'promo_standup',
          source: 'preset',
          category: 'engineering',
          title: 'Daily Standup',
          description: 'Give your team a quick progress update',
          persona: CoachPersona(
            name: 'Alex',
            role: 'Tech Lead',
            locale: 'en-US',
            tone: 'friendly',
          ),
          setting: 'meeting',
          openingLine: 'Morning! How is the feature going?',
          focusPoints: ['state progress', 'raise blockers'],
          difficulty: 'core',
          maxTurns: 10,
        ),
      ];

  @override
  Future<CardProgress> upsertCardProgress(
    String cardId, {
    required String srsStatus,
    required int interval,
    required int repetitions,
    required double easeFactor,
    required String dueDate,
    String? lastReviewedAt,
  }) async {
    return CardProgress(
      id: 'progress_$cardId',
      ownerUserId: PromoSeed.userId,
      cardId: cardId,
      srsStatus: srsStatus,
      interval: interval,
      repetitions: repetitions,
      easeFactor: easeFactor,
      dueDate: dueDate,
      lastReviewedAt: lastReviewedAt,
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    );
  }

  @override
  Future<void> createReviewLog({
    required String cardId,
    required String deckId,
    required String rating,
    int? timeMs,
  }) async {}

  @override
  Future<UserSettings> fetchUserSettings() async => const UserSettings();

  @override
  Future<UserSettings> saveUserSettings(UserSettings settings) async =>
      settings;
}

/// 同步闪烁层：由 `MaterialApp.builder` 包裹，显示一帧纯洋红用于录屏对齐。
class PromoFlash {
  PromoFlash._();

  static final ValueNotifier<bool> visible = ValueNotifier<bool>(false);

  static Widget wrap(Widget child) {
    return ValueListenableBuilder<bool>(
      valueListenable: visible,
      builder: (context, show, _) {
        if (!show) return child;
        return Stack(
          children: [
            child,
            const Positioned.fill(
              child: ColoredBox(color: Color(0xFFFF00FF)),
            ),
          ],
        );
      },
    );
  }
}

/// 时间线记录：落到 `<Documents>/promo-timeline.json`。
class PromoTimeline {
  PromoTimeline._();

  static DateTime? _origin;
  static DateTime? _syncAt;
  static final List<Map<String, Object?>> _events = [];

  /// 同步闪光的 Unix 时间戳（秒）：录屏脚本可用它估算 syncVideoTime，
  /// 不依赖 ffmpeg 逐帧扫描。
  static double? get syncAtSeconds =>
      _syncAt == null ? null : _syncAt!.millisecondsSinceEpoch / 1000;

  static void start() {
    _origin = DateTime.now();
    _syncAt = _origin;
    _events
      ..clear()
      ..add({'t': 0.0, 'kind': 'mark', 'x': 0, 'y': 0, 'label': 'sync'});
  }

  static void mark(String label) {
    _events.add({
      't': _now(),
      'kind': 'mark',
      'x': 0,
      'y': 0,
      'label': label,
    });
  }

  static void tap(Offset globalPosition, String label) {
    _events.add({
      't': _now(),
      'kind': 'tap',
      'x': globalPosition.dx,
      'y': globalPosition.dy,
      'label': label,
    });
  }

  static double _now() {
    final origin = _origin;
    if (origin == null) return 0;
    return DateTime.now().difference(origin).inMilliseconds / 1000;
  }

  static Future<void> write(String sceneId, double duration) async {
    try {
      final dir = await getApplicationDocumentsDirectory();
      final file = File('${dir.path}/promo-timeline.json');
      await file.writeAsString(jsonEncode({
        'scene': sceneId,
        'duration': duration,
        'syncAt': _syncAt == null ? null : _syncAt!.millisecondsSinceEpoch / 1000,
        'events': _events,
      }));
    } catch (error) {
      debugPrint('promo: timeline write failed: $error');
    }
  }
}

/// 演示导演：等首页 → 闪同步帧 → 跑脚本 → 写时间线。
class PromoDirector {
  PromoDirector._();

  static final PromoDirector instance = PromoDirector._();

  bool _running = false;

  Future<void> run() async {
    if (!PromoSession.instance.active || _running) return;
    _running = true;
    final sceneId = PromoSession.instance.sceneId!;
    final scene = PromoScenes.byId(sceneId)!;
    try {
      // 等首页内容渲染完成（开始学习按钮出现）
      await waitFor(() => findByText(tr('startStudy')), timeout: 20);
      await Future<void>.delayed(const Duration(milliseconds: 400));

      // 闪一帧洋红，作为录屏同步点
      PromoFlash.visible.value = true;
      await Future<void>.delayed(const Duration(milliseconds: 50));
      PromoFlash.visible.value = false;
      await Future<void>.delayed(const Duration(milliseconds: 100));

      PromoTimeline.start();
      await scene.script(this);
      final elapsed = PromoTimeline._now();
      PromoTimeline.mark('done');
      await PromoTimeline.write(sceneId, elapsed);
    } catch (error) {
      PromoTimeline.mark('error: $error');
      await PromoTimeline.write(sceneId, PromoTimeline._now());
      debugPrint('promo: $sceneId failed: $error');
    }
  }
}

// ==================== 场景脚本 ====================

Future<void> _home(PromoDirector d) async {
  await d.wait(3);
}

Future<void> _study(PromoDirector d) async {
  await d.wait(0.8);
  await d.tapText(tr('startStudy'), 'startStudy');
  await d.waitFor(() => findByText(tr('flipHint')), timeout: 8);
  await d.wait(1.0);
  await d.tapText(tr('flipHint'), 'flip');
  await d.waitFor(() => findByText(tr('good')), timeout: 6);
  await d.wait(2.0);
  await d.tapText(tr('good'), 'good');
  await d.wait(0.95);
  await d.tapText(tr('flipHint'), 'flip');
  await d.wait(2.8);
  await d.tapText(tr('easy'), 'easy');
  await d.wait(0.95);
  await d.tapText(tr('flipHint'), 'flip');
  await d.wait(2.35);
  await d.tapText(tr('good'), 'good');
  await d.waitFor(() => findByText(tr('doneTitle')), timeout: 8);
  await d.wait(2.2);
}

Future<void> _stats(PromoDirector d) async {
  await d.wait(0.8);
  await d.tapTooltip(tr('tabStats'), 'tabStats');
  await d.wait(3);
}

Future<void> _coach(PromoDirector d) async {
  await d.wait(0.8);
  await d.tapTooltip(tr('tabCoach'), 'tabCoach');
  await d.wait(4);
}

Future<void> _podcast(PromoDirector d) async {
  await d.wait(0.8);
  await d.tapTooltip(tr('tabPodcast'), 'tabPodcast');
  await d.wait(4);
}

Future<void> _settings(PromoDirector d) async {
  await d.wait(0.8);
  await d.tapTooltip(tr('tabSettings'), 'tabSettings');
  await d.wait(3);
}

Future<void> _full(PromoDirector d) async {
  await d.wait(1.5);
  await d.tapText(tr('startStudy'), 'startStudy');
  await d.waitFor(() => findByText(tr('flipHint')), timeout: 8);
  await d.wait(1.0);
  await d.tapText(tr('flipHint'), 'flip');
  await d.waitFor(() => findByText(tr('good')), timeout: 6);
  await d.wait(1.2);
  await d.tapText(tr('good'), 'good');
  await d.wait(1.0);
  await d.tapText(tr('flipHint'), 'flip');
  await d.wait(1.0);
  await d.tapText(tr('easy'), 'easy');
  await d.wait(1.0);
  await d.tapText(tr('flipHint'), 'flip');
  await d.wait(1.0);
  await d.tapText(tr('good'), 'good');
  await d.waitFor(() => findByText(tr('doneTitle')), timeout: 8);
  await d.wait(2.0);
  await d.tapBack('back');
  await d.waitFor(() => findByText(tr('startStudy')), timeout: 8);
  await d.wait(0.8);
  await d.tapTooltip(tr('tabStats'), 'tabStats');
  await d.wait(3);
  await d.tapTooltip(tr('tabCoach'), 'tabCoach');
  await d.wait(3);
  await d.tapTooltip(tr('tabHome'), 'tabHome');
  await d.wait(1);
}

// ==================== 查找与注入触摸 ====================

extension PromoDirectorActions on PromoDirector {
  Future<void> wait(double seconds) =>
      Future<void>.delayed(Duration(milliseconds: (seconds * 1000).round()));

  Future<Element> waitFor(Element? Function() find, {double timeout = 10}) async {
    final end = DateTime.now().add(Duration(milliseconds: (timeout * 1000).round()));
    while (DateTime.now().isBefore(end)) {
      final element = find();
      if (element != null && _isVisible(element)) return element;
      await Future<void>.delayed(const Duration(milliseconds: 100));
    }
    throw StateError('promo: element not found within ${timeout}s');
  }

  Future<bool> tapText(String text, String label) async {
    final element = findPumpAndSettleText(text);
    if (element == null) {
      PromoTimeline.mark('missing:$label');
      return false;
    }
    return _tapElement(element, label);
  }

  Future<bool> tapTooltip(String message, String label) async {
    final element = findByTooltip(message);
    if (element == null) {
      PromoTimeline.mark('missing:$label');
      return false;
    }
    return _tapElement(element, label);
  }

  Future<bool> tapBack(String label) async {
    final element = findByWidget<BackCircleButton>();
    if (element == null) return false;
    return _tapElement(element, label);
  }
}

Element? findPumpAndSettleText(String text) => findByText(text);

int _nextPointer = 9000;

Future<bool> _tapElement(Element element, String label) async {
  final renderObject = element.renderObject;
  if (renderObject is! RenderBox || !renderObject.hasSize) return false;
  final center = renderObject.localToGlobal(renderObject.size.center(Offset.zero));
  final pointer = _nextPointer++;
  PromoTimeline.tap(center, label);
  WidgetsBinding.instance.handlePointerEvent(
    PointerDownEvent(
      pointer: pointer,
      position: center,
      kind: PointerDeviceKind.touch,
    ),
  );
  await Future<void>.delayed(const Duration(milliseconds: 70));
  WidgetsBinding.instance.handlePointerEvent(
    PointerUpEvent(
      pointer: pointer,
      position: center,
      kind: PointerDeviceKind.touch,
    ),
  );
  await Future<void>.delayed(const Duration(milliseconds: 120));
  return true;
}

bool _isVisible(Element element) {
  final renderObject = element.renderObject;
  if (renderObject is! RenderBox || !renderObject.hasSize) return false;
  if (!renderObject.attached) return false;
  return renderObject.size.width > 0 && renderObject.size.height > 0;
}

Iterable<Element> _allElements() sync* {
  final root = WidgetsBinding.instance.rootElement;
  if (root == null) return;
  final stack = <Element>[root];
  while (stack.isNotEmpty) {
    final element = stack.removeLast();
    yield element;
    element.visitChildren(stack.add);
  }
}

Element? findByText(String text) {
  for (final element in _allElements()) {
    final widget = element.widget;
    if (widget is Text && (widget.data == text)) {
      if (_isVisible(element)) return element;
    }
  }
  return null;
}

Element? findByTooltip(String message) {
  for (final element in _allElements()) {
    final widget = element.widget;
    if (widget is Tooltip && widget.message == message) {
      if (_isVisible(element)) return element;
    }
  }
  return null;
}

Element? findByWidget<T extends Widget>() {
  for (final element in _allElements()) {
    if (element.widget is T && _isVisible(element)) return element;
  }
  return null;
}

/// 供测试使用：重置会话状态。
@visibleForTesting
void resetPromoForTest() {
  PromoSession.instance
    ..active = false
    ..sceneId = null;
  PromoFlash.visible.value = false;
  PromoTimeline._events.clear();
  PromoTimeline._origin = null;
}
