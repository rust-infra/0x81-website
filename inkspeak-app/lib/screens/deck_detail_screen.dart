import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/theme.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import '../widgets/home_diorama.dart';
import 'study_screen.dart';

Color _hexColor(String? value, Color fallback) {
  if (value == null || value.isEmpty) return fallback;
  final cleaned = value.replaceFirst('#', '');
  final hex = cleaned.length == 6 ? 'FF$cleaned' : cleaned;
  final parsed = int.tryParse(hex, radix: 16);
  return parsed == null ? fallback : Color(parsed);
}

String _statusLabel(String? status) {
  switch (status) {
    case 'new':
      return tr('statusNew');
    case 'learning':
      return tr('statusLearning');
    case 'review':
      return tr('statusReview');
    case 'relearning':
      return tr('statusRelearning');
    default:
      return tr('new');
  }
}

Color _statusColor(String? status) {
  switch (status) {
    case 'new':
      return const Color(0xFF2B6B4F);
    case 'learning':
      return const Color(0xFFB7791F);
    case 'review':
      return const Color(0xFF3B5A7A);
    case 'relearning':
      return const Color(0xFFA84040);
    default:
      return const Color(0xFF757575);
  }
}

class DeckDetailScreen extends StatefulWidget {
  const DeckDetailScreen({super.key, required this.deckId});

  final String deckId;

  @override
  State<DeckDetailScreen> createState() => _DeckDetailScreenState();
}

class _DeckDetailScreenState extends State<DeckDetailScreen> {
  Deck? _deck;
  List<VocabCard> _cards = const [];
  List<StudyCard> _studyCards = const [];
  bool _loading = true;
  String _query = '';
  final _searchController = TextEditingController();

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _searchController.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    try {
      final api = context.read<InkApi>();
      final results = await Future.wait([
        api.listDecks(),
        api.listCards(widget.deckId),
        api.listStudyCards(widget.deckId),
      ]);
      if (!mounted) return;
      final decks = results[0] as List<Deck>;
      final matches = decks.where((deck) => deck.id == widget.deckId).toList();
      setState(() {
        _deck = matches.isEmpty ? null : matches.first;
        _cards = results[1] as List<VocabCard>;
        _studyCards = results[2] as List<StudyCard>;
        _loading = false;
      });
    } catch (_) {
      if (!mounted) return;
      setState(() => _loading = false);
    }
  }

  String? _statusFor(String cardId) {
    for (final sc in _studyCards) {
      if (sc.card.id == cardId) return sc.progress?.srsStatus;
    }
    return null;
  }

  List<VocabCard> get _filtered {
    final query = _query.trim().toLowerCase();
    if (query.isEmpty) return _cards;
    return _cards
        .where((card) =>
            '${card.front} ${card.back}'.toLowerCase().contains(query))
        .toList();
  }

  Future<void> _openDeckEditor() async {
    final deck = _deck;
    if (deck == null) return;
    final result = await showModalBottomSheet<String>(
      context: context,
      isScrollControlled: true,
      builder: (sheetContext) => Padding(
        padding: EdgeInsets.only(
          bottom: MediaQuery.of(sheetContext).viewInsets.bottom,
        ),
        child: _DeckEditorSheet(deck: deck),
      ),
    );
    if (result == 'deleted') {
      if (mounted) Navigator.of(context).pop();
    } else if (result == 'saved') {
      _load();
    }
  }

  Future<void> _openCardEditor([VocabCard? card]) async {
    final saved = await showModalBottomSheet<bool>(
      context: context,
      isScrollControlled: true,
      builder: (sheetContext) => Padding(
        padding: EdgeInsets.only(
          bottom: MediaQuery.of(sheetContext).viewInsets.bottom,
        ),
        child: _CardEditorSheet(deckId: widget.deckId, card: card),
      ),
    );
    if (saved == true) _load();
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final deck = _deck;
    return Scaffold(
      backgroundColor: c.paper,
      body: Stack(
        children: [
          const Positioned.fill(child: HomeBackdrop()),
          SafeArea(
            bottom: false,
            child: Column(
              children: [
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 4, 16, 10),
                  child: Row(
                    children: [
                      BackCircleButton(
                          onTap: () => Navigator.of(context).maybePop()),
                      const SizedBox(width: 10),
                      Expanded(
                        child: Text(
                          deck?.name ?? tr('tabDecks'),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: serifText(
                            fontSize: 22,
                            fontWeight: FontWeight.w800,
                            color: c.ink,
                            height: 1.2,
                          ),
                        ),
                      ),
                      if (deck != null)
                        CozyPressable(
                          onTap: _openDeckEditor,
                          child: Container(
                            padding: const EdgeInsets.symmetric(
                              horizontal: 12,
                              vertical: 6,
                            ),
                            decoration: BoxDecoration(
                              color: c.card,
                              borderRadius: BorderRadius.circular(999),
                              border: Border.all(color: c.cardBorder),
                            ),
                            child: Text(
                              tr('edit'),
                              style: TextStyle(
                                color: c.ink,
                                fontSize: 12,
                                fontWeight: FontWeight.w800,
                              ),
                            ),
                          ),
                        ),
                    ],
                  ),
                ),
                Expanded(
                  child: CozySwitcher(
                    duration: const Duration(milliseconds: 280),
                    fit: StackFit.expand,
                    child: _loading
                        ? const LoadingView(key: ValueKey('deck-loading'))
                        : deck == null
                            ? Center(
                                key: const ValueKey('deck-missing'),
                                child: Text(
                                  tr('deckNotFound'),
                                  style: TextStyle(color: c.inkMuted),
                                ),
                              )
                            : Column(
                                key: ValueKey('deck-${deck.id}'),
                                children: [
                                  Padding(
                                    padding: const EdgeInsets.symmetric(
                                        horizontal: 20),
                                    child: Column(
                                      crossAxisAlignment:
                                          CrossAxisAlignment.start,
                                      children: [
                                        Container(
                                          width: double.infinity,
                                          padding: const EdgeInsets.symmetric(
                                            horizontal: 18,
                                            vertical: 14,
                                          ),
                                          decoration: BoxDecoration(
                                            color:
                                                _hexColor(deck.color, c.accent),
                                            borderRadius:
                                                BorderRadius.circular(22),
                                            boxShadow: [
                                              BoxShadow(
                                                color: c.shadow.withOpacity(
                                                  c.shadowOpacity * 0.5,
                                                ),
                                                blurRadius: 16,
                                                offset: const Offset(0, 8),
                                              ),
                                            ],
                                          ),
                                          child: Row(
                                            children: [
                                              Expanded(
                                                child: Text(
                                                  '${deck.cardCount} ${tr('wordUnit')}',
                                                  style: TextStyle(
                                                    fontSize: 15,
                                                    fontWeight: FontWeight.w800,
                                                    color: c.brandFg,
                                                  ),
                                                ),
                                              ),
                                              Icon(
                                                Icons.style_rounded,
                                                color: c.brandFg,
                                                size: 20,
                                              ),
                                            ],
                                          ),
                                        ),
                                        if (deck.description.isNotEmpty)
                                          Padding(
                                            padding:
                                                const EdgeInsets.only(top: 12),
                                            child: Text(
                                              deck.description,
                                              style: TextStyle(
                                                fontSize: 13,
                                                height: 1.5,
                                                color: c.inkMuted,
                                              ),
                                            ),
                                          ),
                                        const SizedBox(height: 18),
                                        Row(
                                          children: [
                                            Expanded(
                                              child: PrimaryButton(
                                                label: tr('startStudy'),
                                                onPressed: () async {
                                                  await Navigator.of(context)
                                                      .push(
                                                    CozyPageRoute(
                                                      builder: (_) =>
                                                          StudyScreen(
                                                        deckId: deck.id,
                                                      ),
                                                    ),
                                                  );
                                                  _load();
                                                },
                                                padding:
                                                    const EdgeInsets.symmetric(
                                                  vertical: 13,
                                                ),
                                              ),
                                            ),
                                            const SizedBox(width: 10),
                                            Expanded(
                                              child: PrimaryButton(
                                                label: tr('addCard'),
                                                accent: false,
                                                onPressed: () =>
                                                    _openCardEditor(),
                                                padding:
                                                    const EdgeInsets.symmetric(
                                                  vertical: 13,
                                                ),
                                              ),
                                            ),
                                          ],
                                        ),
                                        const SizedBox(height: 14),
                                        TextField(
                                          controller: _searchController,
                                          onChanged: (value) =>
                                              setState(() => _query = value),
                                          autocorrect: false,
                                          decoration: InputDecoration(
                                            hintText: tr('searchCards'),
                                            prefixIcon: Icon(
                                              Icons.search,
                                              size: 19,
                                              color: c.inkMuted,
                                            ),
                                          ),
                                        ),
                                        const SizedBox(height: 10),
                                      ],
                                    ),
                                  ),
                                  Expanded(
                                    child: _filtered.isEmpty
                                        ? EmptyHint(tr('noCards'))
                                        : ListView.builder(
                                            padding: const EdgeInsets.fromLTRB(
                                              20,
                                              2,
                                              20,
                                              100,
                                            ),
                                            itemCount: _filtered.length,
                                            itemBuilder: (context, index) {
                                              final card = _filtered[index];
                                              final status =
                                                  _statusFor(card.id);
                                              final color =
                                                  _statusColor(status);
                                              return GestureDetector(
                                                onTap: () =>
                                                    _openCardEditor(card),
                                                child: Container(
                                                  margin: const EdgeInsets.only(
                                                      bottom: 8),
                                                  padding:
                                                      const EdgeInsets.all(14),
                                                  decoration: BoxDecoration(
                                                    color: c.card,
                                                    borderRadius:
                                                        BorderRadius.circular(
                                                            20),
                                                    border: Border.all(
                                                        color: c.cardBorder),
                                                  ),
                                                  child: Row(
                                                    children: [
                                                      Expanded(
                                                        child: Column(
                                                          crossAxisAlignment:
                                                              CrossAxisAlignment
                                                                  .start,
                                                          children: [
                                                            Text(
                                                              card.front,
                                                              maxLines: 1,
                                                              overflow:
                                                                  TextOverflow
                                                                      .ellipsis,
                                                              style: TextStyle(
                                                                fontSize: 15,
                                                                fontWeight:
                                                                    FontWeight
                                                                        .w600,
                                                                color: c.ink,
                                                              ),
                                                            ),
                                                            const SizedBox(
                                                                height: 2),
                                                            Text(
                                                              card.back,
                                                              maxLines: 2,
                                                              overflow:
                                                                  TextOverflow
                                                                      .ellipsis,
                                                              style: TextStyle(
                                                                fontSize: 12,
                                                                color:
                                                                    c.inkMuted,
                                                              ),
                                                            ),
                                                            if (card.tags
                                                                .isNotEmpty)
                                                              Padding(
                                                                padding:
                                                                    const EdgeInsets
                                                                        .only(
                                                                        top: 6),
                                                                child: Wrap(
                                                                  spacing: 6,
                                                                  runSpacing: 4,
                                                                  children: card
                                                                      .tags
                                                                      .take(4)
                                                                      .map(
                                                                        (tag) =>
                                                                            Container(
                                                                          padding:
                                                                              const EdgeInsets.symmetric(
                                                                            horizontal:
                                                                                8,
                                                                            vertical:
                                                                                2,
                                                                          ),
                                                                          decoration:
                                                                              BoxDecoration(
                                                                            color:
                                                                                c.tagBg,
                                                                            borderRadius:
                                                                                BorderRadius.circular(999),
                                                                          ),
                                                                          child:
                                                                              Text(
                                                                            tag,
                                                                            style:
                                                                                TextStyle(fontSize: 10, color: c.tagText),
                                                                          ),
                                                                        ),
                                                                      )
                                                                      .toList(),
                                                                ),
                                                              ),
                                                          ],
                                                        ),
                                                      ),
                                                      const SizedBox(width: 8),
                                                      Container(
                                                        padding:
                                                            const EdgeInsets
                                                                .symmetric(
                                                          horizontal: 8,
                                                          vertical: 4,
                                                        ),
                                                        decoration:
                                                            BoxDecoration(
                                                          color: color
                                                              .withOpacity(0.1),
                                                          borderRadius:
                                                              BorderRadius
                                                                  .circular(
                                                                      999),
                                                        ),
                                                        child: Text(
                                                          _statusLabel(status),
                                                          style: TextStyle(
                                                            fontSize: 11,
                                                            fontWeight:
                                                                FontWeight.w600,
                                                            color: color,
                                                          ),
                                                        ),
                                                      ),
                                                    ],
                                                  ),
                                                ),
                                              );
                                            },
                                          ),
                                  ),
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
}

class _DeckEditorSheet extends StatefulWidget {
  const _DeckEditorSheet({required this.deck});

  final Deck deck;

  @override
  State<_DeckEditorSheet> createState() => _DeckEditorSheetState();
}

class _DeckEditorSheetState extends State<_DeckEditorSheet> {
  late final TextEditingController _nameController;
  late final TextEditingController _descController;

  @override
  void initState() {
    super.initState();
    _nameController = TextEditingController(text: widget.deck.name);
    _descController = TextEditingController(text: widget.deck.description);
  }

  @override
  void dispose() {
    _nameController.dispose();
    _descController.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    if (_nameController.text.trim().isEmpty) return;
    try {
      await context.read<InkApi>().updateDeck(
            widget.deck.id,
            name: _nameController.text.trim(),
            description: _descController.text.trim(),
          );
      if (!mounted) return;
      Navigator.of(context).pop('saved');
    } catch (error) {
      if (!mounted) return;
      showToast(context, '${tr('syncFailed')}: $error');
    }
  }

  Future<void> _delete() async {
    final ok = await confirmDialog(
      context,
      title: tr('delete'),
      message: tr('deleteDeckConfirm', {'name': widget.deck.name}),
      confirmLabel: tr('delete'),
      cancelLabel: tr('cancel'),
    );
    if (!ok || !mounted) return;
    try {
      await context.read<InkApi>().deleteDeck(widget.deck.id);
      if (!mounted) return;
      Navigator.of(context).pop('deleted');
    } catch (error) {
      if (!mounted) return;
      showToast(context, '${tr('syncFailed')}: $error');
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Container(
      color: c.card,
      child: SafeArea(
        top: false,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(24, 20, 24, 28),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Row(
                children: [
                  Expanded(
                    child: Text(
                      '${tr('edit')} ${tr('tabDecks')}',
                      style: serifText(
                        fontSize: 18,
                        fontWeight: FontWeight.w800,
                        color: c.ink,
                      ),
                    ),
                  ),
                  IconButton(
                    visualDensity: VisualDensity.compact,
                    onPressed: () => Navigator.of(context).pop(''),
                    icon: Icon(Icons.close, color: c.inkMuted),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              TextField(
                controller: _nameController,
                decoration:
                    InputDecoration(hintText: tr('deckNamePlaceholder')),
              ),
              const SizedBox(height: 12),
              TextField(
                controller: _descController,
                decoration:
                    InputDecoration(hintText: tr('deckDescPlaceholder')),
              ),
              const SizedBox(height: 16),
              PrimaryButton(label: tr('save'), onPressed: _save),
              const SizedBox(height: 8),
              TextButton(
                onPressed: _delete,
                child: Text(
                  '${tr('delete')} ${tr('tabDecks')}',
                  style:
                      TextStyle(color: c.accent, fontWeight: FontWeight.w700),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _CardEditorSheet extends StatefulWidget {
  const _CardEditorSheet({required this.deckId, this.card});

  final String deckId;
  final VocabCard? card;

  @override
  State<_CardEditorSheet> createState() => _CardEditorSheetState();
}

class _CardEditorSheetState extends State<_CardEditorSheet> {
  late final TextEditingController _front;
  late final TextEditingController _back;
  late final TextEditingController _pronunciation;
  late final TextEditingController _exampleEn;
  late final TextEditingController _exampleZh;
  late final TextEditingController _tags;
  bool _saving = false;

  @override
  void initState() {
    super.initState();
    final card = widget.card;
    _front = TextEditingController(text: card?.front ?? '');
    _back = TextEditingController(text: card?.back ?? '');
    _pronunciation = TextEditingController(text: card?.pronunciation ?? '');
    _exampleEn = TextEditingController(
      text: card?.examples.isNotEmpty == true
          ? card!.examples.first.sentenceEn
          : '',
    );
    _exampleZh = TextEditingController(
      text: card?.examples.isNotEmpty == true
          ? card!.examples.first.translationZh
          : '',
    );
    _tags = TextEditingController(text: (card?.tags ?? const []).join(', '));
  }

  @override
  void dispose() {
    _front.dispose();
    _back.dispose();
    _pronunciation.dispose();
    _exampleEn.dispose();
    _exampleZh.dispose();
    _tags.dispose();
    super.dispose();
  }

  List<String> _parseTags() => _tags.text
      .split(RegExp(r'[,，]'))
      .map((tag) => tag.trim())
      .where((tag) => tag.isNotEmpty)
      .toList();

  List<CardExample>? _parseExamples() {
    final en = _exampleEn.text.trim();
    final zh = _exampleZh.text.trim();
    if (en.isEmpty && zh.isEmpty) return [];
    return [CardExample(id: '', sentenceEn: en, translationZh: zh)];
  }

  Future<void> _save() async {
    final front = _front.text.trim();
    final back = _back.text.trim();
    if (front.isEmpty || back.isEmpty) return;
    setState(() => _saving = true);
    try {
      final api = context.read<InkApi>();
      final pronunciation = _pronunciation.text.trim();
      final examples = _parseExamples();
      final tags = _parseTags();
      if (widget.card != null) {
        await api.updateCard(
          widget.card!.id,
          front: front,
          back: back,
          pronunciation: pronunciation.isEmpty ? null : pronunciation,
          clearPronunciation: pronunciation.isEmpty,
          tags: tags,
          examples: examples,
        );
      } else {
        await api.createCard(
          widget.deckId,
          front: front,
          back: back,
          pronunciation: pronunciation.isEmpty ? null : pronunciation,
          tags: tags,
          examples: examples,
        );
      }
      if (!mounted) return;
      Navigator.of(context).pop(true);
    } catch (error) {
      if (!mounted) return;
      setState(() => _saving = false);
      showToast(context, '${tr('syncFailed')}: $error');
    }
  }

  Future<void> _delete() async {
    final card = widget.card;
    if (card == null) return;
    final ok = await confirmDialog(
      context,
      title: tr('delete'),
      message: tr('deleteCardConfirm', {'name': card.front}),
      confirmLabel: tr('delete'),
      cancelLabel: tr('cancel'),
    );
    if (!ok || !mounted) return;
    try {
      await context.read<InkApi>().deleteCard(card.id);
      if (!mounted) return;
      Navigator.of(context).pop(true);
    } catch (error) {
      if (!mounted) return;
      showToast(context, '${tr('syncFailed')}: $error');
    }
  }

  Widget _field(String hint, TextEditingController controller,
      {int maxLines = 1}) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: TextField(
        controller: controller,
        maxLines: maxLines,
        decoration: InputDecoration(hintText: hint),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final maxHeight = MediaQuery.of(context).size.height * 0.82;
    return Container(
      color: c.card,
      child: SafeArea(
        top: false,
        child: ConstrainedBox(
          constraints: BoxConstraints(maxHeight: maxHeight),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Padding(
                padding: const EdgeInsets.fromLTRB(24, 20, 16, 8),
                child: Row(
                  children: [
                    Expanded(
                      child: Text(
                        widget.card == null
                            ? tr('addCardTitle')
                            : tr('editCard'),
                        style: serifText(
                          fontSize: 18,
                          fontWeight: FontWeight.w800,
                          color: c.ink,
                        ),
                      ),
                    ),
                    IconButton(
                      visualDensity: VisualDensity.compact,
                      onPressed: () => Navigator.of(context).pop(false),
                      icon: Icon(Icons.close, color: c.inkMuted),
                    ),
                  ],
                ),
              ),
              Flexible(
                child: SingleChildScrollView(
                  padding: const EdgeInsets.fromLTRB(24, 4, 24, 16),
                  child: Column(
                    children: [
                      _field(tr('cardFront'), _front),
                      _field(tr('cardBack'), _back, maxLines: 3),
                      _field(tr('pronunciation'), _pronunciation),
                      _field(tr('exampleEn'), _exampleEn, maxLines: 2),
                      _field(tr('exampleZh'), _exampleZh, maxLines: 2),
                      _field(tr('cardTags'), _tags),
                    ],
                  ),
                ),
              ),
              Padding(
                padding: const EdgeInsets.fromLTRB(24, 4, 24, 20),
                child: Column(
                  children: [
                    PrimaryButton(
                      label: _saving ? tr('saving') : tr('save'),
                      onPressed: _saving ? null : _save,
                      busy: _saving,
                    ),
                    if (widget.card != null) ...[
                      const SizedBox(height: 8),
                      TextButton(
                        onPressed: _delete,
                        child: Text(
                          '${tr('delete')} ${tr('card')}',
                          style: TextStyle(
                            color: c.accent,
                            fontWeight: FontWeight.w700,
                          ),
                        ),
                      ),
                    ],
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
