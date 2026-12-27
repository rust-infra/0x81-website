import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/controllers.dart';
import 'package:inkspeak_app/core/theme.dart';
import 'package:inkspeak_app/widgets/common.dart';
import 'package:provider/provider.dart';

Widget _host(AppThemeName name, Widget child) {
  final controller = ThemeController();
  return ChangeNotifierProvider<ThemeController>.value(
    value: controller,
    child: MaterialApp(
      theme: buildInkTheme(themeByName(name).colors),
      home: Scaffold(body: child),
    ),
  );
}

void main() {
  for (final theme in [AppThemeName.light, AppThemeName.dark]) {
    testWidgets('Cozy shared widgets render in ${theme.name} theme', (
      tester,
    ) async {
      var segmented = '';
      var chip = '';
      await tester.pumpWidget(
        _host(
          theme,
          SingleChildScrollView(
            child: Column(
              children: [
                ScreenHeader(
                  title: 'InkSpeak',
                  subtitle: 'Cozy diorama',
                  showBack: true,
                  onBack: () {},
                ),
                const SectionLabel('Appearance'),
                InkGroup(
                  children: [
                    InkRow(
                      title: 'Theme',
                      subtitle: 'Light or dark',
                      icon: Icons.palette_outlined,
                      badge: 'new',
                      onTap: () {},
                    ),
                    const InkRow(
                        title: 'Auto speak', trailing: SizedBox(width: 30)),
                  ],
                ),
                SegmentedControl(
                  options: const [
                    (key: 'light', label: 'Light'),
                    (key: 'dark', label: 'Dark'),
                  ],
                  value: 'light',
                  onChanged: (value) => segmented = value,
                ),
                ChipSelector(
                  options: const [
                    (key: 'en-US', label: 'en-US'),
                    (key: 'zh-CN', label: 'zh-CN'),
                  ],
                  value: 'en-US',
                  onChanged: (value) => chip = value,
                ),
                const _ButtonSamples(),
                const InkCard(child: Text('Card body')),
              ],
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('InkSpeak'), findsOneWidget);
      expect(find.text('Cozy diorama'), findsOneWidget);
      expect(find.text('Theme'), findsOneWidget);
      expect(find.text('Auto speak'), findsOneWidget);
      expect(find.text('Continue'), findsOneWidget);
      expect(find.text('Card body'), findsOneWidget);

      await tester.tap(find.text('Dark'));
      await tester.pumpAndSettle();
      expect(segmented, 'dark');
      await tester.tap(find.text('zh-CN'));
      await tester.pumpAndSettle();
      expect(chip, 'zh-CN');
    });
  }
}

class _ButtonSamples extends StatelessWidget {
  const _ButtonSamples();

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        PrimaryButton(label: 'Continue', onPressed: () {}),
        const SizedBox(height: 8),
        const SecondaryButton(label: 'Back', onPressed: null),
      ],
    );
  }
}
