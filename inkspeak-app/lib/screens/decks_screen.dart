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
import 'deck_detail_screen.dart';

Color _parseColor(String? value) {
  if (value == null || value.isEmpty) return const Color(0xFF2B2B2B);
  final cleaned = value.replaceFirst('#', '');
  final hex = cleaned.length == 6 ? 'FF$cleaned' : cleaned;
  final parsed = int.tryParse(hex, radix: 16);
  return parsed == null ? const Color(0xFF2B2B2B) : Color(parsed);
}

class DecksScreen extends StatefulWidget {
  const DecksScreen({super.key});

  @override
  State<DecksScreen> createState() => _DecksScreenState();
}

class _DecksScreenState extends State<DecksScreen> {
  List<Deck> _decks = const [];
  bool _loading = true;
  String? _error;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    // Keep the current list visible while refreshing (e.g. after returning
    // from deck detail) instead of flashing a full-screen loader.
    if (_decks.isEmpty) {
      setState(() {
        _loading = true;
        _error = null;
      });
    } else {
      setState(() => _error = null);
    }
    try {
      final decks = await context.read<InkApi>().listDecks();
      if (!mounted) return;
      setState(() {
        _decks = decks;
        _loading = false;
      });
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _error = error.toString();
        _loading = false;
      });
    }
  }

  Future<void> _openCreate() async {
    final created = await showModalBottomSheet<bool>(
      context: context,
      isScrollControlled: true,
      builder: (sheetContext) => Padding(
        padding: EdgeInsets.only(
          bottom: MediaQuery.of(sheetContext).viewInsets.bottom,
        ),
        child: const _CreateDeckSheet(),
      ),
    );
    if (created == true) _load();
  }

  Future<void> _handleDelete(Deck deck) async {
    final ok = await confirmDialog(
      context,
      title: tr('delete'),
      message: tr('deleteDeckConfirm', {'name': deck.name}),
      confirmLabel: tr('delete'),
      cancelLabel: tr('cancel'),
    );
    if (!ok || !mounted) return;
    try {
      await context.read<InkApi>().deleteDeck(deck.id);
      if (!mounted) return;
      setState(
          () => _decks = _decks.where((item) => item.id != deck.id).toList());
      showToast(context, tr('saved'));
    } catch (error) {
      if (!mounted) return;
      showToast(context, '${tr('syncFailed')}: $error');
    }
  }

  Widget _deckCard(Deck deck) {
    final c = context.ink;
    return CozyPressable(
      onTap: () async {
        await Navigator.of(context).push(
          CozyPageRoute(
            builder: (_) => DeckDetailScreen(deckId: deck.id),
          ),
        );
        _load();
      },
      scaleTo: 0.99,
      child: Container(
        margin: const EdgeInsets.only(bottom: 10),
        padding: const EdgeInsets.all(14),
        decoration: BoxDecoration(
          color: c.card,
          borderRadius: BorderRadius.circular(20),
          border: Border.all(color: c.cardBorder),
          boxShadow: [
            BoxShadow(
              color: c.shadow.withOpacity(c.shadowOpacity * 0.4),
              blurRadius: 12,
              offset: const Offset(0, 5),
            ),
          ],
        ),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Container(
              width: 12,
              height: 12,
              margin: const EdgeInsets.only(top: 4, right: 10),
              decoration: BoxDecoration(
                color: _parseColor(deck.color),
                shape: BoxShape.circle,
              ),
            ),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    deck.name,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: 14.5,
                      fontWeight: FontWeight.w800,
                      color: c.ink,
                    ),
                  ),
                  if (deck.description.isNotEmpty)
                    Padding(
                      padding: const EdgeInsets.only(top: 3),
                      child: Text(
                        deck.description,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(fontSize: 12, color: c.inkLight),
                      ),
                    ),
                  Padding(
                    padding: const EdgeInsets.only(top: 6),
                    child: Text(
                      '${deck.cardCount} ${tr('wordUnit')}',
                      style: TextStyle(fontSize: 11, color: c.inkLight),
                    ),
                  ),
                ],
              ),
            ),
            if (!deck.isSystem)
              IconButton(
                visualDensity: VisualDensity.compact,
                onPressed: () => _handleDelete(deck),
                icon: Icon(Icons.delete_outline, size: 19, color: c.inkMuted),
              ),
          ],
        ),
      ),
    );
  }

  Widget _section(String title, List<Deck> decks) {
    final c = context.ink;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Padding(
          padding: const EdgeInsets.only(bottom: 12),
          child: Text(
            title,
            style: TextStyle(
              fontSize: 12.5,
              fontWeight: FontWeight.w800,
              color: c.ink,
            ),
          ),
        ),
        if (decks.isEmpty)
          EmptyHint(tr('noDecks'),
              padding: const EdgeInsets.symmetric(vertical: 12)),
        ...decks.map(_deckCard),
        const SizedBox(height: 10),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final systemDecks = _decks.where((deck) => deck.isSystem).toList();
    final myDecks = _decks.where((deck) => !deck.isSystem).toList();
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
                          tr('tabDecks'),
                          style: serifText(
                            fontSize: 22,
                            fontWeight: FontWeight.w800,
                            color: c.ink,
                            height: 1.2,
                          ),
                        ),
                      ),
                      CozyPressable(
                        onTap: _openCreate,
                        scaleTo: 0.92,
                        semanticLabel: tr('newDeck'),
                        child: Container(
                          width: 36,
                          height: 36,
                          alignment: Alignment.center,
                          decoration: BoxDecoration(
                            color: c.ctaBg,
                            shape: BoxShape.circle,
                            boxShadow: [
                              BoxShadow(
                                color: c.shadow.withOpacity(
                                  c.isDark ? 0.35 : 0.18,
                                ),
                                blurRadius: 8,
                                offset: const Offset(0, 4),
                              ),
                            ],
                          ),
                          child: Icon(
                            Icons.add_rounded,
                            size: 20,
                            color: c.ctaText,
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
                        ? const LoadingView(key: ValueKey('decks-loading'))
                        : _error != null
                            ? Center(
                                key: const ValueKey('decks-error'),
                                child: Padding(
                                  padding: const EdgeInsets.all(24),
                                  child: Text(
                                    _error!,
                                    textAlign: TextAlign.center,
                                    style: TextStyle(color: c.accent),
                                  ),
                                ),
                              )
                            : RefreshIndicator(
                                key: const ValueKey('decks-list'),
                                color: c.accent,
                                onRefresh: _load,
                                child: ListView(
                                  padding:
                                      const EdgeInsets.fromLTRB(20, 4, 20, 100),
                                  children: [
                                    _section(tr('systemDecks'), systemDecks),
                                    _section(tr('myDecks'), myDecks),
                                  ],
                                ),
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

class _CreateDeckSheet extends StatefulWidget {
  const _CreateDeckSheet();

  @override
  State<_CreateDeckSheet> createState() => _CreateDeckSheetState();
}

class _CreateDeckSheetState extends State<_CreateDeckSheet> {
  final _nameController = TextEditingController();
  final _descController = TextEditingController();
  bool _saving = false;
  String _error = '';

  @override
  void dispose() {
    _nameController.dispose();
    _descController.dispose();
    super.dispose();
  }

  Future<void> _create() async {
    if (_nameController.text.trim().isEmpty) return;
    setState(() {
      _saving = true;
      _error = '';
    });
    try {
      await context.read<InkApi>().createDeck(
            name: _nameController.text.trim(),
            description: _descController.text.trim(),
            color: '#2B2B2B',
          );
      if (!mounted) return;
      Navigator.of(context).pop(true);
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _saving = false;
        _error = error.toString();
      });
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
                      tr('newDeck'),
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
              const SizedBox(height: 8),
              TextField(
                controller: _nameController,
                decoration:
                    InputDecoration(hintText: tr('deckNamePlaceholder')),
                autofocus: true,
              ),
              const SizedBox(height: 12),
              TextField(
                controller: _descController,
                decoration:
                    InputDecoration(hintText: tr('deckDescPlaceholder')),
              ),
              if (_error.isNotEmpty) ...[
                const SizedBox(height: 10),
                Text(_error, style: TextStyle(color: c.accent, fontSize: 12)),
              ],
              const SizedBox(height: 16),
              PrimaryButton(
                label: tr('create'),
                onPressed: _create,
                busy: _saving,
              ),
            ],
          ),
        ),
      ),
    );
  }
}
