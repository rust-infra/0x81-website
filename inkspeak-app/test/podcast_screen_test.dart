import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/controllers.dart';
import 'package:inkspeak_app/core/i18n.dart';
import 'package:inkspeak_app/core/theme.dart';
import 'package:inkspeak_app/screens/podcast_screen.dart';
import 'package:provider/provider.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  testWidgets('PodcastScreen renders the Rehearse course library', (
    tester,
  ) async {
    SharedPreferences.setMockInitialValues({});
    final theme = ThemeController();
    final locale = LocaleController();
    final speech = SpeechController();
    await theme.load();
    await locale.load();
    await speech.load();

    await tester.pumpWidget(
      MultiProvider(
        providers: [
          ChangeNotifierProvider<ThemeController>.value(value: theme),
          ChangeNotifierProvider<LocaleController>.value(value: locale),
          ChangeNotifierProvider<SpeechController>.value(value: speech),
        ],
        child: MaterialApp(
          theme: buildInkTheme(themeByName(AppThemeName.light).colors),
          home: const Scaffold(body: PodcastScreen()),
        ),
      ),
    );
    await tester.pumpAndSettle();

    // Deck switch segmented control with both books.
    expect(find.text(tr('englishDeck1')), findsOneWidget);
    expect(find.text(tr('englishDeck2')), findsOneWidget);

    // Play all from start.
    expect(find.text(tr('podcastPlayAll')), findsOneWidget);

    // Episode list is grouped by lesson (turn count meta row).
    expect(
      find.textContaining(tr('podcastTurns')),
      findsWidgets,
    );

    // Cache card lives at the bottom of the episode list.
    await tester.scrollUntilVisible(
      find.text(tr('podcastCacheTitle')),
      400,
      scrollable: find.byType(Scrollable).first,
    );
    await tester.pumpAndSettle();
    expect(find.text(tr('podcastCacheTitle')), findsOneWidget);
    expect(find.text(tr('podcastCacheClear')), findsOneWidget);
  });
}
