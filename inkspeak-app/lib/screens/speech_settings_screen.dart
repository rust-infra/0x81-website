import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/context_ext.dart';
import '../core/controllers.dart';
import '../core/i18n.dart';
import '../core/page_transitions.dart';
import '../core/speech_settings.dart';
import '../core/voices.dart';
import '../widgets/common.dart';
import '../widgets/home_diorama.dart';

class SpeechSettingsScreen extends StatefulWidget {
  const SpeechSettingsScreen({super.key, this.scope});

  final String? scope;

  @override
  State<SpeechSettingsScreen> createState() => _SpeechSettingsScreenState();
}

class _SpeechSettingsScreenState extends State<SpeechSettingsScreen> {
  final Map<String, TextEditingController> _controllers = {};

  @override
  void dispose() {
    for (final controller in _controllers.values) {
      controller.dispose();
    }
    super.dispose();
  }

  TextEditingController _controller(String key, String initial) =>
      _controllers.putIfAbsent(key, () => TextEditingController(text: initial));

  Future<void> _update(SpeechSettings settings) async {
    await context.read<SpeechController>().update(settings);
    if (!mounted) return;
    setState(() {});
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final speech = context.watch<SpeechController>().settings;
    final sttProvider = speech.sttProvider;
    final ttsProvider = speech.provider;
    final showStt = widget.scope != 'tts';
    final showTts = widget.scope != 'stt';
    final title = widget.scope == 'stt'
        ? tr('sttKeys')
        : widget.scope == 'tts'
            ? tr('ttsKeys')
            : tr('speechSettingsTitle');

    final sttSection = Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        SectionLabel(tr('sttLabel')),
        InkGroup(
          children: [
            if (sttProvider == 'google-cloud') ...[
              Padding(
                padding: const EdgeInsets.fromLTRB(14, 10, 14, 4),
                child: TextField(
                  controller: _controller(
                    'googleCloudServiceAccountJson',
                    speech.googleCloudServiceAccountJson,
                  ),
                  onChanged: (value) => _update(
                    speech.copyWith(googleCloudServiceAccountJson: value),
                  ),
                  minLines: 4,
                  maxLines: 8,
                  autocorrect: false,
                  enableSuggestions: false,
                  decoration: InputDecoration(
                    hintText: tr('googleCloudServiceAccount'),
                  ),
                ),
              ),
              Padding(
                padding: const EdgeInsets.fromLTRB(14, 8, 14, 4),
                child: TextField(
                  controller: _controller(
                    'googleCloudProjectId',
                    speech.googleCloudProjectId,
                  ),
                  onChanged: (value) => _update(
                    speech.copyWith(googleCloudProjectId: value),
                  ),
                  autocorrect: false,
                  enableSuggestions: false,
                  decoration: InputDecoration(
                    hintText: tr('googleCloudProject'),
                  ),
                ),
              ),
              Padding(
                padding: const EdgeInsets.fromLTRB(14, 8, 14, 4),
                child: TextField(
                  controller: _controller(
                    'googleCloudLocation',
                    speech.googleCloudLocation,
                  ),
                  onChanged: (value) => _update(
                    speech.copyWith(googleCloudLocation: value),
                  ),
                  autocorrect: false,
                  enableSuggestions: false,
                  decoration: InputDecoration(
                    hintText: tr('googleCloudLocation'),
                  ),
                ),
              ),
              Padding(
                padding: const EdgeInsets.fromLTRB(14, 8, 14, 4),
                child: TextField(
                  controller: _controller(
                    'googleCloudSttModel',
                    speech.googleCloudSttModel,
                  ),
                  onChanged: (value) => _update(
                    speech.copyWith(googleCloudSttModel: value),
                  ),
                  autocorrect: false,
                  enableSuggestions: false,
                  decoration: InputDecoration(
                    hintText: tr('googleCloudModel'),
                  ),
                ),
              ),
              _hint(tr('googleCloudKeyHint')),
              if (speech.googleCloudServiceAccountJson.trim().isEmpty)
                _hint(tr('googleCloudKeyMissing'), accent: true),
            ] else if (sttProvider == 'gemini') ...[
              Padding(
                padding: const EdgeInsets.fromLTRB(14, 10, 14, 4),
                child: TextField(
                  controller: _controller('geminiApiKey', speech.geminiApiKey),
                  onChanged: (value) =>
                      _update(speech.copyWith(geminiApiKey: value)),
                  obscureText: true,
                  autocorrect: false,
                  enableSuggestions: false,
                  decoration: InputDecoration(hintText: tr('geminiApiKey')),
                ),
              ),
              Padding(
                padding: const EdgeInsets.fromLTRB(14, 8, 14, 4),
                child: TextField(
                  controller: _controller(
                    'geminiSttModel',
                    speech.geminiSttModel,
                  ),
                  onChanged: (value) =>
                      _update(speech.copyWith(geminiSttModel: value)),
                  autocorrect: false,
                  enableSuggestions: false,
                  decoration: InputDecoration(hintText: tr('geminiModel')),
                ),
              ),
              _hint(tr('geminiKeyHint')),
              if (speech.geminiApiKey.trim().isEmpty)
                _hint(tr('geminiKeyMissing'), accent: true),
            ] else
              _hint(tr('currentSttHint')),
          ],
        ),
      ],
    );

    final ttsKey = VoiceCatalog.ttsCredential(speech);
    final ttsSection = Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        SectionLabel(tr('ttsLabel')),
        InkGroup(
          children: [
            if (!VoiceCatalog.needsCredential(ttsProvider))
              _hint(tr('noKeyNeeded'))
            else ...[
              if (VoiceCatalog.isServerManaged(ttsProvider))
                _hint(tr('ttsServerManagedHint')),
              Padding(
                padding: const EdgeInsets.fromLTRB(14, 10, 14, 4),
                child: TextField(
                  controller: _controller('${ttsProvider}_key', ttsKey),
                  onChanged: (value) => _update(
                    VoiceCatalog.withTtsCredential(speech, value),
                  ),
                  obscureText: true,
                  autocorrect: false,
                  enableSuggestions: false,
                  decoration:
                      InputDecoration(hintText: tr('apiKeyPlaceholder')),
                ),
              ),
              if (ttsKey.isEmpty) _hint(tr('apiKeyMissingHint')),
            ],
          ],
        ),
      ],
    );

    return Scaffold(
      backgroundColor: c.paper,
      body: Stack(
        children: [
          const Positioned.fill(child: HomeBackdrop()),
          SafeArea(
            child: Column(
              children: [
                ScreenHeader(
                  title: title,
                  showBack: true,
                  onBack: () => Navigator.of(context).maybePop(),
                ),
                Expanded(
                  child: CozySwitcher(
                    duration: const Duration(milliseconds: 280),
                    fit: StackFit.expand,
                    child: ListView(
                      key: ValueKey(
                          'speech-$sttProvider-$ttsProvider-$showStt-$showTts'),
                      padding: const EdgeInsets.fromLTRB(16, 0, 16, 40),
                      keyboardDismissBehavior:
                          ScrollViewKeyboardDismissBehavior.onDrag,
                      children: [
                        if (showStt) sttSection,
                        if (showTts) ttsSection,
                      ],
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _hint(String text, {bool accent = false}) {
    final c = context.ink;
    return Padding(
      padding: const EdgeInsets.fromLTRB(14, 6, 14, 12),
      child: Text(
        text,
        style: TextStyle(
          fontSize: 12,
          height: 1.45,
          color: accent ? c.accent : c.inkMuted,
        ),
      ),
    );
  }
}
