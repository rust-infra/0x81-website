import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/coach_logic.dart';
import '../core/coach_storage.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../widgets/coach_ui.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';

class CoachEditorScreen extends StatefulWidget {
  const CoachEditorScreen({super.key, this.scenarioId});

  final String? scenarioId;

  @override
  State<CoachEditorScreen> createState() => _CoachEditorScreenState();
}

class _CoachEditorScreenState extends State<CoachEditorScreen> {
  late CoachScenario _scenario;
  final _draftDescriptionController = TextEditingController();
  final _titleController = TextEditingController();
  final _descriptionController = TextEditingController();
  final _nameController = TextEditingController();
  final _roleController = TextEditingController();
  final _openingController = TextEditingController();
  final _focusController = TextEditingController();
  final _maxTurnsController = TextEditingController();
  Map<String, String> _errors = const {};
  bool _busy = false;
  bool _draftGenerated = false;

  @override
  void initState() {
    super.initState();
    _scenario = CoachScenario(
      id: newTurnId().replaceFirst('_', '_custom_'),
      source: 'custom',
      category: 'engineering',
      title: '',
      description: '',
      persona: const CoachPersona(
        name: 'Alex',
        role: 'Teammate',
        locale: 'en-US',
        tone: 'friendly',
      ),
      setting: 'meeting',
      openingLine: '',
      focusPoints: const [],
      difficulty: 'core',
      maxTurns: 8,
    );
    _syncControllers();
    if (widget.scenarioId != null) _loadExisting();
  }

  @override
  void dispose() {
    _draftDescriptionController.dispose();
    _titleController.dispose();
    _descriptionController.dispose();
    _nameController.dispose();
    _roleController.dispose();
    _openingController.dispose();
    _focusController.dispose();
    _maxTurnsController.dispose();
    super.dispose();
  }

  Future<void> _loadExisting() async {
    final items = await CoachStorage.loadCustomScenarios();
    for (final item in items) {
      if (item.id == widget.scenarioId) {
        if (!mounted) return;
        setState(() {
          _scenario = item;
          _draftGenerated = true;
          _syncControllers();
        });
        return;
      }
    }
  }

  void _syncControllers() {
    _titleController.text = _scenario.title;
    _descriptionController.text = _scenario.description;
    _nameController.text = _scenario.persona.name;
    _roleController.text = _scenario.persona.role;
    _openingController.text = _scenario.openingLine;
    _focusController.text = _scenario.focusPoints.join(', ');
    _maxTurnsController.text = '${_scenario.maxTurns}';
  }

  void _apply(CoachScenario next) {
    setState(() {
      _scenario = next;
      _errors = const {};
      _syncControllers();
    });
  }

  void _update(CoachScenario next) {
    setState(() => _scenario = next);
  }

  CoachScenario _withOpeningLine(String value) => CoachScenario(
        id: _scenario.id,
        source: _scenario.source,
        category: _scenario.category,
        title: _scenario.title,
        description: _scenario.description,
        persona: _scenario.persona,
        setting: _scenario.setting,
        openingLine: value,
        openingLineZh: null,
        openingNextLines: null,
        focusPoints: _scenario.focusPoints,
        difficulty: _scenario.difficulty,
        maxTurns: _scenario.maxTurns,
      );

  Future<void> _generate() async {
    final description = _draftDescriptionController.text.trim();
    if (description.isEmpty) return;
    setState(() => _busy = true);
    try {
      final draft = await context.read<InkApi>().draftCoachScenario(
            description: description,
            locale: context.localeController.code,
          );
      if (!mounted) return;
      _apply(draft.copyWith(id: _scenario.id, source: 'custom'));
      setState(() => _draftGenerated = true);
    } catch (_) {
      if (!mounted) return;
      showToast(context, tr('coachDraftFailed'));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _save() async {
    final focusPoints = _focusController.text
        .split(RegExp(r'[,，、]'))
        .map((point) => point.trim())
        .where((point) => point.isNotEmpty)
        .toList();
    final result = validateCoachScenario(
      _scenario.copyWith(
        title: _titleController.text.trim(),
        description: _descriptionController.text.trim(),
        persona: _scenario.persona.copyWith(
          name: _nameController.text.trim(),
          role: _roleController.text.trim(),
        ),
        openingLine: _openingController.text.trim(),
        focusPoints: focusPoints,
        maxTurns:
            int.tryParse(_maxTurnsController.text.trim()) ?? _scenario.maxTurns,
      ),
    );
    if (!result.ok) {
      setState(() => _errors = result.errors);
      showToast(context, tr('coachValidationFailed'));
      return;
    }
    await CoachStorage.saveCustomScenario(result.scenario!);
    if (!mounted) return;
    showToast(context, tr('saved'));
    Navigator.of(context).pop();
  }

  Future<void> _delete() async {
    final id = widget.scenarioId;
    if (id == null) return;
    final ok = await confirmDialog(
      context,
      title: tr('coachDelete'),
      message: _scenario.title,
      confirmLabel: tr('coachDelete'),
      cancelLabel: tr('cancel'),
    );
    if (!ok || !mounted) return;
    await CoachStorage.deleteCustomScenario(id);
    if (!mounted) return;
    showToast(context, tr('saved'));
    Navigator.of(context).pop();
  }

  Widget _field({
    required String label,
    required TextEditingController controller,
    required ValueChanged<String> onChanged,
    String? errorKey,
    int maxLines = 1,
    int? maxLength,
    TextInputType? keyboardType,
  }) {
    final c = context.ink;
    final invalid = errorKey != null && _errors.containsKey(errorKey);
    return Padding(
      padding: const EdgeInsets.only(top: 14),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            label,
            style: TextStyle(
              fontSize: 11,
              fontWeight: FontWeight.w800,
              letterSpacing: 0.2,
              color: c.inkLight,
            ),
          ),
          const SizedBox(height: 6),
          TextField(
            controller: controller,
            onChanged: onChanged,
            maxLines: maxLines,
            maxLength: maxLength,
            keyboardType: keyboardType,
            decoration: InputDecoration(
              counterText: '',
              filled: true,
              fillColor: c.card,
              contentPadding: const EdgeInsets.symmetric(
                horizontal: 14,
                vertical: 12,
              ),
              border: OutlineInputBorder(
                borderRadius: BorderRadius.circular(16),
                borderSide: BorderSide(
                  color: invalid ? c.accent : c.cardBorder,
                ),
              ),
              enabledBorder: OutlineInputBorder(
                borderRadius: BorderRadius.circular(16),
                borderSide: BorderSide(
                  color: invalid ? c.accent : c.cardBorder,
                ),
              ),
              focusedBorder: OutlineInputBorder(
                borderRadius: BorderRadius.circular(16),
                borderSide: BorderSide(color: c.accent, width: 1.4),
              ),
            ),
            style: TextStyle(fontSize: 14, height: 1.45, color: c.ink),
          ),
        ],
      ),
    );
  }

  Widget _selector({
    required String label,
    required List<({String key, String label})> options,
    required String value,
    required ValueChanged<String> onChanged,
  }) {
    return Padding(
      padding: const EdgeInsets.only(top: 14),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            label,
            style: TextStyle(
              fontSize: 11,
              fontWeight: FontWeight.w800,
              letterSpacing: 0.2,
              color: context.ink.inkLight,
            ),
          ),
          const SizedBox(height: 7),
          ChipSelector(options: options, value: value, onChanged: onChanged),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final lang = context.langCode;
    final categoryOptions = [
      (key: 'daily', label: tr('coachCategoryDaily')),
      (key: 'engineering', label: tr('coachCategoryEngineering')),
      (key: 'high_stakes', label: tr('coachCategoryHighStakes')),
    ];
    final toneOptions = [
      (key: 'friendly', label: tr('coachToneFriendly')),
      (key: 'neutral', label: tr('coachToneNeutral')),
      (key: 'direct', label: tr('coachToneDirect')),
      (key: 'challenging', label: tr('coachToneChallenging')),
    ];
    final settingOptions = [
      (key: 'meeting', label: tr('coachSettingMeeting')),
      (key: 'one_on_one', label: tr('coachSettingOneOnOne')),
      (key: 'coffee_chat', label: tr('coachSettingCoffeeChat')),
      (key: 'phone_call', label: tr('coachSettingPhoneCall')),
    ];
    final difficultyOptions = [
      (key: 'easy', label: tr('coachDifficultyEasy')),
      (key: 'core', label: tr('coachDifficultyCore')),
      (key: 'challenge', label: tr('coachDifficultyChallenge')),
    ];

    return Scaffold(
      backgroundColor: c.paper,
      body: SafeArea(
        child: Column(
          children: [
            CozyHeader(
              title: widget.scenarioId == null
                  ? tr('coachNewScenario')
                  : tr('coachEdit'),
              onBack: () => Navigator.of(context).maybePop(),
              right: CozyTextAction(
                label: tr('save'),
                icon: Icons.check_rounded,
                onTap: _save,
              ),
            ),
            Expanded(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(16, 0, 16, 40),
                children: [
                  Container(
                    padding: const EdgeInsets.all(14),
                    decoration: BoxDecoration(
                      color: c.amberSoft,
                      borderRadius: BorderRadius.circular(18),
                      border: Border.all(color: c.noticeBorder),
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          children: [
                            Icon(
                              Icons.auto_awesome_rounded,
                              size: 16,
                              color: c.amberDeep,
                            ),
                            const SizedBox(width: 7),
                            Expanded(
                              child: Text(
                                tr('coachAiDraftTitle'),
                                style: TextStyle(
                                  fontSize: 13.5,
                                  fontWeight: FontWeight.w800,
                                  color: c.amberDeep,
                                ),
                              ),
                            ),
                          ],
                        ),
                        const SizedBox(height: 5),
                        Text(
                          tr('coachAiDraftDesc'),
                          style: TextStyle(
                            fontSize: 11.5,
                            height: 1.55,
                            color: c.inkLight,
                          ),
                        ),
                        const SizedBox(height: 10),
                        TextField(
                          controller: _draftDescriptionController,
                          maxLines: 3,
                          maxLength: 200,
                          decoration: InputDecoration(
                            hintText: tr('coachAiDraftPlaceholder'),
                            counterText: '',
                            filled: true,
                            fillColor: c.card,
                            border: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(16),
                              borderSide: BorderSide(color: c.cardBorder),
                            ),
                            enabledBorder: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(16),
                              borderSide: BorderSide(color: c.cardBorder),
                            ),
                            focusedBorder: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(16),
                              borderSide: BorderSide(color: c.accent),
                            ),
                            contentPadding: const EdgeInsets.all(12),
                          ),
                          style: TextStyle(
                            fontSize: 13.5,
                            height: 1.5,
                            color: c.ink,
                          ),
                        ),
                        const SizedBox(height: 10),
                        CozyPrimaryButton(
                          label: _busy
                              ? tr('saving')
                              : (_draftGenerated
                                  ? tr('coachRegenerate')
                                  : tr('coachGenerateDraft')),
                          onTap: _busy ? null : _generate,
                          busy: _busy,
                          icon: _draftGenerated
                              ? Icons.refresh_rounded
                              : Icons.auto_awesome_rounded,
                        ),
                        const SizedBox(height: 10),
                        Text(
                          tr('coachPrivacyHint'),
                          style: TextStyle(fontSize: 11, color: c.inkMuted),
                        ),
                      ],
                    ),
                  ),
                  CozySectionLabel(tr('coachFromTemplate')),
                  SingleChildScrollView(
                    scrollDirection: Axis.horizontal,
                    padding: const EdgeInsets.only(bottom: 2),
                    child: Row(
                      children: [
                        for (final id in const [
                          'incident_sync',
                          'scope_deadline',
                          'cross_timezone_handoff',
                          'growth_1on1',
                        ])
                          if (scenarioFromTemplate(id, lang) != null)
                            Padding(
                              padding: const EdgeInsets.only(right: 6),
                              child: CozyPressable(
                                onTap: () {
                                  final template =
                                      scenarioFromTemplate(id, lang)!;
                                  _apply(template.copyWith(id: _scenario.id));
                                  setState(() => _draftGenerated = true);
                                },
                                scaleTo: 0.95,
                                child: Container(
                                  padding: const EdgeInsets.symmetric(
                                    horizontal: 12,
                                    vertical: 8,
                                  ),
                                  decoration: BoxDecoration(
                                    color: c.card,
                                    borderRadius: BorderRadius.circular(999),
                                    border: Border.all(color: c.cardBorder),
                                  ),
                                  child: Text(
                                    scenarioFromTemplate(id, lang)!.title,
                                    style: TextStyle(
                                      fontSize: 11.5,
                                      fontWeight: FontWeight.w700,
                                      color: c.inkLight,
                                    ),
                                  ),
                                ),
                              ),
                            ),
                      ],
                    ),
                  ),
                  CozySwitcher(
                    duration: const Duration(milliseconds: 320),
                    alignment: Alignment.topCenter,
                    child: _draftGenerated
                        ? Column(
                            key: const ValueKey('draft-generated'),
                            crossAxisAlignment: CrossAxisAlignment.stretch,
                            children: [
                              CozySectionLabel(tr('coachGeneratedFields')),
                              CozyGroup(
                                children: [
                                  CozyRow(
                                    icon: Icons.person_outline_rounded,
                                    tone: CozyTone.sky,
                                    title: tr('coachPersonaSummary'),
                                    subtitle:
                                        '${_scenario.persona.name} · ${_scenario.persona.role}',
                                    meta:
                                        '${_scenario.persona.locale} · ${toneOptions.firstWhere((o) => o.key == _scenario.persona.tone, orElse: () => (
                                              key: '',
                                              label: _scenario.persona.tone
                                            )).label}',
                                  ),
                                  CozyRow(
                                    icon: Icons.chat_bubble_outline_rounded,
                                    tone: CozyTone.amber,
                                    title: tr('coachOpeningLine'),
                                    subtitle: _scenario.openingLine.isEmpty
                                        ? tr('coachPasteText')
                                        : _scenario.openingLine,
                                    meta: _scenario.openingLine.isEmpty
                                        ? null
                                        : tr('coachKept'),
                                  ),
                                  CozyRow(
                                    icon: Icons.track_changes_rounded,
                                    tone: CozyTone.sage,
                                    title: tr('coachFocusPoints'),
                                    subtitle: _focusController.text.isEmpty
                                        ? '—'
                                        : _focusController.text,
                                    meta: tr('coachItems', {
                                      'count': _focusController.text
                                          .split(RegExp(r'[,，、]'))
                                          .where((e) => e.trim().isNotEmpty)
                                          .length,
                                    }),
                                  ),
                                  CozyRow(
                                    icon: Icons.tune_rounded,
                                    tone: CozyTone.violet,
                                    title:
                                        '${tr('coachDifficulty')} / ${tr('coachMaxTurns')}',
                                    subtitle:
                                        '${difficultyOptions.firstWhere((o) => o.key == _scenario.difficulty, orElse: () => (
                                              key: '',
                                              label: _scenario.difficulty
                                            )).label} · ${tr('coachTurns', {
                                          'count': _scenario.maxTurns
                                        })}',
                                  ),
                                ],
                              ),
                            ],
                          )
                        : const SizedBox.shrink(key: ValueKey('draft-empty')),
                  ),
                  CozySectionLabel(tr('coachManualEntry')),
                  _field(
                    label: tr('coachTitle'),
                    controller: _titleController,
                    errorKey: 'title',
                    maxLength: 80,
                    onChanged: (v) => _update(_scenario.copyWith(title: v)),
                  ),
                  _field(
                    label: tr('coachDescription'),
                    controller: _descriptionController,
                    errorKey: 'description',
                    maxLines: 3,
                    maxLength: 220,
                    onChanged: (v) =>
                        _update(_scenario.copyWith(description: v)),
                  ),
                  Padding(
                    padding: const EdgeInsets.only(top: 14, bottom: 6),
                    child: Text(
                      tr('coachPersonaLabel'),
                      style: TextStyle(
                        fontSize: 11,
                        fontWeight: FontWeight.w800,
                        letterSpacing: 0.2,
                        color: c.inkLight,
                      ),
                    ),
                  ),
                  Row(
                    children: [
                      Expanded(
                        child: TextField(
                          controller: _nameController,
                          maxLength: 40,
                          onChanged: (v) => _update(
                            _scenario.copyWith(
                              persona: _scenario.persona.copyWith(name: v),
                            ),
                          ),
                          decoration: InputDecoration(
                            hintText: tr('coachPersonaName'),
                            counterText: '',
                            filled: true,
                            fillColor: c.card,
                            contentPadding: const EdgeInsets.symmetric(
                              horizontal: 14,
                              vertical: 12,
                            ),
                            border: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(16),
                              borderSide: BorderSide(
                                color: _errors.containsKey('name')
                                    ? c.accent
                                    : c.cardBorder,
                              ),
                            ),
                            enabledBorder: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(16),
                              borderSide: BorderSide(
                                color: _errors.containsKey('name')
                                    ? c.accent
                                    : c.cardBorder,
                              ),
                            ),
                            focusedBorder: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(16),
                              borderSide:
                                  BorderSide(color: c.accent, width: 1.4),
                            ),
                          ),
                          style: TextStyle(
                            fontSize: 14,
                            height: 1.45,
                            color: c.ink,
                          ),
                        ),
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: TextField(
                          controller: _roleController,
                          maxLength: 80,
                          onChanged: (v) => _update(
                            _scenario.copyWith(
                              persona: _scenario.persona.copyWith(role: v),
                            ),
                          ),
                          decoration: InputDecoration(
                            hintText: tr('coachPersonaRole'),
                            counterText: '',
                            filled: true,
                            fillColor: c.card,
                            contentPadding: const EdgeInsets.symmetric(
                              horizontal: 14,
                              vertical: 12,
                            ),
                            border: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(16),
                              borderSide: BorderSide(
                                color: _errors.containsKey('role')
                                    ? c.accent
                                    : c.cardBorder,
                              ),
                            ),
                            enabledBorder: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(16),
                              borderSide: BorderSide(
                                color: _errors.containsKey('role')
                                    ? c.accent
                                    : c.cardBorder,
                              ),
                            ),
                            focusedBorder: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(16),
                              borderSide:
                                  BorderSide(color: c.accent, width: 1.4),
                            ),
                          ),
                          style: TextStyle(
                            fontSize: 14,
                            height: 1.45,
                            color: c.ink,
                          ),
                        ),
                      ),
                    ],
                  ),
                  _field(
                    label: tr('coachOpeningLine'),
                    controller: _openingController,
                    errorKey: 'opening_line',
                    maxLines: 3,
                    maxLength: 220,
                    onChanged: (v) => _update(_withOpeningLine(v)),
                  ),
                  _field(
                    label: tr('coachFocusPoints'),
                    controller: _focusController,
                    errorKey: 'focus_points',
                    maxLines: 2,
                    onChanged: (v) => _update(
                      _scenario.copyWith(
                        focusPoints: v
                            .split(RegExp(r'[,，、]'))
                            .map((e) => e.trim())
                            .where((e) => e.isNotEmpty)
                            .toList(),
                      ),
                    ),
                  ),
                  _selector(
                    label: tr('coachCategory'),
                    options: categoryOptions,
                    value: _scenario.category,
                    onChanged: (v) => _update(_scenario.copyWith(category: v)),
                  ),
                  _selector(
                    label: tr('coachLocale'),
                    options: const [
                      (key: 'en-US', label: 'en-US'),
                      (key: 'en-GB', label: 'en-GB'),
                      (key: 'en-IN', label: 'en-IN'),
                      (key: 'en-AU', label: 'en-AU'),
                      (key: 'zh-CN', label: 'zh-CN'),
                    ],
                    value: _scenario.persona.locale,
                    onChanged: (v) => _update(
                      _scenario.copyWith(
                        persona: _scenario.persona.copyWith(locale: v),
                      ),
                    ),
                  ),
                  if (_scenario.persona.locale == 'zh-CN')
                    Padding(
                      padding: const EdgeInsets.only(top: 9),
                      child: Text(
                        tr('coachAccentHint'),
                        style: TextStyle(fontSize: 11, color: c.inkMuted),
                      ),
                    ),
                  _selector(
                    label: tr('coachTone'),
                    options: toneOptions,
                    value: _scenario.persona.tone,
                    onChanged: (v) => _update(
                      _scenario.copyWith(
                        persona: _scenario.persona.copyWith(tone: v),
                      ),
                    ),
                  ),
                  _selector(
                    label: tr('coachSetting'),
                    options: settingOptions,
                    value: _scenario.setting,
                    onChanged: (v) => _update(_scenario.copyWith(setting: v)),
                  ),
                  _selector(
                    label: tr('coachDifficulty'),
                    options: difficultyOptions,
                    value: _scenario.difficulty,
                    onChanged: (v) =>
                        _update(_scenario.copyWith(difficulty: v)),
                  ),
                  _field(
                    label: tr('coachMaxTurns'),
                    controller: _maxTurnsController,
                    keyboardType: TextInputType.number,
                    onChanged: (v) => _update(
                      _scenario.copyWith(
                        maxTurns: int.tryParse(v.trim()) ?? 3,
                      ),
                    ),
                  ),
                  const SizedBox(height: 24),
                  CozyPrimaryButton(
                    label: tr('coachSaveScenario'),
                    icon: Icons.check_rounded,
                    onTap: _save,
                  ),
                  if (widget.scenarioId != null) ...[
                    const SizedBox(height: 10),
                    CozySecondaryButton(
                      label: tr('coachDelete'),
                      icon: Icons.delete_outline_rounded,
                      onTap: _delete,
                    ),
                  ],
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
