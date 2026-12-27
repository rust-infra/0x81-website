import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/page_transitions.dart';
import 'package:inkspeak_app/core/theme.dart';

ThemeData _theme([TargetPlatform? platform]) {
  final theme = buildInkTheme(themeByName(AppThemeName.light).colors);
  return platform == null ? theme : theme.copyWith(platform: platform);
}

/// Finds the FadeTransition opacities that wrap [finder]'s widget.
Iterable<double> _ancestorFades(WidgetTester tester, Finder finder) {
  final ancestors = find.ancestor(
    of: finder,
    matching: find.byType(FadeTransition),
  );
  return tester
      .widgetList<FadeTransition>(ancestors)
      .map((fade) => fade.opacity.value);
}

Widget _launcher({required String routeLabel}) {
  return Builder(
    builder: (context) => Scaffold(
      body: Center(
        child: TextButton(
          onPressed: () => Navigator.of(context).push(
            CozyPageRoute<void>(
              builder: (routeContext) => Scaffold(
                body: Center(
                  child: TextButton(
                    onPressed: () => Navigator.of(routeContext).pop(),
                    child: Text(routeLabel),
                  ),
                ),
              ),
            ),
          ),
          child: const Text('Open'),
        ),
      ),
    ),
  );
}

void main() {
  testWidgets('CozyPageRoute fade-through push/pop does not overlap pages',
      (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: _theme(TargetPlatform.android),
        home: _launcher(routeLabel: 'Second page'),
      ),
    );

    await tester.tap(find.text('Open'));
    await tester.pump();
    // Early in the push the incoming page is still fully transparent while
    // the outgoing page fades away.
    await tester.pump(const Duration(milliseconds: 60));
    expect(find.text('Second page'), findsOneWidget);
    final early = _ancestorFades(tester, find.text('Second page')).toList();
    expect(early, isNotEmpty);
    expect(early.any((value) => value == 0.0), isTrue);

    // Later in the push the incoming page is partially visible.
    await tester.pump(const Duration(milliseconds: 190));
    final mid = _ancestorFades(tester, find.text('Second page')).toList();
    expect(mid.any((value) => value > 0.0 && value < 1.0), isTrue);

    await tester.pumpAndSettle();
    final settled = _ancestorFades(tester, find.text('Second page')).toList();
    expect(settled, isNotEmpty);
    expect(settled.every((value) => value == 1.0), isTrue);

    // Pop mirrors the same non-overlapping fade-through.
    await tester.tap(find.text('Second page'));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 80));
    final popping = _ancestorFades(tester, find.text('Second page')).toList();
    expect(popping.any((value) => value > 0.0 && value < 1.0), isTrue);

    await tester.pumpAndSettle();
    expect(find.text('Second page'), findsNothing);
    expect(find.text('Open'), findsOneWidget);
  });

  testWidgets('CozyPageRoute on iOS keeps the opaque native slide transition',
      (tester) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: _theme(TargetPlatform.iOS),
        home: _launcher(routeLabel: 'Second page'),
      ),
    );

    await tester.tap(find.text('Open'));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 120));
    expect(find.text('Second page'), findsOneWidget);
    // Native Cupertino slide is in use and no fade wrapper makes the incoming
    // page translucent (which caused the shadow seam).
    expect(find.byType(CupertinoPageTransition), findsWidgets);
    expect(
      _ancestorFades(tester, find.text('Second page'))
          .every((value) => value == 1.0),
      isTrue,
    );

    await tester.pumpAndSettle();
    await tester.tap(find.text('Second page'));
    await tester.pump();
    await tester.pump(const Duration(milliseconds: 90));
    expect(find.text('Second page'), findsOneWidget);
    expect(find.byType(CupertinoPageTransition), findsWidgets);

    await tester.pumpAndSettle();
    expect(find.text('Second page'), findsNothing);
    expect(find.text('Open'), findsOneWidget);
  });

  testWidgets('CozySwitcher cross-fades keyed children', (tester) async {
    var showSecond = false;
    late StateSetter setState;

    await tester.pumpWidget(
      MaterialApp(
        home: StatefulBuilder(
          builder: (context, setLocalState) {
            setState = setLocalState;
            return Center(
              child: CozySwitcher(
                child: showSecond
                    ? const Text('Second', key: ValueKey('second'))
                    : const Text('First', key: ValueKey('first')),
              ),
            );
          },
        ),
      ),
    );
    expect(find.text('First'), findsOneWidget);

    setState(() => showSecond = true);
    await tester.pump();
    // First half: outgoing fades out while incoming stays fully hidden, so
    // the two never overlap translucently.
    await tester.pump(const Duration(milliseconds: 80));
    expect(find.text('First'), findsOneWidget);
    expect(find.text('Second'), findsOneWidget);
    final early = tester
        .widgetList<Opacity>(find.byType(Opacity))
        .map((widget) => widget.opacity)
        .toList();
    expect(early.any((value) => value > 0.0 && value < 1.0), isTrue);
    expect(early.any((value) => value == 0.0), isTrue);

    // Second half: incoming fades in after outgoing has finished.
    await tester.pump(const Duration(milliseconds: 160));
    final late = tester
        .widgetList<Opacity>(find.byType(Opacity))
        .map((widget) => widget.opacity)
        .toList();
    expect(late.any((value) => value > 0.0 && value < 1.0), isTrue);

    await tester.pumpAndSettle();
    expect(find.text('First'), findsNothing);
    expect(find.text('Second'), findsOneWidget);
  });

  testWidgets('CozySwitcher swaps instantly when animations are disabled',
      (tester) async {
    var showSecond = false;
    late StateSetter setState;

    await tester.pumpWidget(
      MaterialApp(
        home: MediaQuery(
          data: const MediaQueryData(disableAnimations: true),
          child: StatefulBuilder(
            builder: (context, setLocalState) {
              setState = setLocalState;
              return Center(
                child: CozySwitcher(
                  child: showSecond
                      ? const Text('Second', key: ValueKey('second'))
                      : const Text('First', key: ValueKey('first')),
                ),
              );
            },
          ),
        ),
      ),
    );

    setState(() => showSecond = true);
    await tester.pump();
    expect(find.text('First'), findsNothing);
    expect(find.text('Second'), findsOneWidget);
  });
}
