import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/api.dart';
import 'package:inkspeak_app/core/api_client.dart';
import 'package:inkspeak_app/core/controllers.dart';
import 'package:inkspeak_app/core/i18n.dart';
import 'package:inkspeak_app/core/theme.dart';
import 'package:inkspeak_app/screens/login_screen.dart';
import 'package:provider/provider.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  testWidgets('InkSpeak login screen renders and opens token login', (
    tester,
  ) async {
    SharedPreferences.setMockInitialValues({});
    final themeController = ThemeController();
    final localeController = LocaleController();
    final authController = AuthController();
    await themeController.load();
    await localeController.load();
    await authController.load();
    final api = InkApi(
      InkApiClient(
        baseUrl: 'http://localhost:4323',
        authBase: 'http://localhost:4323',
        getToken: () async => authController.token,
      ),
    );

    await tester.pumpWidget(
      MultiProvider(
        providers: [
          ChangeNotifierProvider.value(value: themeController),
          ChangeNotifierProvider.value(value: localeController),
          ChangeNotifierProvider.value(value: authController),
          Provider<InkApi>.value(value: api),
        ],
        child: MaterialApp(
          theme: buildInkTheme(themeController.colors),
          home: const LoginScreen(),
        ),
      ),
    );

    expect(find.text('InkSpeak'), findsOneWidget);
    expect(find.text(tr('loginKimi')), findsOneWidget);

    await tester.tap(find.text(tr('loginToken')));
    await tester.pumpAndSettle();
    expect(find.byType(TextField), findsOneWidget);
    expect(find.text(tr('login')), findsOneWidget);
  });
}
