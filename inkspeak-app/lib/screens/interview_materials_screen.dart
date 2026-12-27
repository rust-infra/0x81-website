import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/page_transitions.dart';
import '../widgets/coach_ui.dart';
import 'interview_profile_screen.dart';

class InterviewMaterialsScreen extends StatefulWidget {
  const InterviewMaterialsScreen({
    super.key,
    required this.kind,
    this.interviewerId,
    this.initialText,
  });

  final String kind;
  final String? interviewerId;
  final String? initialText;

  @override
  State<InterviewMaterialsScreen> createState() =>
      _InterviewMaterialsScreenState();
}

class _InterviewMaterialsScreenState extends State<InterviewMaterialsScreen> {
  late final TextEditingController _controller;
  bool _busy = false;
  String _error = '';

  @override
  void initState() {
    super.initState();
    _controller = TextEditingController(text: widget.initialText ?? '');
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  Future<void> _generate() async {
    final text = _controller.text.trim();
    if (text.isEmpty || _busy) return;
    setState(() {
      _busy = true;
      _error = '';
    });
    try {
      final profile = await context.read<InkApi>().postInterviewProfile(
            kind: widget.kind,
            text: text,
          );
      if (!mounted) return;
      Navigator.of(context).pushReplacement(
        CozyPageRoute(
          builder: (_) => InterviewProfileScreen(
            kind: widget.kind,
            initialProfile: profile,
            interviewerId: widget.interviewerId,
          ),
        ),
      );
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _error = error.toString().isEmpty
            ? tr('coachProfileFailed')
            : error.toString();
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final canGenerate = !_busy && _controller.text.trim().isNotEmpty;
    return Scaffold(
      backgroundColor: c.paper,
      body: SafeArea(
        child: Column(
          children: [
            CozyHeader(
              title: tr('coachConfirmMaterial'),
              onBack: () => Navigator.of(context).maybePop(),
            ),
            Expanded(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(16, 0, 16, 24),
                children: [
                  Padding(
                    padding: const EdgeInsets.fromLTRB(2, 0, 2, 8),
                    child: Row(
                      children: [
                        Container(
                          width: 6,
                          height: 6,
                          decoration: BoxDecoration(
                            color: c.accent,
                            shape: BoxShape.circle,
                          ),
                        ),
                        const SizedBox(width: 7),
                        Expanded(
                          child: Text(
                            tr('coachPasteDesc'),
                            style: TextStyle(
                              fontSize: 11.5,
                              color: c.inkMuted,
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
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
                      minLines: 12,
                      maxLength: 20000,
                      keyboardType: TextInputType.multiline,
                      textAlignVertical: TextAlignVertical.top,
                      decoration: InputDecoration(
                        hintText: tr('coachPastePlaceholder'),
                        counterText: '',
                        filled: false,
                        border: InputBorder.none,
                        enabledBorder: InputBorder.none,
                        focusedBorder: InputBorder.none,
                        contentPadding: const EdgeInsets.all(14),
                      ),
                      style: TextStyle(
                        fontSize: 14,
                        height: 1.55,
                        color: c.ink,
                      ),
                    ),
                  ),
                  if (_error.isNotEmpty)
                    CozyNotice(
                      tone: CozyTone.terra,
                      icon: Icons.error_outline_rounded,
                      title: tr('coachProfileFailed'),
                      body: _error,
                      margin: const EdgeInsets.only(top: 12),
                    ),
                ],
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 10),
              child: CozyPrimaryButton(
                label: _busy
                    ? tr('coachRecognizeLoading')
                    : tr('coachGenerateProfile'),
                busy: _busy,
                onTap: canGenerate ? _generate : null,
                icon: _busy ? null : Icons.auto_awesome_rounded,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
