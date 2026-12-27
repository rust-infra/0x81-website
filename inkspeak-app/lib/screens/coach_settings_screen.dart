import 'package:flutter/material.dart';

import '../core/coach_storage.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/page_transitions.dart';
import '../core/models.dart';
import '../widgets/coach_ui.dart';
import '../widgets/common.dart';
import 'interview_entry_screen.dart';
import 'speech_settings_screen.dart';

class CoachSettingsScreen extends StatefulWidget {
  const CoachSettingsScreen({super.key});

  @override
  State<CoachSettingsScreen> createState() => _CoachSettingsScreenState();
}

class _CoachSettingsScreenState extends State<CoachSettingsScreen> {
  CoachPrefs _prefs = const CoachPrefs();

  @override
  void initState() {
    super.initState();
    CoachStorage.loadPrefs().then((prefs) {
      if (mounted) setState(() => _prefs = prefs);
    });
  }

  Future<void> _update(CoachPrefs next) async {
    setState(() => _prefs = next);
    await CoachStorage.savePrefs(next);
    if (!mounted) return;
    showToast(context, tr('saved'));
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Scaffold(
      backgroundColor: c.paper,
      body: SafeArea(
        child: Column(
          children: [
            CozyHeader(
              title: tr('coachSettingsTitle'),
              onBack: () => Navigator.of(context).maybePop(),
            ),
            Expanded(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(16, 0, 16, 40),
                children: [
                  CozySectionLabel(tr('coachPageTitle')),
                  CozyGroup(
                    children: [
                      Padding(
                        padding: const EdgeInsets.all(14),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              tr('coachDefaultMode'),
                              style: TextStyle(
                                fontSize: 14,
                                fontWeight: FontWeight.w800,
                                color: c.ink,
                              ),
                            ),
                            const SizedBox(height: 3),
                            Text(
                              tr('coachDefaultModeDesc'),
                              style: TextStyle(
                                fontSize: 11.5,
                                height: 1.5,
                                color: c.inkMuted,
                              ),
                            ),
                            const SizedBox(height: 11),
                            SegmentedControl(
                              options: [
                                (
                                  key: 'feedback',
                                  label: tr('coachFeedbackMode')
                                ),
                                (key: 'immersion', label: tr('coachImmersion')),
                              ],
                              value: _prefs.defaultMode,
                              onChanged: (value) =>
                                  _update(_prefs.copyWith(defaultMode: value)),
                            ),
                          ],
                        ),
                      ),
                      Padding(
                        padding: const EdgeInsets.all(14),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              tr('coachAccentPreference'),
                              style: TextStyle(
                                fontSize: 14,
                                fontWeight: FontWeight.w800,
                                color: c.ink,
                              ),
                            ),
                            const SizedBox(height: 3),
                            Text(
                              tr('coachAccentPreferenceDesc'),
                              style: TextStyle(
                                fontSize: 11.5,
                                height: 1.5,
                                color: c.inkMuted,
                              ),
                            ),
                            const SizedBox(height: 11),
                            ChipSelector(
                              options: const [
                                (key: 'en-US', label: 'en-US'),
                                (key: 'en-GB', label: 'en-GB'),
                                (key: 'en-IN', label: 'en-IN'),
                                (key: 'en-AU', label: 'en-AU'),
                                (key: 'zh-CN', label: 'zh-CN'),
                              ],
                              value: _prefs.accentPreference,
                              onChanged: (value) => _update(
                                _prefs.copyWith(accentPreference: value),
                              ),
                            ),
                          ],
                        ),
                      ),
                      CozyRow(
                        icon: Icons.volume_up_rounded,
                        tone: CozyTone.amber,
                        title: tr('coachAutoPlay'),
                        subtitle: tr('coachAutoPlayDesc'),
                        right: Switch(
                          value: _prefs.autoPlay,
                          onChanged: (value) =>
                              _update(_prefs.copyWith(autoPlay: value)),
                        ),
                      ),
                      CozyRow(
                        icon: Icons.description_outlined,
                        tone: CozyTone.sky,
                        title: tr('coachMaterials'),
                        subtitle: tr('coachManageMaterials'),
                        onTap: () => Navigator.of(context).push(
                          CozyPageRoute(
                            builder: (_) => const InterviewEntryScreen(),
                          ),
                        ),
                      ),
                    ],
                  ),
                  CozySectionLabel(tr('voiceSection')),
                  CozyGroup(
                    children: [
                      Padding(
                        padding: const EdgeInsets.all(14),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              tr('coachVoiceGender'),
                              style: TextStyle(
                                fontSize: 14,
                                fontWeight: FontWeight.w800,
                                color: c.ink,
                              ),
                            ),
                            const SizedBox(height: 3),
                            Text(
                              tr('coachVoiceGenderDesc'),
                              style: TextStyle(
                                fontSize: 11.5,
                                height: 1.5,
                                color: c.inkMuted,
                              ),
                            ),
                            const SizedBox(height: 11),
                            SegmentedControl(
                              options: [
                                (key: 'global', label: tr('coachVoiceGlobal')),
                                (key: 'male', label: tr('coachVoiceMale')),
                                (key: 'female', label: tr('coachVoiceFemale')),
                              ],
                              value: _prefs.coachVoice,
                              onChanged: (value) =>
                                  _update(_prefs.copyWith(coachVoice: value)),
                            ),
                          ],
                        ),
                      ),
                      CozyRow(
                        icon: Icons.graphic_eq_rounded,
                        tone: CozyTone.violet,
                        title: tr('voiceEn'),
                        subtitle: tr('coachVoiceFollowsSettings'),
                        onTap: () => Navigator.of(context).push(
                          CozyPageRoute(
                            builder: (_) =>
                                const SpeechSettingsScreen(scope: 'coach'),
                          ),
                        ),
                      ),
                      CozyRow(
                        icon: Icons.speed_rounded,
                        tone: CozyTone.amber,
                        title: tr('speechRate'),
                        subtitle: tr('coachVoiceFollowsSettings'),
                        onTap: () => Navigator.of(context).push(
                          CozyPageRoute(
                            builder: (_) =>
                                const SpeechSettingsScreen(scope: 'coach'),
                          ),
                        ),
                      ),
                    ],
                  ),
                  Padding(
                    padding: const EdgeInsets.fromLTRB(4, 14, 4, 0),
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Icon(
                          Icons.info_outline_rounded,
                          size: 14,
                          color: c.inkMuted,
                        ),
                        const SizedBox(width: 6),
                        Expanded(
                          child: Text(
                            tr('coachSettingsNote'),
                            style: TextStyle(
                              fontSize: 11.5,
                              height: 1.5,
                              color: c.inkMuted,
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
