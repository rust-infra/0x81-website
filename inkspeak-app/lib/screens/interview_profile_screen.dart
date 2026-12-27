import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/coach_storage.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/page_transitions.dart';
import '../core/models.dart';
import '../widgets/coach_ui.dart';
import '../widgets/common.dart';
import 'coach_session_screen.dart';
import 'interview_materials_screen.dart';

class InterviewProfileScreen extends StatefulWidget {
  const InterviewProfileScreen({
    super.key,
    required this.kind,
    required this.initialProfile,
    this.interviewerId,
  });

  final String kind;
  final String initialProfile;
  final String? interviewerId;

  @override
  State<InterviewProfileScreen> createState() => _InterviewProfileScreenState();
}

class _InterviewProfileScreenState extends State<InterviewProfileScreen> {
  late final TextEditingController _controller;
  CoachScenario? _interviewer;

  @override
  void initState() {
    super.initState();
    _controller = TextEditingController(text: widget.initialProfile);
    _loadInterviewer();
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  Future<void> _loadInterviewer() async {
    try {
      final items = await context
          .read<InkApi>()
          .listCoachScenarios(context.localeController.code);
      if (!mounted) return;
      final id = widget.interviewerId ?? 'interview_behavioral';
      for (final item in items) {
        if (item.id == id) {
          setState(() => _interviewer = item);
          break;
        }
      }
    } catch (_) {}
  }

  Future<void> _start() async {
    final profile = _controller.text.trim();
    if (profile.isEmpty) return;
    final now = DateTime.now();
    await CoachStorage.saveInterviewProfile(
      InterviewProfileRecord(
        id: 'profile_${widget.kind}_${now.millisecondsSinceEpoch}',
        kind: widget.kind,
        profile: profile,
        updatedAt: now.toIso8601String(),
      ),
    );
    if (!mounted) return;
    showToast(context, tr('saved'));
    await Navigator.of(context).push(
      CozyPageRoute(
        builder: (_) => CoachSessionScreen(
          scenarioId: widget.interviewerId ?? 'interview_behavioral',
          interviewKind: widget.kind,
          interviewProfile: profile,
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final edited = _controller.text != widget.initialProfile;
    final interviewer = _interviewer;
    return Scaffold(
      backgroundColor: c.paper,
      body: SafeArea(
        child: Column(
          children: [
            CozyHeader(
              title: tr('coachProfileTitle'),
              onBack: () => Navigator.of(context).maybePop(),
              right: CozyTextAction(
                label: tr('coachRegenerate'),
                color: c.inkMuted,
                onTap: () {
                  Navigator.of(context).pushReplacement(
                    CozyPageRoute(
                      builder: (_) => InterviewMaterialsScreen(
                        kind: widget.kind,
                        interviewerId: widget.interviewerId,
                        initialText: _controller.text,
                      ),
                    ),
                  );
                },
              ),
            ),
            Expanded(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(16, 0, 16, 24),
                children: [
                  CozyNotice(
                    tone: CozyTone.sage,
                    icon: Icons.check_circle_outline_rounded,
                    title: tr('coachProfileGenerated'),
                    body: tr('coachProfileUseOnly'),
                  ),
                  const SizedBox(height: 12),
                  Container(
                    clipBehavior: Clip.antiAlias,
                    decoration: BoxDecoration(
                      color: c.card,
                      borderRadius: BorderRadius.circular(20),
                      border: Border.all(color: c.cardBorder),
                      boxShadow: [
                        BoxShadow(
                          color: c.shadow.withOpacity(c.shadowOpacity * 0.4),
                          blurRadius: 14,
                          offset: const Offset(0, 6),
                        ),
                      ],
                    ),
                    child: TextField(
                      controller: _controller,
                      onChanged: (_) => setState(() {}),
                      maxLines: null,
                      minLines: 14,
                      maxLength: 3000,
                      keyboardType: TextInputType.multiline,
                      textAlignVertical: TextAlignVertical.top,
                      decoration: const InputDecoration(
                        counterText: '',
                        filled: false,
                        border: InputBorder.none,
                        enabledBorder: InputBorder.none,
                        focusedBorder: InputBorder.none,
                        contentPadding: EdgeInsets.all(14),
                      ),
                      style: TextStyle(
                        fontSize: 14,
                        height: 1.55,
                        color: c.ink,
                      ),
                    ),
                  ),
                  const SizedBox(height: 7),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      Row(
                        children: [
                          Container(
                            width: 7,
                            height: 7,
                            decoration: BoxDecoration(
                              color: edited ? c.amberDeep : c.sageDeep,
                              shape: BoxShape.circle,
                            ),
                          ),
                          const SizedBox(width: 6),
                          Text(
                            edited ? tr('coachEdited') : tr('saved'),
                            style: TextStyle(
                              fontSize: 10.5,
                              fontWeight: FontWeight.w800,
                              color: edited ? c.amberDeep : c.sageDeep,
                            ),
                          ),
                        ],
                      ),
                      Text(
                        '${_controller.text.length} / 3000',
                        style: TextStyle(
                          fontSize: 10.5,
                          fontWeight: FontWeight.w700,
                          color: c.inkMuted,
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 10),
                  Container(
                    padding: const EdgeInsets.all(12),
                    decoration: BoxDecoration(
                      color: c.cardAlt,
                      borderRadius: BorderRadius.circular(16),
                      border: Border.all(color: c.cardBorder),
                    ),
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Icon(
                          Icons.info_outline_rounded,
                          size: 14,
                          color: c.inkMuted,
                        ),
                        const SizedBox(width: 7),
                        Expanded(
                          child: Text(
                            tr('coachProfileRisk'),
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
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 10),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  CozyPrimaryButton(
                    label: tr('coachStartInterview'),
                    icon: Icons.arrow_forward_rounded,
                    onTap: _controller.text.trim().isEmpty ? null : _start,
                  ),
                  if (interviewer != null)
                    Padding(
                      padding: const EdgeInsets.only(top: 6),
                      child: Text(
                        tr('coachInterviewerFooter', {
                          'name': interviewer.persona.name,
                          'role': interviewer.persona.role,
                          'locale': interviewer.persona.locale,
                        }),
                        textAlign: TextAlign.center,
                        style: TextStyle(
                          fontSize: 10.5,
                          height: 1.4,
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
    );
  }
}
