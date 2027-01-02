import 'package:flutter_test/flutter_test.dart';
import 'package:inkspeak_app/core/config.dart';
import 'package:inkspeak_app/core/storage.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  setUp(() {
    SharedPreferences.setMockInitialValues({});
  });

  test('environment switch persists and updates all backend bases', () async {
    expect(AppConfig.canSwitchEnvironment, isTrue);

    await AppConfig.loadEnvironment();
    expect(AppConfig.environment, InkEnvironment.dev);
    expect(AppConfig.apiBase, 'http://localhost:8080');
    expect(AppConfig.authBase, 'http://localhost:4329');
    expect(AppConfig.httpApiBase, 'http://localhost:4330');

    await AppConfig.setEnvironment(InkEnvironment.production);
    expect(await AppStorage.getString('inkspeak_environment'), 'production');
    expect(AppConfig.apiBase, 'https://api.0x81.uk');
    expect(AppConfig.authBase, 'https://auth.0x81.uk');
    expect(AppConfig.httpApiBase, 'https://inkspeak.0x81.uk');

    await AppConfig.loadEnvironment();
    expect(AppConfig.environment, InkEnvironment.production);

    await AppConfig.setEnvironment(InkEnvironment.dev);
    expect(AppConfig.environment, InkEnvironment.dev);
    expect(AppConfig.apiBase, 'http://localhost:8080');
    expect(AppConfig.authBase, 'http://localhost:4329');
    expect(AppConfig.httpApiBase, 'http://localhost:4330');
  });
}
