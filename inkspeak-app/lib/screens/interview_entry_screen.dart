import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/coach_storage.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/theme.dart';
import '../widgets/coach_ui.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import 'coach_session_screen.dart';
import 'interview_materials_screen.dart';
import 'interview_profile_screen.dart';

const _interviewIds = [
  'interview_behavioral',
  'interview_screening',
  'interview_technical',
];

class InterviewEntryScreen extends StatefulWidget {
  const InterviewEntryScreen({super.key});

  @override
  State<InterviewEntryScreen> createState() => _InterviewEntryScreenState();
}

class _InterviewEntryScreenState extends State<InterviewEntryScreen> {
  List<CoachScenario> _interviewers = const [];
  List<InterviewProfileRecord> _profiles = const [];
  String _selected = 'interview_behavioral';
  bool _loading = true;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final api = context.read<InkApi>();
    final locale = context.localeController.code;
    List<CoachScenario> scenarios;
    try {
      scenarios = await api.listCoachScenarios(locale);
    } catch (_) {
      scenarios = const [];
    }
    final profiles = await CoachStorage.loadInterviewProfiles();
    if (!mounted) return;
    setState(() {
      _interviewers = scenarios
          .where((scenario) => _interviewIds.contains(scenario.id))
          .toList();
      _profiles = profiles;
      _loading = false;
    });
  }

  InterviewProfileRecord? get _resume {
    for (final profile in _profiles) {
      if (profile.kind == 'resume') return profile;
    }
    return null;
  }

  InterviewProfileRecord? get _job {
    for (final profile in _profiles) {
      if (profile.kind == 'job') return profile;
    }
    return null;
  }

  Future<void> _openMaterials(String kind) async {
    await Navigator.of(context).push(
      CozyPageRoute(
        builder: (_) => InterviewMaterialsScreen(
          kind: kind,
          interviewerId: _selected,
        ),
      ),
    );
    _load();
  }

  Future<void> _openProfile(String kind, InterviewProfileRecord profile) async {
    await Navigator.of(context).push(
      CozyPageRoute(
        builder: (_) => InterviewProfileScreen(
          kind: kind,
          initialProfile: profile.profile,
          interviewerId: _selected,
        ),
      ),
    );
    _load();
  }

  Future<void> _chooseSource(String kind) async {
    final existing = kind == 'resume' ? _resume : _job;
    if (existing != null) {
      await _openProfile(kind, existing);
      return;
    }
    final source = await showModalBottomSheet<String>(
      context: context,
      isScrollControlled: true,
      builder: (sheetContext) {
        final c = sheetContext.ink;
        Widget option(
          String key,
          IconData icon,
          CozyTone tone,
          String title,
          String desc,
        ) {
          final tint = cozyToneColors(c, tone);
          return CozyPressable(
            onTap: () => Navigator.of(sheetContext).pop(key),
            scaleTo: 0.99,
            semanticLabel: title,
            child: Padding(
              padding: const EdgeInsets.symmetric(vertical: 11),
              child: Row(
                children: [
                  Container(
                    width: 36,
                    height: 36,
                    alignment: Alignment.center,
                    decoration: BoxDecoration(
                      color: tint.bg,
                      borderRadius: BorderRadius.circular(12),
                    ),
                    child: Icon(icon, color: tint.stamp, size: 18),
                  ),
                  const SizedBox(width: 11),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          title,
                          style: TextStyle(
                            fontSize: 13.5,
                            fontWeight: FontWeight.w800,
                            color: c.ink,
                          ),
                        ),
                        const SizedBox(height: 2),
                        Text(
                          desc,
                          style: TextStyle(
                            fontSize: 11.5,
                            height: 1.4,
                            color: c.inkMuted,
                          ),
                        ),
                      ],
                    ),
                  ),
                  Icon(
                    Icons.chevron_right_rounded,
                    size: 18,
                    color: c.inkMuted,
                  ),
                ],
              ),
            ),
          );
        }

        return SafeArea(
          top: false,
          child: Padding(
            padding: const EdgeInsets.fromLTRB(16, 10, 16, 24),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Center(
                  child: Container(
                    width: 42,
                    height: 4,
                    decoration: BoxDecoration(
                      color: c.divider,
                      borderRadius: BorderRadius.circular(2),
                    ),
                  ),
                ),
                const SizedBox(height: 14),
                Text(
                  kind == 'job' ? tr('coachAddJob') : tr('coachAddResume'),
                  style: serifText(
                    fontSize: 18,
                    fontWeight: FontWeight.w800,
                    color: c.ink,
                  ),
                ),
                const SizedBox(height: 2),
                option(
                  'paste',
                  Icons.edit_note_rounded,
                  CozyTone.amber,
                  tr('coachPasteText'),
                  tr('coachPasteDesc'),
                ),
                option(
                  'camera',
                  Icons.photo_camera_outlined,
                  CozyTone.terra,
                  tr('coachCamera'),
                  tr('coachCameraDesc'),
                ),
                option(
                  'library',
                  Icons.photo_library_outlined,
                  CozyTone.sky,
                  tr('coachGallery'),
                  tr('coachGalleryDesc'),
                ),
                option(
                  'document',
                  Icons.description_outlined,
                  CozyTone.violet,
                  tr('coachFile'),
                  tr('coachFileDesc'),
                ),
                const SizedBox(height: 10),
                CozySecondaryButton(
                  label: tr('cancel'),
                  onTap: () => Navigator.of(sheetContext).pop(),
                ),
              ],
            ),
          ),
        );
      },
    );
    if (source == null || !mounted) return;
    if (source == 'paste') {
      await _openMaterials(kind);
    } else {
      showToast(context, tr('coachNativeImportUnavailable'));
    }
  }

  Future<void> _start() async {
    final resume = _resume;
    if (resume == null) {
      await _chooseSource('resume');
      return;
    }
    final job = _job;
    final profile = job != null && job.profile.isNotEmpty
        ? '[RESUME PROFILE]\n${resume.profile}\n\n[JOB PROFILE]\n${job.profile}'
        : resume.profile;
    if (!mounted) return;
    await Navigator.of(context).push(
      CozyPageRoute(
        builder: (_) => CoachSessionScreen(
          scenarioId: _selected,
          interviewKind: job != null ? 'resume_job' : 'resume',
          interviewProfile: profile,
        ),
      ),
    );
    if (mounted) _load();
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final resume = _resume;
    final job = _job;
    return Scaffold(
      backgroundColor: c.paper,
      body: SafeArea(
        child: Column(
          children: [
            CozyHeader(
              title: tr('coachInterviewTitle'),
              onBack: () => Navigator.of(context).maybePop(),
            ),
            Expanded(
              child: CozySwitcher(
                duration: const Duration(milliseconds: 280),
                fit: StackFit.expand,
                child: _loading
                    ? const LoadingView(key: ValueKey('interview-loading'))
                    : ListView(
                        key: const ValueKey('interview-content'),
                        padding: const EdgeInsets.fromLTRB(16, 0, 16, 24),
                        children: [
                          CozyNotice(
                            tone: CozyTone.amber,
                            icon: Icons.auto_awesome_rounded,
                            title: tr('coachInterviewIntro'),
                            body: tr('coachReminder'),
                          ),
                          CozySectionLabel(tr('coachChooseInterviewer')),
                          if (_interviewers.isEmpty)
                            Container(
                              padding: const EdgeInsets.symmetric(
                                vertical: 20,
                                horizontal: 16,
                              ),
                              decoration: BoxDecoration(
                                color: c.card,
                                borderRadius: BorderRadius.circular(20),
                                border: Border.all(color: c.cardBorder),
                              ),
                              child: Text(
                                tr('coachLoadFailed'),
                                textAlign: TextAlign.center,
                                style: TextStyle(
                                  fontSize: 12.5,
                                  color: c.inkMuted,
                                ),
                              ),
                            )
                          else
                            CozyGroup(
                              children: [
                                for (final interviewer in _interviewers)
                                  CozyRow(
                                    icon: Icons.person_outline_rounded,
                                    tone: CozyTone.sky,
                                    selected: _selected == interviewer.id,
                                    showChevron: false,
                                    title: interviewer.title,
                                    subtitle: interviewer.description,
                                    meta:
                                        '${interviewer.persona.name} · ${interviewer.persona.locale}',
                                    badge: _selected == interviewer.id
                                        ? tr('coachSelected')
                                        : null,
                                    badgeTone: CozyTone.sage,
                                    onTap: () => setState(
                                      () => _selected = interviewer.id,
                                    ),
                                  ),
                              ],
                            ),
                          CozySectionLabel(tr('coachMaterials')),
                          CozyGroup(
                            children: [
                              CozyRow(
                                icon: Icons.description_outlined,
                                tone: CozyTone.amber,
                                title: resume != null
                                    ? tr('coachMyResume')
                                    : tr('coachAddResume'),
                                subtitle: resume != null
                                    ? tr('coachProfileTitle')
                                    : tr('coachPasteText'),
                                meta: resume != null
                                    ? tr('coachProfileChars', {
                                        'count': resume.profile.length,
                                      })
                                    : null,
                                onTap: () => _chooseSource('resume'),
                              ),
                              CozyRow(
                                icon: Icons.add_rounded,
                                tone: CozyTone.sage,
                                title: job != null
                                    ? tr('coachJob')
                                    : tr('coachAddJob'),
                                subtitle: job != null
                                    ? tr('coachChars', {
                                        'count': job.profile.length,
                                      })
                                    : tr('coachPasteText'),
                                onTap: () => _chooseSource('job'),
                              ),
                            ],
                          ),
                          Padding(
                            padding: const EdgeInsets.fromLTRB(4, 10, 4, 0),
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
                                    '${tr('coachMaterialHint')} ${tr('coachMaterialLocalOnly')}',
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
            ),
            if (!_loading)
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 8, 16, 10),
                child: CozyPrimaryButton(
                  label: tr('coachStartInterview'),
                  icon: Icons.arrow_forward_rounded,
                  onTap: _start,
                ),
              ),
          ],
        ),
      ),
    );
  }
}
