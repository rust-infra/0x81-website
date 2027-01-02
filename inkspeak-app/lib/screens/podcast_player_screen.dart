import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/config.dart';
import '../core/context_ext.dart';
import '../core/format.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/podcast_service.dart';
import '../core/podcast_storage.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import '../widgets/home_diorama.dart';

class PodcastPlayerScreen extends StatefulWidget {
  const PodcastPlayerScreen({
    super.key,
    this.url,
    this.title,
    this.channel,
    this.thumbnail,
  });

  final String? url;
  final String? title;
  final String? channel;
  final String? thumbnail;

  @override
  State<PodcastPlayerScreen> createState() => _PodcastPlayerScreenState();
}

class _PodcastPlayerScreenState extends State<PodcastPlayerScreen> {
  PodcastResolved? _data;
  bool _loading = true;
  String _error = '';
  int _resumeMs = 0;
  bool _showTranslation = true;
  List<String> _translations = const [];
  final List<GlobalKey> _captionKeys = [];
  int _lastActiveIndex = -1;

  @override
  void initState() {
    super.initState();
    _resolve();
  }

  Future<void> _resolve() async {
    final url = widget.url;
    if (url == null || url.isEmpty) {
      setState(() {
        _error = tr('podcastNoCaptions');
        _loading = false;
      });
      return;
    }
    try {
      final api = context.read<InkApi>();
      final resolved = await api.resolvePodcast(url);
      if (!mounted) return;
      _captionKeys
        ..clear()
        ..addAll(List.generate(resolved.captions.length, (_) => GlobalKey()));
      setState(() {
        _data = resolved;
        _loading = false;
      });
      await PodcastStorage.saveRecent(
        RecentPodcast(
          id: resolved.videoId,
          title: resolved.title,
          channel: resolved.channel ?? widget.channel ?? '',
          thumbnail: resolved.thumbnail ?? widget.thumbnail,
          url: url,
          at: DateTime.now().millisecondsSinceEpoch,
        ),
      );
      if (!mounted) return;
      final player = context.read<PodcastPlayerController>();
      final resumeMs = await player.ensure(
        videoId: resolved.videoId,
        url: '${AppConfig.httpApiBase}${resolved.audioUrl}',
        youtubeUrl: url,
        title: resolved.title,
        channel: resolved.channel ?? widget.channel ?? '',
        captions: resolved.captions,
      );
      if (mounted) setState(() => _resumeMs = resumeMs);
      try {
        final translations = await api.translatePodcast(resolved.videoId);
        if (!mounted) return;
        setState(() => _translations = translations);
        player.setTranslations(translations);
      } catch (_) {
        // Translations are optional.
      }
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _error = error.toString();
        _loading = false;
      });
    }
  }

  void _jumpTo(int index) {
    final captions = _data?.captions ?? const <TimedCaption>[];
    if (index < 0 || index >= captions.length) return;
    context.read<PodcastPlayerController>().seekTo(captions[index].startMs);
  }

  void _cycleSpeed(double current) {
    final next = current == 1.0
        ? 1.25
        : current == 1.25
            ? 1.5
            : current == 1.5
                ? 2.0
                : 1.0;
    context.read<PodcastPlayerController>().setSpeed(next);
  }

  void _maybeScrollToActive(int activeIndex) {
    if (activeIndex == _lastActiveIndex) return;
    _lastActiveIndex = activeIndex;
    if (activeIndex < 0 || activeIndex >= _captionKeys.length) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      final context = _captionKeys[activeIndex].currentContext;
      if (context == null) return;
      Scrollable.ensureVisible(
        context,
        alignment: 0.4,
        duration: const Duration(milliseconds: 220),
        curve: Curves.easeOut,
      );
    });
  }

  @override
  Widget build(BuildContext context) {
    final key = _loading
        ? 'loading'
        : (_error.isNotEmpty || _data == null)
            ? 'error'
            : 'player';
    return CozySwitcher(
      duration: const Duration(milliseconds: 300),
      offset: const Offset(0, 0.02),
      fit: StackFit.expand,
      child: KeyedSubtree(
        key: ValueKey('podcast-player-$key'),
        child: _buildScaffold(context),
      ),
    );
  }

  Widget _buildScaffold(BuildContext context) {
    final c = context.ink;
    final player = context.watch<PodcastPlayerController>();
    final data = _data;
    final activeIdx = player.activeCaptionIndex;
    _maybeScrollToActive(activeIdx);

    if (_loading) {
      return Scaffold(
        backgroundColor: c.paper,
        body: Stack(
          children: [
            const Positioned.fill(child: HomeBackdrop()),
            SafeArea(
              child: Column(
                children: [
                  ScreenHeader(
                    title: tr('podcastTitle'),
                    showBack: true,
                    onBack: () => Navigator.of(context).maybePop(),
                  ),
                  const Expanded(child: LoadingView()),
                ],
              ),
            ),
          ],
        ),
      );
    }
    if (_error.isNotEmpty || data == null) {
      return Scaffold(
        backgroundColor: c.paper,
        body: Stack(
          children: [
            const Positioned.fill(child: HomeBackdrop()),
            SafeArea(
              child: Column(
                children: [
                  ScreenHeader(
                    title: tr('podcastTitle'),
                    showBack: true,
                    onBack: () => Navigator.of(context).maybePop(),
                  ),
                  Expanded(
                    child: Center(
                      child: Padding(
                        padding: const EdgeInsets.symmetric(horizontal: 30),
                        child: Text(
                          _error.isEmpty ? tr('podcastNoCaptions') : _error,
                          textAlign: TextAlign.center,
                          style: TextStyle(color: c.accentDeep),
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

    final durationMs = (data.durationSec != null && data.durationSec! > 0)
        ? data.durationSec! * 1000
        : player.durationMs;
    final currentMs = player.currentMs;
    final progress = durationMs > 0
        ? (currentMs / durationMs).clamp(0.0, 1.0).toDouble()
        : 0.0;
    final speedLabel = player.speed == 1.0
        ? '1×'
        : '${player.speed.toStringAsFixed(2).replaceFirst(RegExp(r'0$'), '')}×';

    return Scaffold(
      backgroundColor: c.paper,
      body: Stack(
        children: [
          const Positioned.fill(child: HomeBackdrop()),
          SafeArea(
            child: Column(
              children: [
                ScreenHeader(
                  title: tr('podcastTitle'),
                  showBack: true,
                  onBack: () => Navigator.of(context).maybePop(),
                  right: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      CozyPressable(
                        onTap: () => setState(
                            () => _showTranslation = !_showTranslation),
                        scaleTo: 0.95,
                        child: Container(
                          padding: const EdgeInsets.symmetric(
                            horizontal: 10,
                            vertical: 5,
                          ),
                          decoration: BoxDecoration(
                            color: _showTranslation
                                ? c.accentSoft
                                : Colors.transparent,
                            borderRadius: BorderRadius.circular(999),
                            border: Border.all(
                              color: _showTranslation ? c.accent : c.cardBorder,
                            ),
                          ),
                          child: Text(
                            tr('podcastTranslate'),
                            style: TextStyle(
                              fontSize: 11.5,
                              fontWeight: FontWeight.w800,
                              color:
                                  _showTranslation ? c.accentDeep : c.inkMuted,
                            ),
                          ),
                        ),
                      ),
                      const SizedBox(width: 6),
                      CozyPressable(
                        onTap: () => _cycleSpeed(player.speed),
                        scaleTo: 0.95,
                        child: Container(
                          padding: const EdgeInsets.symmetric(
                            horizontal: 10,
                            vertical: 5,
                          ),
                          decoration: BoxDecoration(
                            borderRadius: BorderRadius.circular(999),
                            border: Border.all(color: c.cardBorder),
                          ),
                          child: Text(
                            speedLabel,
                            style: TextStyle(
                              fontSize: 11.5,
                              fontWeight: FontWeight.w800,
                              color: c.ink,
                            ),
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
                Padding(
                  padding: const EdgeInsets.fromLTRB(18, 6, 18, 0),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        data.title,
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: 17,
                          fontWeight: FontWeight.w800,
                          height: 1.25,
                          color: c.ink,
                        ),
                      ),
                      if ((data.channel ?? '').isNotEmpty)
                        Padding(
                          padding: const EdgeInsets.only(top: 3),
                          child: Text(
                            data.channel!,
                            style: TextStyle(
                              fontSize: 11.5,
                              fontWeight: FontWeight.w600,
                              color: c.inkMuted,
                            ),
                          ),
                        ),
                      if (_resumeMs > 0)
                        Padding(
                          padding: const EdgeInsets.only(top: 6),
                          child: Text(
                            tr('podcastResumed', {
                              'time': formatClockMs(_resumeMs),
                            }),
                            style: TextStyle(
                              fontSize: 11,
                              fontWeight: FontWeight.w700,
                              color: c.accentDeep,
                            ),
                          ),
                        ),
                      Padding(
                        padding: const EdgeInsets.only(top: 8),
                        child: Container(
                          padding: const EdgeInsets.symmetric(
                            horizontal: 9,
                            vertical: 4,
                          ),
                          decoration: BoxDecoration(
                            color: c.accentSoft,
                            borderRadius: BorderRadius.circular(999),
                          ),
                          child: Text(
                            tr('podcastBackground'),
                            style: TextStyle(
                              fontSize: 10.5,
                              fontWeight: FontWeight.w800,
                              color: c.accentDeep,
                            ),
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
                Padding(
                  padding: const EdgeInsets.fromLTRB(18, 14, 18, 0),
                  child: Column(
                    children: [
                      LayoutBuilder(
                        builder: (context, constraints) {
                          final width = constraints.maxWidth;
                          final thumbLeft = width <= 12
                              ? 0.0
                              : (width * progress - 5)
                                  .clamp(0.0, width - 10)
                                  .toDouble();
                          return SizedBox(
                            height: 22,
                            child: Stack(
                              alignment: Alignment.centerLeft,
                              children: [
                                Container(
                                  height: 4,
                                  decoration: BoxDecoration(
                                    color: c.border,
                                    borderRadius: BorderRadius.circular(2),
                                  ),
                                ),
                                FractionallySizedBox(
                                  widthFactor: progress,
                                  child: Container(
                                    height: 4,
                                    decoration: BoxDecoration(
                                      color: c.accent,
                                      borderRadius: BorderRadius.circular(2),
                                    ),
                                  ),
                                ),
                                Positioned(
                                  left: thumbLeft,
                                  child: Container(
                                    width: 10,
                                    height: 10,
                                    decoration: BoxDecoration(
                                      color: c.accent,
                                      shape: BoxShape.circle,
                                      border: Border.all(
                                        color: c.card,
                                        width: 1.5,
                                      ),
                                    ),
                                  ),
                                ),
                              ],
                            ),
                          );
                        },
                      ),
                      const SizedBox(height: 2),
                      Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Text(
                            formatClockMs(currentMs),
                            style: TextStyle(
                              fontSize: 10.5,
                              fontWeight: FontWeight.w700,
                              color: c.inkMuted,
                              fontFeatures: const [
                                FontFeature.tabularFigures(),
                              ],
                            ),
                          ),
                          Text(
                            formatClockMs(durationMs),
                            style: TextStyle(
                              fontSize: 10.5,
                              fontWeight: FontWeight.w700,
                              color: c.inkMuted,
                              fontFeatures: const [
                                FontFeature.tabularFigures(),
                              ],
                            ),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
                Padding(
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.center,
                    children: [
                      _RoundControl(
                        icon: Icons.skip_previous_rounded,
                        label: tr('podcastPrevEpisode'),
                        onTap: () =>
                            _jumpTo((activeIdx < 0 ? 0 : activeIdx) - 1),
                      ),
                      const SizedBox(width: 20),
                      CozyPressable(
                        onTap: player.togglePlay,
                        scaleTo: 0.94,
                        semanticLabel: player.playing
                            ? tr('podcastPause')
                            : tr('podcastPlay'),
                        child: Container(
                          width: 54,
                          height: 54,
                          alignment: Alignment.center,
                          decoration: BoxDecoration(
                            color: c.accent,
                            shape: BoxShape.circle,
                            boxShadow: [
                              BoxShadow(
                                color: c.accent.withOpacity(0.28),
                                blurRadius: 12,
                                offset: const Offset(0, 5),
                              ),
                            ],
                          ),
                          child: Icon(
                            player.playing
                                ? Icons.pause_rounded
                                : Icons.play_arrow_rounded,
                            color: c.brandFg,
                            size: 28,
                          ),
                        ),
                      ),
                      const SizedBox(width: 20),
                      _RoundControl(
                        icon: Icons.skip_next_rounded,
                        label: tr('podcastNextEpisode'),
                        onTap: () => _jumpTo(
                          (activeIdx < 0 ? -1 : activeIdx) + 1,
                        ),
                      ),
                    ],
                  ),
                ),
                Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 16),
                  child: SectionHeading(
                    title: tr('podcastSubsLabel'),
                  ),
                ),
                Expanded(
                  child: ListView.builder(
                    padding: const EdgeInsets.fromLTRB(16, 0, 16, 30),
                    itemCount: data.captions.length,
                    itemBuilder: (context, index) {
                      final item = data.captions[index];
                      final active = index == activeIdx;
                      final translation = index < _translations.length
                          ? _translations[index]
                          : '';
                      return Padding(
                        padding: const EdgeInsets.only(bottom: 6),
                        child: KeyedSubtree(
                          key: index < _captionKeys.length
                              ? _captionKeys[index]
                              : ValueKey('${item.startMs}-$index'),
                          child: GestureDetector(
                            onTap: () => _jumpTo(index),
                            behavior: HitTestBehavior.opaque,
                            child: Container(
                              padding: const EdgeInsets.symmetric(
                                horizontal: 12,
                                vertical: 10,
                              ),
                              decoration: BoxDecoration(
                                color: active
                                    ? Color.alphaBlend(c.accentSoft, c.card)
                                    : c.card,
                                borderRadius: BorderRadius.circular(18),
                                border: Border.all(
                                  color: active ? c.accent : c.cardBorder,
                                  width: active ? 1.2 : 1,
                                ),
                              ),
                              child: Row(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  SizedBox(
                                    width: 40,
                                    child: Padding(
                                      padding: const EdgeInsets.only(top: 2),
                                      child: Text(
                                        formatClockMs(item.startMs),
                                        style: TextStyle(
                                          fontSize: 10.5,
                                          fontWeight: FontWeight.w700,
                                          color: c.inkMuted,
                                          fontFeatures: const [
                                            FontFeature.tabularFigures(),
                                          ],
                                        ),
                                      ),
                                    ),
                                  ),
                                  const SizedBox(width: 6),
                                  Expanded(
                                    child: Column(
                                      crossAxisAlignment:
                                          CrossAxisAlignment.start,
                                      children: [
                                        Text(
                                          item.text,
                                          style: TextStyle(
                                            fontSize: 13,
                                            height: 1.45,
                                            fontWeight: active
                                                ? FontWeight.w700
                                                : FontWeight.w500,
                                            color: c.ink,
                                          ),
                                        ),
                                        if (_showTranslation &&
                                            translation.isNotEmpty)
                                          Padding(
                                            padding:
                                                const EdgeInsets.only(top: 3),
                                            child: Text(
                                              translation,
                                              style: TextStyle(
                                                fontSize: 11.5,
                                                height: 1.45,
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
                        ),
                      );
                    },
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

class _RoundControl extends StatelessWidget {
  const _RoundControl({
    required this.icon,
    required this.label,
    required this.onTap,
  });

  final IconData icon;
  final String label;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Semantics(
      button: true,
      label: label,
      child: GestureDetector(
        onTap: onTap,
        behavior: HitTestBehavior.opaque,
        child: Container(
          width: 38,
          height: 38,
          alignment: Alignment.center,
          decoration: BoxDecoration(
            color: c.card,
            shape: BoxShape.circle,
            border: Border.all(color: c.cardBorder),
          ),
          child: Icon(icon, size: 21, color: c.ink),
        ),
      ),
    );
  }
}
