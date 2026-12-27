import 'storage.dart';

const _recentKey = 'podcast_recent';
const _searchCacheKey = 'podcast_search_cache';
const _progressKey = 'podcast_progress';

class PodcastSearchItem {
  const PodcastSearchItem({
    required this.id,
    required this.title,
    required this.channel,
    required this.thumbnail,
  });

  final String id;
  final String title;
  final String channel;
  final String? thumbnail;

  factory PodcastSearchItem.fromJson(Map<String, dynamic> json) =>
      PodcastSearchItem(
        id: '${json['id'] ?? ''}',
        title: '${json['title'] ?? ''}',
        channel: '${json['channel'] ?? ''}',
        thumbnail: json['thumbnail']?.toString(),
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'title': title,
        'channel': channel,
        'thumbnail': thumbnail,
      };
}

class RecentPodcast {
  const RecentPodcast({
    required this.id,
    required this.title,
    required this.channel,
    required this.thumbnail,
    required this.url,
    required this.at,
  });

  final String id;
  final String title;
  final String channel;
  final String? thumbnail;
  final String url;
  final int at;

  factory RecentPodcast.fromJson(Map<String, dynamic> json) => RecentPodcast(
        id: '${json['id'] ?? ''}',
        title: '${json['title'] ?? ''}',
        channel: '${json['channel'] ?? ''}',
        thumbnail: json['thumbnail']?.toString(),
        url: '${json['url'] ?? ''}',
        at: (json['at'] as num?)?.toInt() ?? 0,
      );

  Map<String, dynamic> toJson() => {
        'id': id,
        'title': title,
        'channel': channel,
        'thumbnail': thumbnail,
        'url': url,
        'at': at,
      };
}

class _CachedSearch {
  const _CachedSearch({
    required this.query,
    required this.at,
    required this.items,
    required this.nextPageToken,
  });

  final String query;
  final int at;
  final List<PodcastSearchItem> items;
  final String nextPageToken;

  factory _CachedSearch.fromJson(Map<String, dynamic> json) => _CachedSearch(
        query: '${json['query'] ?? ''}',
        at: (json['at'] as num?)?.toInt() ?? 0,
        items: (json['items'] is List ? json['items'] as List : const [])
            .whereType<Map>()
            .map((e) => PodcastSearchItem.fromJson(
                  e.map((k, v) => MapEntry(k.toString(), v)),
                ))
            .toList(),
        nextPageToken: '${json['next_page_token'] ?? ''}',
      );

  Map<String, dynamic> toJson() => {
        'query': query,
        'at': at,
        'items': items.map((e) => e.toJson()).toList(),
        'next_page_token': nextPageToken,
      };
}

class CachedSearchResult {
  const CachedSearchResult({required this.items, required this.nextPageToken});

  final List<PodcastSearchItem> items;
  final String nextPageToken;
}

class PodcastProgress {
  const PodcastProgress({
    required this.at,
    required this.positionMs,
    required this.durationMs,
  });

  final int at;
  final int positionMs;
  final int durationMs;

  factory PodcastProgress.fromJson(Map<String, dynamic> json) =>
      PodcastProgress(
        at: (json['at'] as num?)?.toInt() ?? 0,
        positionMs: (json['position_ms'] as num?)?.toInt() ?? 0,
        durationMs: (json['duration_ms'] as num?)?.toInt() ?? 0,
      );

  Map<String, dynamic> toJson() => {
        'at': at,
        'position_ms': positionMs,
        'duration_ms': durationMs,
      };
}

class PodcastStorage {
  static Future<List<RecentPodcast>> loadRecent() async {
    final raw = await AppStorage.getJson(_recentKey);
    if (raw is! List) return [];
    final items = raw
        .whereType<Map>()
        .map((e) => RecentPodcast.fromJson(
              e.map((k, v) => MapEntry(k.toString(), v)),
            ))
        .toList();
    items.sort((a, b) => b.at.compareTo(a.at));
    return items;
  }

  static Future<void> saveRecent(RecentPodcast item) async {
    try {
      final current = await loadRecent();
      final next = [item, ...current.where((r) => r.id != item.id)]
        ..sort((a, b) => b.at.compareTo(a.at));
      await AppStorage.setJson(
        _recentKey,
        next.take(10).map((e) => e.toJson()).toList(),
      );
    } catch (_) {
      // Best-effort; never block playback on recent history.
    }
  }

  static Future<CachedSearchResult?> loadSearchCache(String query) async {
    final raw = await AppStorage.getJson(_searchCacheKey);
    if (raw is! List) return null;
    for (final entry in raw.whereType<Map>()) {
      final cached = _CachedSearch.fromJson(
        entry.map((k, v) => MapEntry(k.toString(), v)),
      );
      if (cached.query == query) {
        return CachedSearchResult(
          items: cached.items,
          nextPageToken: cached.nextPageToken,
        );
      }
    }
    return null;
  }

  static Future<void> saveSearchCache(
    String query,
    List<PodcastSearchItem> items,
    String nextPageToken,
  ) async {
    try {
      final raw = await AppStorage.getJson(_searchCacheKey);
      final cached = raw is List
          ? raw
              .whereType<Map>()
              .map((e) => _CachedSearch.fromJson(
                    e.map((k, v) => MapEntry(k.toString(), v)),
                  ))
              .toList()
          : <_CachedSearch>[];
      final next = [
        _CachedSearch(
          query: query,
          at: DateTime.now().millisecondsSinceEpoch,
          items: items,
          nextPageToken: nextPageToken,
        ),
        ...cached.where((c) => c.query != query),
      ]..sort((a, b) => b.at.compareTo(a.at));
      await AppStorage.setJson(
        _searchCacheKey,
        next.take(20).map((e) => e.toJson()).toList(),
      );
    } catch (_) {
      // Cache is only an accelerator.
    }
  }

  static Future<PodcastProgress?> loadProgress(String videoId) async {
    final raw = await AppStorage.getJson(_progressKey);
    if (raw is! Map) return null;
    final entry = raw[videoId];
    if (entry is! Map) return null;
    return PodcastProgress.fromJson(
        entry.map((k, v) => MapEntry(k.toString(), v)));
  }

  static Future<void> saveProgress(
      String videoId, PodcastProgress progress) async {
    try {
      final raw = await AppStorage.getJson(_progressKey);
      final map = <String, PodcastProgress>{};
      if (raw is Map) {
        raw.forEach((key, value) {
          if (value is Map) {
            map[key.toString()] = PodcastProgress.fromJson(
              value.map((k, v) => MapEntry(k.toString(), v)),
            );
          }
        });
      }
      map[videoId] = progress;
      final entries = map.entries.toList()
        ..sort((a, b) => b.value.at.compareTo(a.value.at));
      await AppStorage.setJson(
        _progressKey,
        {for (final entry in entries.take(30)) entry.key: entry.value.toJson()},
      );
    } catch (_) {
      // Progress is best-effort.
    }
  }

  static Future<void> clearProgress(String videoId) async {
    final raw = await AppStorage.getJson(_progressKey);
    if (raw is! Map || !raw.containsKey(videoId)) return;
    final next = raw.map((k, v) => MapEntry(k.toString(), v))..remove(videoId);
    await AppStorage.setJson(_progressKey, next);
  }
}
