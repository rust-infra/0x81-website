import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/context_ext.dart';
import '../core/controllers.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/speech_service.dart';
import '../core/speech_settings.dart';
import '../core/storage.dart';
import '../core/theme.dart';
import '../core/voices.dart';
import '../widgets/common.dart';
import '../widgets/home_diorama.dart';
import 'coach_history_screen.dart';
import 'coach_settings_screen.dart';
import 'speech_settings_screen.dart';

class SettingsScreen extends StatefulWidget {
  const SettingsScreen({super.key});

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  List<VoiceOption> _systemVoices = const [];
  DateTime? _lastSync;
  String? _voicePicker;
  bool _serverTtsConfigured = false;

  @override
  void initState() {
    super.initState();
    _loadSystemVoices();
    SettingsSyncStore.loadLastSync().then((value) {
      if (mounted) setState(() => _lastSync = value);
    });
    WidgetsBinding.instance.addPostFrameCallback((_) => _applyRemoteDefaults());
    WidgetsBinding.instance.addPostFrameCallback((_) => _loadServerTts());
  }

  Future<void> _loadServerTts() async {
    if (!mounted) return;
    try {
      final quota = await context.read<InkApi>().getCoachQuota();
      if (!mounted) return;
      setState(() => _serverTtsConfigured = quota.ttsConfigured);
    } catch (_) {
      // 未登录或后端不可达时保持 false，设置页照常展示。
    }
  }

  Future<void> _loadSystemVoices() async {
    final voices = await SpeechService.instance.getSystemVoices();
    if (!mounted) return;
    setState(() => _systemVoices = voices);
  }

  Future<void> _applyRemoteDefaults() async {
    if (!mounted) return;
    final api = context.read<InkApi>();
    final localeController = context.read<LocaleController>();
    final themeController = context.read<ThemeController>();
    final speechController = context.read<SpeechController>();
    try {
      final remote = await api.fetchUserSettings();
      final themeStored = await AppStorage.getString('app_theme');
      final speechStored = await AppStorage.getString('speech_settings');
      if (!mounted) return;
      if (remote.language != null && remote.language!.isNotEmpty) {
        await localeController.setLanguageCode(remote.language!);
      }
      if (themeStored == null && remote.theme != null) {
        await themeController.setTheme(themeNameFrom(remote.theme));
      }
      if (speechStored == null &&
          (remote.speechProvider != null ||
              remote.speechSpeed != null ||
              remote.autoPlay != null)) {
        final local = speechController.settings;
        await speechController.update(
          local.copyWith(
            provider: remote.speechProvider ?? local.provider,
            speechVoice: remote.speechVoice ?? local.speechVoice,
            speechZhVoice: remote.speechZhVoice ?? local.speechZhVoice,
            speechModel: remote.speechModel ?? local.speechModel,
            speechSpeed: remote.speechSpeed ?? local.speechSpeed,
            autoPlay: remote.autoPlay ?? local.autoPlay,
          ),
        );
      }
    } catch (_) {
      // Remote defaults are optional.
    }
  }

  Future<void> _syncToBackend() async {
    final api = context.read<InkApi>();
    final themeController = context.read<ThemeController>();
    final locale = context.read<LocaleController>();
    final speech = context.read<SpeechController>().settings;
    try {
      await api.saveUserSettings(
        UserSettings(
          theme: themeController.name.name,
          language: locale.code,
          speechProvider: speech.provider,
          speechVoice: speech.speechVoice,
          speechZhVoice: speech.speechZhVoice,
          speechModel: speech.speechModel,
          speechSpeed: speech.speechSpeed,
          autoPlay: speech.autoPlay,
        ),
      );
      final now = DateTime.now();
      await SettingsSyncStore.saveLastSync(now);
      if (!mounted) return;
      setState(() => _lastSync = now);
      showToast(context, tr('synced'));
    } catch (error) {
      if (!mounted) return;
      showToast(context, '${tr('syncFailed')}: $error');
    }
  }

  Future<void> _downloadSettings() async {
    final api = context.read<InkApi>();
    final localeController = context.read<LocaleController>();
    final themeController = context.read<ThemeController>();
    final speechController = context.read<SpeechController>();
    try {
      final remote = await api.fetchUserSettings();
      if (!mounted) return;
      if (remote.language != null && remote.language!.isNotEmpty) {
        await localeController.setLanguageCode(remote.language!);
      }
      if (remote.theme != null) {
        await themeController.setTheme(themeNameFrom(remote.theme));
      }
      final local = speechController.settings;
      await speechController.update(
        local.copyWith(
          provider: remote.speechProvider ?? local.provider,
          speechVoice: remote.speechVoice ?? local.speechVoice,
          speechZhVoice: remote.speechZhVoice ?? local.speechZhVoice,
          speechModel: remote.speechModel ?? local.speechModel,
          speechSpeed: remote.speechSpeed ?? local.speechSpeed,
          autoPlay: remote.autoPlay ?? local.autoPlay,
        ),
      );
      if (!mounted) return;
      showToast(context, tr('restored'));
    } catch (error) {
      if (!mounted) return;
      showToast(context, '${tr('syncFailed')}: $error');
    }
  }

  Future<void> _changeLanguage(String code) async {
    final localeController = context.read<LocaleController>();
    final api = context.read<InkApi>();
    await localeController.setLanguageCode(code);
    try {
      await api.saveUserSettings(UserSettings(language: code));
    } catch (_) {}
    if (mounted) showToast(context, tr('saved'));
  }

  Future<void> _clearCache() async {
    final count = await SpeechService.instance.clearAudioCache();
    if (!mounted) return;
    showToast(context, tr('cacheCleared', {'count': count}));
  }

  void _testVoice(String text) {
    SpeechService.instance.speak(
      text,
      onFallback: () {
        if (!mounted) return;
        showToast(context, tr('voiceFallbackHint'));
      },
    );
  }

  Future<void> _resetSpeech() async {
    final controller = context.read<SpeechController>();
    await controller.reset();
    if (!mounted) return;
    showToast(context, tr('saved'));
  }

  Future<void> _updateSpeech(
    SpeechSettings Function(SpeechSettings current) change,
  ) async {
    await context.read<SpeechController>().patch(change);
    if (!mounted) return;
    if (VoiceCatalog.isSystem(
            context.read<SpeechController>().settings.provider) &&
        _systemVoices.isEmpty) {
      _loadSystemVoices();
    }
  }

  String _voiceValue(SpeechSettings speech, bool zh) =>
      VoiceCatalog.currentVoice(speech.provider, speech, zh);

  String _voiceName(SpeechSettings speech, bool zh, String id) =>
      VoiceCatalog.voiceName(speech, zh, id, systemVoices: _systemVoices);

  Future<void> _pickVoice(
      SpeechSettings speech, bool zh, VoiceOption option) async {
    await _updateSpeech(
      (current) =>
          VoiceCatalog.setVoice(current.provider, current, zh, option.id),
    );
    if (mounted) setState(() => _voicePicker = null);
  }

  void _openVoicePicker(String kind) {
    setState(() => _voicePicker = kind);
  }

  Future<void> _openSpeechSettings(String scope) async {
    await Navigator.of(context).push(
      CozyPageRoute(
        builder: (_) => SpeechSettingsScreen(scope: scope),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final themeController = context.watch<ThemeController>();
    final locale = context.watch<LocaleController>();
    final speech = context.watch<SpeechController>().settings;
    final auth = context.watch<AuthController>();
    final user = auth.user;
    final ttsNeedsKey = VoiceCatalog.needsCredential(speech.provider);
    final sttNeedsKey = speech.sttProvider != 'system';
    final sttKeyMissing = speech.sttProvider == 'google-cloud'
        ? speech.googleCloudServiceAccountJson.trim().isEmpty
        : speech.sttProvider == 'gemini'
            ? speech.geminiApiKey.trim().isEmpty
            : false;
    final ttsKeyMissing = VoiceCatalog.ttsCredentialMissing(
      speech,
      serverConfigured: _serverTtsConfigured,
    );
    final showsEnVoice = VoiceCatalog.showsEnVoice(speech.provider);
    final showsZhVoice = VoiceCatalog.showsZhVoice(speech.provider);
    final speed = speech.speechSpeed;

    return Stack(
      children: [
        const Positioned.fill(child: HomeBackdrop()),
        SafeArea(
          bottom: false,
          child: Stack(
            children: [
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Padding(
                    padding: const EdgeInsets.fromLTRB(16, 4, 16, 0),
                    child: ScreenHeader(title: tr('tabSettings')),
                  ),
                  Expanded(
                    child: ListView(
                      padding: const EdgeInsets.fromLTRB(16, 0, 16, 150),
                      children: [
                        SectionLabel(tr('appearance')),
                        InkGroup(
                          children: [
                            Padding(
                              padding:
                                  const EdgeInsets.fromLTRB(14, 12, 14, 14),
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Text(
                                    tr('theme'),
                                    style: TextStyle(
                                      fontSize: 15,
                                      fontWeight: FontWeight.w500,
                                      color: c.ink,
                                    ),
                                  ),
                                  const SizedBox(height: 10),
                                  Row(
                                    children: [
                                      for (final theme in inkThemes)
                                        Expanded(
                                          child: GestureDetector(
                                            onTap: () => themeController
                                                .setTheme(theme.name),
                                            child: Column(
                                              children: [
                                                Container(
                                                  width: 44,
                                                  height: 44,
                                                  alignment: Alignment.center,
                                                  decoration: BoxDecoration(
                                                    color: theme.preview,
                                                    borderRadius:
                                                        BorderRadius.circular(
                                                            12),
                                                    border: Border.all(
                                                      color: themeController
                                                                  .name ==
                                                              theme.name
                                                          ? c.accent
                                                          : c.border,
                                                      width: themeController
                                                                  .name ==
                                                              theme.name
                                                          ? 2
                                                          : 1,
                                                    ),
                                                  ),
                                                  child: themeController.name ==
                                                          theme.name
                                                      ? Icon(
                                                          Icons.check,
                                                          size: 18,
                                                          color: c.accent,
                                                        )
                                                      : null,
                                                ),
                                                const SizedBox(height: 5),
                                                Text(
                                                  tr(theme.labelKey),
                                                  maxLines: 1,
                                                  overflow:
                                                      TextOverflow.ellipsis,
                                                  style: TextStyle(
                                                    fontSize: 11,
                                                    color:
                                                        themeController.name ==
                                                                theme.name
                                                            ? c.accent
                                                            : c.inkMuted,
                                                  ),
                                                ),
                                              ],
                                            ),
                                          ),
                                        ),
                                    ],
                                  ),
                                ],
                              ),
                            ),
                            Padding(
                              padding: const EdgeInsets.all(14),
                              child: Row(
                                children: [
                                  Text(
                                    tr('language'),
                                    style: TextStyle(
                                      fontSize: 15,
                                      fontWeight: FontWeight.w500,
                                      color: c.ink,
                                    ),
                                  ),
                                  const SizedBox(width: 12),
                                  Expanded(
                                    child: SegmentedControl(
                                      options: [
                                        (
                                          key: 'zh-CN',
                                          label: tr('languageChinese')
                                        ),
                                        (
                                          key: 'en',
                                          label: tr('languageEnglish')
                                        ),
                                      ],
                                      value: locale.code,
                                      onChanged: _changeLanguage,
                                    ),
                                  ),
                                ],
                              ),
                            ),
                          ],
                        ),
                        SectionLabel(tr('speechSection')),
                        InkGroup(
                          children: [
                            Padding(
                              padding: const EdgeInsets.all(14),
                              child: Row(
                                children: [
                                  Text(
                                    tr('sttLabel'),
                                    style: TextStyle(
                                      fontSize: 15,
                                      fontWeight: FontWeight.w500,
                                      color: c.ink,
                                    ),
                                  ),
                                  const SizedBox(width: 12),
                                  Expanded(
                                    child: SegmentedControl(
                                      options: [
                                        (key: 'system', label: tr('segSystem')),
                                        (
                                          key: 'google-cloud',
                                          label: tr('segGoogle')
                                        ),
                                        (key: 'gemini', label: tr('segGemini')),
                                      ],
                                      value: speech.sttProvider,
                                      onChanged: (value) => _updateSpeech(
                                        (current) => current.copyWith(
                                            sttProvider: value),
                                      ),
                                    ),
                                  ),
                                ],
                              ),
                            ),
                            if (sttNeedsKey)
                              InkRow(
                                title: tr('sttKeys'),
                                subtitle:
                                    sttKeyMissing ? tr('notConfigured') : null,
                                trailing: Icon(
                                  Icons.chevron_right,
                                  size: 20,
                                  color: sttKeyMissing ? c.accent : c.inkMuted,
                                ),
                                onTap: () => _openSpeechSettings('stt'),
                              ),
                            Padding(
                              padding: const EdgeInsets.all(14),
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Text(
                                    tr('ttsLabel'),
                                    style: TextStyle(
                                      fontSize: 15,
                                      fontWeight: FontWeight.w500,
                                      color: c.ink,
                                    ),
                                  ),
                                  const SizedBox(height: 8),
                                  ChipSelector(
                                    options: [
                                      for (final spec in VoiceCatalog.providers)
                                        (
                                          key: spec.id,
                                          label: tr(spec.labelKey),
                                        ),
                                    ],
                                    value: speech.provider,
                                    onChanged: (value) => _updateSpeech(
                                      (current) =>
                                          current.copyWith(provider: value),
                                    ),
                                  ),
                                ],
                              ),
                            ),
                            if (ttsNeedsKey)
                              InkRow(
                                title: tr('ttsKeys'),
                                subtitle: VoiceCatalog.ttsServerManaged(
                                  speech.provider,
                                  serverConfigured: _serverTtsConfigured,
                                )
                                    ? tr('ttsServerManaged')
                                    : ttsKeyMissing
                                        ? tr('notConfigured')
                                        : null,
                                trailing: Icon(
                                  Icons.chevron_right,
                                  size: 20,
                                  color: ttsKeyMissing ? c.accent : c.inkMuted,
                                ),
                                onTap: () => _openSpeechSettings('tts'),
                              ),
                            if (showsEnVoice)
                              InkRow(
                                title: tr('voiceEn'),
                                trailing: ConstrainedBox(
                                  constraints:
                                      const BoxConstraints(maxWidth: 150),
                                  child: Text(
                                    _voiceName(
                                      speech,
                                      false,
                                      _voiceValue(speech, false),
                                    ),
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                    style: TextStyle(
                                      fontSize: 12.5,
                                      color: c.inkMuted,
                                    ),
                                  ),
                                ),
                                onTap: () => _openVoicePicker('en'),
                              ),
                            if (showsZhVoice)
                              InkRow(
                                title: tr('voiceZh'),
                                trailing: ConstrainedBox(
                                  constraints:
                                      const BoxConstraints(maxWidth: 150),
                                  child: Text(
                                    _voiceName(
                                      speech,
                                      true,
                                      _voiceValue(speech, true),
                                    ),
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                    style: TextStyle(
                                      fontSize: 12.5,
                                      color: c.inkMuted,
                                    ),
                                  ),
                                ),
                                onTap: () => _openVoicePicker('zh'),
                              ),
                            Padding(
                              padding: const EdgeInsets.all(14),
                              child: Row(
                                children: [
                                  Expanded(
                                    child: Text(
                                      tr('speechSpeed'),
                                      style: TextStyle(
                                        fontSize: 15,
                                        fontWeight: FontWeight.w500,
                                        color: c.ink,
                                      ),
                                    ),
                                  ),
                                  _roundButton(
                                    context,
                                    '−',
                                    () => _updateSpeech(
                                      (current) => current.copyWith(
                                        speechSpeed: double.parse(
                                          (speed - 0.1)
                                              .clamp(0.5, 1.5)
                                              .toStringAsFixed(1),
                                        ),
                                      ),
                                    ),
                                  ),
                                  SizedBox(
                                    width: 48,
                                    child: Text(
                                      '${speed.toStringAsFixed(1)}×',
                                      textAlign: TextAlign.center,
                                      style:
                                          TextStyle(fontSize: 15, color: c.ink),
                                    ),
                                  ),
                                  _roundButton(
                                    context,
                                    '＋',
                                    () => _updateSpeech(
                                      (current) => current.copyWith(
                                        speechSpeed: double.parse(
                                          (speed + 0.1)
                                              .clamp(0.5, 1.5)
                                              .toStringAsFixed(1),
                                        ),
                                      ),
                                    ),
                                  ),
                                ],
                              ),
                            ),
                            InkRow(
                              title: tr('autoSpeak'),
                              trailing: Switch(
                                value: speech.autoPlay,
                                onChanged: (value) => _updateSpeech(
                                  (current) =>
                                      current.copyWith(autoPlay: value),
                                ),
                              ),
                            ),
                            InkRow(
                              title: tr('audioCache'),
                              trailing: Switch(
                                value: speech.cacheEnabled,
                                onChanged: (value) => _updateSpeech(
                                  (current) =>
                                      current.copyWith(cacheEnabled: value),
                                ),
                              ),
                            ),
                            Padding(
                              padding: const EdgeInsets.fromLTRB(14, 8, 14, 12),
                              child: Row(
                                children: [
                                  Expanded(
                                    child: _outlinedButton(
                                      context,
                                      tr('voiceTestEn'),
                                      () => _testVoice(
                                          'Hello, this is a voice test.'),
                                    ),
                                  ),
                                  const SizedBox(width: 10),
                                  Expanded(
                                    child: _outlinedButton(
                                      context,
                                      tr('voiceTestZh'),
                                      () => _testVoice('你好，这是语音测试。'),
                                    ),
                                  ),
                                ],
                              ),
                            ),
                          ],
                        ),
                        SectionLabel(tr('coachSettingsTitle')),
                        InkGroup(
                          children: [
                            InkRow(
                              title: tr('coachSettingsTitle'),
                              onTap: () => Navigator.of(context).push(
                                CozyPageRoute(
                                  builder: (_) => const CoachSettingsScreen(),
                                ),
                              ),
                            ),
                            InkRow(
                              title: tr('coachHistoryTitle'),
                              subtitle: tr('coachHistoryDesc'),
                              onTap: () => Navigator.of(context).push(
                                CozyPageRoute(
                                  builder: (_) => const CoachHistoryScreen(),
                                ),
                              ),
                            ),
                          ],
                        ),
                        SectionLabel(tr('account')),
                        InkGroup(
                          children: [
                            if (user != null)
                              Padding(
                                padding: const EdgeInsets.all(14),
                                child: Row(
                                  children: [
                                    Container(
                                      width: 40,
                                      height: 40,
                                      alignment: Alignment.center,
                                      decoration: BoxDecoration(
                                        color: c.accentLight,
                                        shape: BoxShape.circle,
                                      ),
                                      child: Text(
                                        (user.name.isEmpty ? '?' : user.name)
                                            .substring(0, 1)
                                            .toUpperCase(),
                                        style: TextStyle(
                                          fontSize: 16,
                                          fontWeight: FontWeight.w600,
                                          color: c.accent,
                                        ),
                                      ),
                                    ),
                                    const SizedBox(width: 12),
                                    Expanded(
                                      child: Column(
                                        crossAxisAlignment:
                                            CrossAxisAlignment.start,
                                        children: [
                                          Text(
                                            user.name.isEmpty
                                                ? 'User'
                                                : user.name,
                                            maxLines: 1,
                                            overflow: TextOverflow.ellipsis,
                                            style: TextStyle(
                                              fontSize: 15,
                                              fontWeight: FontWeight.w500,
                                              color: c.ink,
                                            ),
                                          ),
                                          if (user.email.isNotEmpty)
                                            Text(
                                              user.email,
                                              maxLines: 1,
                                              overflow: TextOverflow.ellipsis,
                                              style: TextStyle(
                                                fontSize: 12,
                                                color: c.inkMuted,
                                              ),
                                            ),
                                        ],
                                      ),
                                    ),
                                  ],
                                ),
                              ),
                            InkRow(
                              title: tr('logout'),
                              trailing: const SizedBox.shrink(),
                              onTap: () =>
                                  context.read<AuthController>().signOut(),
                            ),
                          ],
                        ),
                        SectionLabel(tr('actionsLabel')),
                        Row(
                          children: [
                            Expanded(
                              child: PrimaryButton(
                                label: tr('uploadSettings'),
                                accent: false,
                                onPressed: _syncToBackend,
                                padding:
                                    const EdgeInsets.symmetric(vertical: 12),
                              ),
                            ),
                            const SizedBox(width: 10),
                            Expanded(
                              child: SecondaryButton(
                                label: tr('downloadSettings'),
                                onPressed: _downloadSettings,
                              ),
                            ),
                          ],
                        ),
                        Padding(
                          padding: const EdgeInsets.only(top: 12),
                          child: Text(
                            '${tr('lastSync')}: ${_lastSync == null ? tr('never') : _lastSync!.toLocal().toString()}',
                            style: TextStyle(fontSize: 12, color: c.inkMuted),
                          ),
                        ),
                        Row(
                          children: [
                            Expanded(
                              child: TextButton(
                                onPressed: _clearCache,
                                child: Text(
                                  tr('clearCache'),
                                  style:
                                      TextStyle(fontSize: 13, color: c.accent),
                                ),
                              ),
                            ),
                            Expanded(
                              child: TextButton(
                                onPressed: _resetSpeech,
                                child: Text(
                                  tr('resetDefaults'),
                                  style: TextStyle(
                                      fontSize: 13, color: c.inkMuted),
                                ),
                              ),
                            ),
                          ],
                        ),
                      ],
                    ),
                  ),
                ],
              ),
              Positioned.fill(
                child: CozySwitcher(
                  duration: const Duration(milliseconds: 280),
                  offset: const Offset(0, 0.06),
                  scale: 1,
                  alignment: Alignment.bottomCenter,
                  fit: StackFit.expand,
                  child: _voicePicker == null
                      ? const SizedBox.shrink(key: ValueKey('voice-none'))
                      : _buildVoicePicker(
                          speech,
                          _voicePicker == 'zh',
                          key: ValueKey('voice-$_voicePicker'),
                        ),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _roundButton(BuildContext context, String label, VoidCallback onTap) {
    final c = context.ink;
    return GestureDetector(
      onTap: onTap,
      child: Container(
        width: 30,
        height: 30,
        alignment: Alignment.center,
        decoration: BoxDecoration(
          shape: BoxShape.circle,
          border: Border.all(color: c.border),
        ),
        child: Text(label, style: TextStyle(color: c.ink, fontSize: 15)),
      ),
    );
  }

  Widget _outlinedButton(
    BuildContext context,
    String label,
    VoidCallback onTap,
  ) {
    final c = context.ink;
    return GestureDetector(
      onTap: onTap,
      child: Container(
        padding: const EdgeInsets.symmetric(vertical: 8),
        alignment: Alignment.center,
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(999),
          border: Border.all(color: c.border),
        ),
        child: Text(
          label,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: c.ink, fontSize: 13),
        ),
      ),
    );
  }

  Widget _buildVoicePicker(SpeechSettings speech, bool zh, {Key? key}) {
    final c = context.ink;
    final options = VoiceCatalog.optionsFor(
      speech,
      zh,
      systemVoices: _systemVoices,
    );
    final current = _voiceValue(speech, zh);
    return GestureDetector(
      key: key,
      onTap: () => setState(() => _voicePicker = null),
      child: Container(
        color: c.shadow.withOpacity(c.isDark ? 0.55 : 0.4),
        alignment: Alignment.bottomCenter,
        child: GestureDetector(
          onTap: () {},
          child: Container(
            constraints: BoxConstraints(
              maxHeight: MediaQuery.of(context).size.height * 0.7,
            ),
            width: double.infinity,
            padding: const EdgeInsets.fromLTRB(24, 20, 24, 28),
            decoration: BoxDecoration(
              color: c.card,
              borderRadius: const BorderRadius.vertical(
                top: Radius.circular(28),
              ),
            ),
            child: SafeArea(
              top: false,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    zh ? tr('voiceZh') : tr('voiceEn'),
                    style: serifText(
                      fontSize: 20,
                      fontWeight: FontWeight.w700,
                      color: c.ink,
                    ),
                  ),
                  const SizedBox(height: 12),
                  Flexible(
                    child: options.isEmpty
                        ? Padding(
                            padding: const EdgeInsets.only(bottom: 6),
                            child: Text(
                              tr('noSystemVoices', {
                                'language':
                                    zh ? tr('languageChinese') : tr('voiceEn'),
                              }),
                              style: TextStyle(
                                fontSize: 12,
                                color: c.inkMuted,
                              ),
                            ),
                          )
                        : ListView(
                            shrinkWrap: true,
                            children: options.map((voice) {
                              final active = voice.id == current;
                              return InkWell(
                                onTap: () => _pickVoice(speech, zh, voice),
                                borderRadius: BorderRadius.circular(10),
                                child: Container(
                                  padding: const EdgeInsets.symmetric(
                                    horizontal: 12,
                                    vertical: 10,
                                  ),
                                  decoration: BoxDecoration(
                                    color: active ? c.tagBg : null,
                                    borderRadius: BorderRadius.circular(10),
                                  ),
                                  child: Row(
                                    children: [
                                      Expanded(
                                        child: Text(
                                          voice.name,
                                          maxLines: 1,
                                          overflow: TextOverflow.ellipsis,
                                          style: TextStyle(
                                            fontSize: 14.5,
                                            fontWeight: FontWeight.w500,
                                            color: c.ink,
                                          ),
                                        ),
                                      ),
                                      const SizedBox(width: 8),
                                      Text(
                                        voice.language,
                                        style: TextStyle(
                                          fontSize: 12,
                                          color: c.inkMuted,
                                        ),
                                      ),
                                    ],
                                  ),
                                ),
                              );
                            }).toList(),
                          ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
