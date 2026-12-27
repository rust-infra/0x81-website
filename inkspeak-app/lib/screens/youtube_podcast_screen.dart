import 'dart:async';
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:http/http.dart' as http;
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/page_transitions.dart';
import '../core/podcast_storage.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import '../widgets/home_diorama.dart';
import 'podcast_player_screen.dart';

class YoutubePodcastScreen extends StatefulWidget {
  const YoutubePodcastScreen({super.key});

  @override
  State<YoutubePodcastScreen> createState() => _YoutubePodcastScreenState();
}

class _YoutubePodcastScreenState extends State<YoutubePodcastScreen> {
  final _queryController = TextEditingController();
  String _mode = 'home';
  List<PodcastSearchItem> _results = const [];
  List<RecentPodcast> _recent = const [];
  bool _loading = false;
  bool _loadingMore = false;
  bool _disabled = false;
  String _error = '';
  String _nextPageToken = '';
  String _searchedQuery = '';
  String _apiKey = '';

  @override
  void initState() {
    super.initState();
    _loadConfig();
    _loadRecent();
  }

  @override
  void dispose() {
    _queryController.dispose();
    super.dispose();
  }

  Future<void> _loadConfig() async {
    try {
      final config = await context.read<InkApi>().getAppConfig();
      if (!mounted) return;
      setState(() {
        _apiKey = config.podcast.youtubeApiKey;
        _disabled = !config.podcast.appEnabled;
      });
    } catch (_) {}
  }

  Future<void> _loadRecent() async {
    final recent = await PodcastStorage.loadRecent();
    if (!mounted) return;
    setState(() => _recent = recent);
  }

  List<PodcastSearchItem> _parseItems(dynamic body) {
    final rawItems =
        body is Map && body['items'] is List ? body['items'] as List : const [];
    final items = <PodcastSearchItem>[];
    for (final raw in rawItems) {
      if (raw is! Map) continue;
      final idMap = raw['id'];
      final snippet = raw['snippet'];
      final id = idMap is Map ? '${idMap['videoId'] ?? ''}' : '';
      if (id.isEmpty || snippet is! Map) continue;
      String? thumbnail;
      final thumbs = snippet['thumbnails'];
      if (thumbs is Map) {
        final high = thumbs['high'];
        final def = thumbs['default'];
        if (high is Map && high['url'] != null) {
          thumbnail = '${high['url']}';
        } else if (def is Map && def['url'] != null) {
          thumbnail = '${def['url']}';
        }
      }
      items.add(
        PodcastSearchItem(
          id: id,
          title: '${snippet['title'] ?? ''}',
          channel: '${snippet['channelTitle'] ?? ''}',
          thumbnail: thumbnail,
        ),
      );
    }
    return items;
  }

  Future<void> _search() async {
    final query = _queryController.text.trim();
    if (query.isEmpty || _loading) return;
    if (_apiKey.isEmpty) {
      setState(() => _error = tr('podcastNoKey'));
      return;
    }
    _searchedQuery = query;
    final cached = await PodcastStorage.loadSearchCache(query);
    if (!mounted) return;
    if (cached != null) {
      setState(() {
        _results = cached.items;
        _nextPageToken = cached.nextPageToken;
        _mode = 'results';
        _error = '';
        _loading = true;
      });
    } else {
      setState(() {
        _loading = true;
        _error = '';
      });
    }
    try {
      final uri = Uri.https(
        'www.googleapis.com',
        '/youtube/v3/search',
        {
          'part': 'snippet',
          'type': 'video',
          'maxResults': '20',
          'q': query,
          'key': _apiKey,
        },
      );
      final response = await http.get(uri).timeout(const Duration(seconds: 12));
      final body = jsonDecode(response.body);
      final items = _parseItems(body);
      final token = body is Map ? '${body['nextPageToken'] ?? ''}' : '';
      if (!mounted) return;
      setState(() {
        _results = items;
        _nextPageToken = token;
        _mode = 'results';
      });
      if (items.isNotEmpty) {
        unawaited(PodcastStorage.saveSearchCache(query, items, token));
      }
    } catch (error) {
      if (!mounted) return;
      if (cached == null) {
        final message = error is TimeoutException
            ? tr('podcastSearchTimeout')
            : error.toString();
        setState(() => _error = message);
      }
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  Future<void> _loadMore() async {
    final query = _searchedQuery;
    if (query.isEmpty || _nextPageToken.isEmpty || _loadingMore || _loading) {
      return;
    }
    setState(() => _loadingMore = true);
    try {
      final uri = Uri.https(
        'www.googleapis.com',
        '/youtube/v3/search',
        {
          'part': 'snippet',
          'type': 'video',
          'maxResults': '20',
          'q': query,
          'pageToken': _nextPageToken,
          'key': _apiKey,
        },
      );
      final response = await http.get(uri).timeout(const Duration(seconds: 12));
      final body = jsonDecode(response.body);
      final items = _parseItems(body);
      if (!mounted) return;
      setState(() {
        final seen = _results.map((item) => item.id).toSet();
        _results = [
          ..._results,
          ...items.where((item) => !seen.contains(item.id)),
        ];
        _nextPageToken = body is Map ? '${body['nextPageToken'] ?? ''}' : '';
      });
    } catch (_) {
      // Keep already loaded results.
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  Future<void> _openPlayer(
    String url, {
    required String title,
    required String channel,
    String? thumbnail,
  }) async {
    await Navigator.of(context).push(
      CozyPageRoute(
        builder: (_) => PodcastPlayerScreen(
          url: url,
          title: title,
          channel: channel,
          thumbnail: thumbnail,
        ),
      ),
    );
    _loadRecent();
  }

  Widget _podcastCard({
    required String id,
    required String title,
    required String channel,
    required String? thumbnail,
    required VoidCallback onTap,
  }) {
    final c = context.ink;
    return CozyPressable(
      onTap: onTap,
      scaleTo: 0.99,
      semanticLabel: title,
      child: Container(
        margin: const EdgeInsets.only(bottom: 10),
        padding: const EdgeInsets.all(10),
        decoration: BoxDecoration(
          color: c.card,
          borderRadius: BorderRadius.circular(22),
          border: Border.all(color: c.cardBorder),
          boxShadow: [
            BoxShadow(
              color: c.shadow.withOpacity(c.shadowOpacity * 0.36),
              blurRadius: 14,
              offset: const Offset(0, 6),
            ),
          ],
        ),
        child: Row(
          children: [
            ClipRRect(
              borderRadius: BorderRadius.circular(14),
              child: SizedBox(
                width: 104,
                height: 62,
                child: thumbnail != null && thumbnail.isNotEmpty
                    ? Image.network(
                        thumbnail,
                        fit: BoxFit.cover,
                        errorBuilder: (_, __, ___) => Container(
                          color: c.amberSoft,
                          alignment: Alignment.center,
                          child: Icon(
                            Icons.podcasts_rounded,
                            color: c.amberDeep,
                            size: 22,
                          ),
                        ),
                      )
                    : Container(
                        color: c.amberSoft,
                        alignment: Alignment.center,
                        child: Icon(
                          Icons.podcasts_rounded,
                          color: c.amberDeep,
                          size: 22,
                        ),
                      ),
              ),
            ),
            const SizedBox(width: 11),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    title,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: 12.5,
                      fontWeight: FontWeight.w800,
                      height: 1.35,
                      color: c.ink,
                    ),
                  ),
                  if (channel.isNotEmpty)
                    Padding(
                      padding: const EdgeInsets.only(top: 3),
                      child: Text(
                        channel,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: 11,
                          fontWeight: FontWeight.w600,
                          color: c.inkMuted,
                        ),
                      ),
                    ),
                ],
              ),
            ),
            const SizedBox(width: 4),
            Icon(
              Icons.chevron_right_rounded,
              size: 18,
              color: c.inkMuted.withOpacity(0.6),
            ),
          ],
        ),
      ),
    );
  }

  Widget _searchField(BuildContext context) {
    final c = context.ink;
    return Container(
      height: 46,
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: c.cardBorder),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(c.shadowOpacity * 0.25),
            blurRadius: 10,
            offset: const Offset(0, 4),
          ),
        ],
      ),
      alignment: Alignment.center,
      child: TextField(
        controller: _queryController,
        onSubmitted: (_) => _search(),
        autocorrect: false,
        enableSuggestions: false,
        textInputAction: TextInputAction.search,
        style: TextStyle(fontSize: 13, color: c.ink),
        decoration: InputDecoration(
          hintText: tr('podcastSearchPlaceholder'),
          hintStyle: TextStyle(fontSize: 12.5, color: c.inkMuted),
          prefixIcon: Icon(
            Icons.search_rounded,
            size: 19,
            color: c.inkMuted,
          ),
          border: InputBorder.none,
          contentPadding: const EdgeInsets.symmetric(
            vertical: 13,
            horizontal: 14,
          ),
        ),
      ),
    );
  }

  Widget _searchButton(BuildContext context) {
    final c = context.ink;
    return CozyPressable(
      onTap: _loading ? null : _search,
      scaleTo: 0.96,
      semanticLabel: tr('search'),
      child: Container(
        height: 46,
        constraints: const BoxConstraints(minWidth: 72),
        alignment: Alignment.center,
        padding: const EdgeInsets.symmetric(horizontal: 16),
        decoration: BoxDecoration(
          color: _loading ? c.inkMuted : c.ctaBg,
          borderRadius: BorderRadius.circular(999),
          boxShadow: [
            BoxShadow(
              color: c.shadow.withOpacity(c.isDark ? 0.35 : 0.18),
              blurRadius: 10,
              offset: const Offset(0, 5),
            ),
          ],
        ),
        child: _loading
            ? SizedBox(
                width: 18,
                height: 18,
                child: CircularProgressIndicator(
                  color: c.ctaText,
                  strokeWidth: 2,
                ),
              )
            : Text(
                tr('search'),
                style: TextStyle(
                  color: c.ctaText,
                  fontSize: 13,
                  fontWeight: FontWeight.w800,
                ),
              ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final bodyKey = _disabled
        ? 'disabled'
        : _mode == 'home'
            ? 'home'
            : _loading
                ? 'results-loading'
                : _results.isEmpty
                    ? 'results-empty'
                    : 'results';
    return Scaffold(
      backgroundColor: context.ink.paper,
      body: CozySwitcher(
        duration: const Duration(milliseconds: 300),
        fit: StackFit.expand,
        child: KeyedSubtree(
          key: ValueKey('youtube-$bodyKey'),
          child: _buildBody(context),
        ),
      ),
    );
  }

  Widget _buildBody(BuildContext context) {
    final c = context.ink;
    if (_disabled) {
      return Stack(
        children: [
          const Positioned.fill(child: HomeBackdrop()),
          SafeArea(
            bottom: false,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                ScreenHeader(
                  title: tr('youtubePodcast'),
                  showBack: true,
                  onBack: () => Navigator.of(context).maybePop(),
                ),
                Expanded(
                  child: Center(
                    child: Padding(
                      padding: const EdgeInsets.all(30),
                      child: Text(
                        tr('podcastDisabled'),
                        textAlign: TextAlign.center,
                        style: TextStyle(fontSize: 13, color: c.inkMuted),
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      );
    }
    if (_mode == 'home') {
      return Stack(
        children: [
          const Positioned.fill(child: HomeBackdrop()),
          SafeArea(
            bottom: false,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                ScreenHeader(
                  title: tr('youtubePodcast'),
                  showBack: true,
                  onBack: () => Navigator.of(context).maybePop(),
                ),
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 0, 16, 4),
                  child: Row(
                    children: [
                      Expanded(child: _searchField(context)),
                      const SizedBox(width: 10),
                      _searchButton(context),
                    ],
                  ),
                ),
                if (_error.isNotEmpty)
                  Padding(
                    padding: const EdgeInsets.fromLTRB(22, 10, 22, 0),
                    child: Text(
                      _error,
                      style: TextStyle(fontSize: 12, color: c.accentDeep),
                    ),
                  ),
                Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 14),
                  child: SectionHeading(
                    title: tr('podcastRecent'),
                    meta: _recent.isEmpty ? null : '${_recent.length}',
                  ),
                ),
                Expanded(
                  child: _recent.isEmpty
                      ? Center(
                          child: Padding(
                            padding: const EdgeInsets.symmetric(horizontal: 30),
                            child: EmptyHint(tr('podcastRecentEmpty')),
                          ),
                        )
                      : ListView(
                          padding: const EdgeInsets.fromLTRB(16, 0, 16, 140),
                          children: _recent
                              .map(
                                (item) => _podcastCard(
                                  id: item.id,
                                  title: item.title,
                                  channel: item.channel,
                                  thumbnail: item.thumbnail,
                                  onTap: () => _openPlayer(
                                    item.url,
                                    title: item.title,
                                    channel: item.channel,
                                    thumbnail: item.thumbnail,
                                  ),
                                ),
                              )
                              .toList(),
                        ),
                ),
              ],
            ),
          ),
        ],
      );
    }

    return Stack(
      children: [
        const Positioned.fill(child: HomeBackdrop()),
        SafeArea(
          bottom: false,
          child: Column(
            children: [
              ScreenHeader(
                title: tr('podcastSearchResults'),
                showBack: true,
                onBack: () => setState(() {
                  _mode = 'home';
                  _error = '';
                }),
              ),
              if (_error.isNotEmpty)
                Padding(
                  padding: const EdgeInsets.fromLTRB(22, 0, 22, 8),
                  child: Text(
                    _error,
                    style: TextStyle(fontSize: 12, color: c.accentDeep),
                  ),
                ),
              Expanded(
                child: _loading
                    ? const LoadingView()
                    : _results.isEmpty
                        ? Center(
                            child: Padding(
                              padding:
                                  const EdgeInsets.symmetric(horizontal: 30),
                              child: EmptyHint(tr('podcastNoResults')),
                            ),
                          )
                        : ListView(
                            padding: const EdgeInsets.fromLTRB(16, 0, 16, 140),
                            children: [
                              for (final item in _results)
                                _podcastCard(
                                  id: item.id,
                                  title: item.title,
                                  channel: item.channel,
                                  thumbnail: item.thumbnail,
                                  onTap: () => _openPlayer(
                                    'https://www.youtube.com/watch?v=${item.id}',
                                    title: item.title,
                                    channel: item.channel,
                                    thumbnail: item.thumbnail,
                                  ),
                                ),
                              if (_nextPageToken.isNotEmpty)
                                Center(
                                  child: Padding(
                                    padding: const EdgeInsets.only(
                                      top: 4,
                                      bottom: 12,
                                    ),
                                    child: GestureDetector(
                                      onTap: _loadingMore ? null : _loadMore,
                                      child: Container(
                                        padding: const EdgeInsets.symmetric(
                                          horizontal: 20,
                                          vertical: 8,
                                        ),
                                        decoration: BoxDecoration(
                                          color: c.card,
                                          borderRadius:
                                              BorderRadius.circular(999),
                                          border: Border.all(
                                            color: c.cardBorder,
                                          ),
                                        ),
                                        child: _loadingMore
                                            ? SizedBox(
                                                width: 16,
                                                height: 16,
                                                child:
                                                    CircularProgressIndicator(
                                                  strokeWidth: 2,
                                                  color: c.accent,
                                                ),
                                              )
                                            : Text(
                                                tr('podcastLoadMore'),
                                                style: TextStyle(
                                                  fontSize: 12.5,
                                                  fontWeight: FontWeight.w800,
                                                  color: c.ink,
                                                ),
                                              ),
                                      ),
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
    );
  }
}
