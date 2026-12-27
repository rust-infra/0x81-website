import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

import '../core/api.dart';
import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/page_transitions.dart';
import 'coach_screen.dart';
import 'home_screen.dart';
import 'podcast_mini_player.dart';
import 'podcast_screen.dart';
import 'settings_screen.dart';
import 'stats_screen.dart';

class MainShell extends StatefulWidget {
  const MainShell({super.key});

  @override
  State<MainShell> createState() => _MainShellState();
}

class _MainShellState extends State<MainShell> {
  String _selected = 'home';
  // The Rehearse podcast library is bundled in the app. Keep it available
  // while the remote feature flag loads, otherwise a slow/failed /api/config
  // leaves a visible but unclickable Podcast entry on Home.
  bool _podcastEnabled = true;

  @override
  void initState() {
    super.initState();
    _loadConfig();
  }

  Future<void> _loadConfig() async {
    try {
      final config = await context.read<InkApi>().getAppConfig();
      if (!mounted) return;
      setState(() {
        _podcastEnabled = config.podcast.appEnabled;
        if (!_podcastEnabled && _selected == 'podcast') {
          _selected = 'home';
        }
      });
    } catch (_) {
      // Keep the bundled podcast available when config cannot be loaded.
    }
  }

  List<_TabItem> get _tabs => [
        const _TabItem(
            'home', 'tabHome', Icons.home_outlined, Icons.home_rounded),
        const _TabItem(
          'coach',
          'tabCoach',
          Icons.record_voice_over_outlined,
          Icons.record_voice_over_rounded,
        ),
        if (_podcastEnabled)
          const _TabItem(
              'podcast', 'tabPodcast', Icons.podcasts_outlined, Icons.podcasts),
        const _TabItem('stats', 'tabStats', Icons.bar_chart_outlined,
            Icons.bar_chart_rounded),
        const _TabItem(
          'settings',
          'tabSettings',
          Icons.settings_outlined,
          Icons.settings_rounded,
        ),
      ];

  Widget _pageFor(String key) {
    switch (key) {
      case 'coach':
        return const CoachScreen();
      case 'podcast':
        return const PodcastScreen();
      case 'stats':
        return const StatsScreen();
      case 'settings':
        return const SettingsScreen();
      default:
        return HomeScreen(
          podcastEnabled: _podcastEnabled,
          onSelectTab: _selectTab,
        );
    }
  }

  void _selectTab(String key) {
    if (!mounted || key == _selected) return;
    if (key == 'podcast' && !_podcastEnabled) return;
    if (!_tabs.any((tab) => tab.key == key)) return;
    setState(() => _selected = key);
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final tabs = _tabs;
    final selectedKey =
        tabs.any((tab) => tab.key == _selected) ? _selected : 'home';
    return Scaffold(
      backgroundColor: c.paper,
      body: Stack(
        children: [
          Positioned.fill(
            child: CozySwitcher(
              duration: const Duration(milliseconds: 280),
              offset: const Offset(0, 0.02),
              scale: 1,
              fit: StackFit.expand,
              child: KeyedSubtree(
                key: ValueKey(selectedKey),
                child: _pageFor(selectedKey),
              ),
            ),
          ),
          Positioned(
            left: 0,
            right: 0,
            bottom: 0,
            child: SafeArea(
              top: false,
              minimum: const EdgeInsets.only(bottom: 8),
              child: Padding(
                padding: const EdgeInsets.symmetric(horizontal: 22),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    const PodcastMiniPlayer(),
                    const SizedBox(height: 8),
                    _InkTabBar(
                      tabs: tabs,
                      selected: selectedKey,
                      onSelect: _selectTab,
                    ),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _TabItem {
  const _TabItem(this.key, this.titleKey, this.icon, this.activeIcon);

  final String key;
  final String titleKey;
  final IconData icon;
  final IconData activeIcon;
}

class _InkTabBar extends StatelessWidget {
  const _InkTabBar({
    required this.tabs,
    required this.selected,
    required this.onSelect,
  });

  final List<_TabItem> tabs;
  final String selected;
  final ValueChanged<String> onSelect;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Container(
      height: 58,
      decoration: BoxDecoration(
        color: c.navBg,
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: c.border),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(c.tabShadowOpacity),
            blurRadius: 18,
            offset: const Offset(0, 4),
          ),
        ],
      ),
      child: Row(
        children: tabs.map((tab) {
          final active = tab.key == selected;
          final label = tr(tab.titleKey);
          return Expanded(
            child: Semantics(
              label: label,
              selected: active,
              button: true,
              child: Tooltip(
                message: label,
                child: InkWell(
                  onTap: () => onSelect(tab.key),
                  borderRadius: BorderRadius.circular(999),
                  child: Center(
                    child: Container(
                      padding: const EdgeInsets.symmetric(
                          horizontal: 13, vertical: 3),
                      decoration: BoxDecoration(
                        color: active ? c.accentLight : Colors.transparent,
                        borderRadius: BorderRadius.circular(999),
                      ),
                      child: Icon(
                        active ? tab.activeIcon : tab.icon,
                        size: 20,
                        color: active ? c.ink : c.navText,
                      ),
                    ),
                  ),
                ),
              ),
            ),
          );
        }).toList(),
      ),
    );
  }
}
