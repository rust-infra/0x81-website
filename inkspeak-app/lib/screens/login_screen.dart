import 'dart:async';

import 'package:flutter/foundation.dart' show kDebugMode;
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'package:url_launcher/url_launcher.dart';

import '../core/api.dart';
import '../core/config.dart';
import '../core/context_ext.dart';
import '../core/controllers.dart';
import '../core/i18n.dart';
import '../core/models.dart';
import '../core/page_transitions.dart';
import '../core/theme.dart';
import '../widgets/common.dart';
import '../widgets/cozy_ui.dart';
import '../widgets/home_diorama.dart';
import '../main.dart' as app_main;

class LoginScreen extends StatefulWidget {
  const LoginScreen({super.key});

  @override
  State<LoginScreen> createState() => _LoginScreenState();
}

class _LoginScreenState extends State<LoginScreen> {
  String _mode = 'choose';
  final _tokenController = TextEditingController();
  String _error = '';
  String _pollStatus = '';
  KimiDeviceInfo? _deviceInfo;
  String _deviceId = '';
  Timer? _pollTimer;
  bool _polling = false;
  bool _busy = false;
  bool _disposed = false;

  @override
  void dispose() {
    _disposed = true;
    _pollTimer?.cancel();
    _tokenController.dispose();
    super.dispose();
  }

  Future<void> _startKimiLogin() async {
    setState(() {
      _error = '';
      _busy = true;
      _pollStatus = tr('kimiFetchingCode');
    });
    try {
      final auth = context.read<AuthController>();
      final api = context.read<InkApi>();
      _deviceId = await auth.deviceId();
      if (!mounted) return;
      final info = await api.kimiDevice(_deviceId);
      if (!mounted) return;
      setState(() {
        _deviceInfo = info;
        _mode = 'kimi';
        _pollStatus = tr('kimiAuthorize');
        _busy = false;
      });
      final uri = Uri.tryParse(
        info.verificationUriComplete.isNotEmpty
            ? info.verificationUriComplete
            : info.verificationUri,
      );
      if (uri != null) {
        try {
          await launchUrl(uri, mode: LaunchMode.externalApplication);
        } catch (_) {}
      }
      _startPolling(info);
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _pollStatus = '';
        _error = error.toString();
      });
    }
  }

  void _startPolling(KimiDeviceInfo info) {
    _pollTimer?.cancel();
    final interval = Duration(seconds: info.interval < 2 ? 2 : info.interval);
    _pollTimer = Timer.periodic(interval, (_) async {
      if (_polling || _disposed) return;
      _polling = true;
      try {
        final result = await context.read<InkApi>().kimiTokenPoll(
              deviceCode: info.deviceCode,
              deviceId: _deviceId,
            );
        if (_disposed) return;
        if (result.login != null) {
          _pollTimer?.cancel();
          if (mounted) {
            setState(() => _pollStatus = tr('kimiAuthorizing'));
          }
          if (!mounted) return;
          await context
              .read<AuthController>()
              .signIn(result.login!.token, result.login!.user);
        }
      } catch (error) {
        _pollTimer?.cancel();
        if (!mounted) return;
        setState(() {
          _error = error.toString();
          _pollStatus = '';
        });
      } finally {
        _polling = false;
      }
    });
  }

  void _cancelKimi() {
    _pollTimer?.cancel();
    setState(() {
      _deviceInfo = null;
      _pollStatus = '';
      _error = '';
      _mode = 'choose';
    });
  }

  void _handleGoogleLogin() {
    setState(() => _error = tr('googleNotConfigured'));
  }

  Future<void> _handleTokenLogin() async {
    final value = _tokenController.text.trim();
    if (value.isEmpty) {
      setState(() => _error = tr('loginTokenRequired'));
      return;
    }
    setState(() => _error = '');
    await context.read<AuthController>().signIn(
          value,
          User(
            id: 'local',
            name: tr('devUserName'),
            email: '',
            avatar: '',
            provider: 'local',
          ),
        );
  }

  Future<void> _changeEnvironment(String value) async {
    if (!AppConfig.canSwitchEnvironment) return;
    final next =
        value == 'production' ? InkEnvironment.production : InkEnvironment.dev;
    if (next == AppConfig.environment) return;
    await AppConfig.setEnvironment(next);
    if (!mounted) return;
    setState(() {
      _mode = 'choose';
      _deviceInfo = null;
      _pollStatus = '';
      _error = '';
    });
    showToast(context, tr('environmentRestartHint'));
    await Future<void>.delayed(const Duration(milliseconds: 250));
    await app_main.restartInkSpeakApp();
  }

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Scaffold(
      backgroundColor: c.paper,
      body: Stack(
        children: [
          const Positioned.fill(child: HomeBackdrop()),
          SafeArea(
            child: Center(
              child: SingleChildScrollView(
                padding:
                    const EdgeInsets.symmetric(horizontal: 32, vertical: 24),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    const Center(child: BrandMark(size: 64)),
                    const SizedBox(height: 16),
                    Text(
                      tr('appName'),
                      textAlign: TextAlign.center,
                      style: serifText(
                        fontSize: 32,
                        fontWeight: FontWeight.w800,
                        color: c.ink,
                        height: 1.1,
                      ),
                    ),
                    const SizedBox(height: 8),
                    Text(
                      tr('appDesc'),
                      textAlign: TextAlign.center,
                      style: TextStyle(fontSize: 14, color: c.inkMuted),
                    ),
                    const SizedBox(height: 40),
                    CozySwitcher(
                      key: const ValueKey('login-mode'),
                      alignment: Alignment.topCenter,
                      child: Column(
                        key: ValueKey(_mode == 'kimi' && _deviceInfo == null
                            ? 'kimi-loading'
                            : _mode),
                        mainAxisSize: MainAxisSize.min,
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          if (_mode == 'choose') ...[
                            PrimaryButton(
                              label: tr('loginKimi'),
                              onPressed: _busy ? null : _startKimiLogin,
                              busy: _busy,
                            ),
                            if (kDebugMode) ...[
                              const SizedBox(height: 12),
                              PrimaryButton(
                                label: tr('loginGoogle'),
                                accent: false,
                                onPressed: _handleGoogleLogin,
                              ),
                              const SizedBox(height: 12),
                              SecondaryButton(
                                label: tr('loginToken'),
                                onPressed: () => setState(() {
                                  _error = '';
                                  _mode = 'token';
                                }),
                              ),
                            ],
                          ],
                          if (_mode == 'kimi' && _deviceInfo != null) ...[
                            Text(
                              tr('loginHint'),
                              textAlign: TextAlign.center,
                              style: TextStyle(fontSize: 13, color: c.inkMuted),
                            ),
                            const SizedBox(height: 10),
                            Text(
                              _deviceInfo!.userCode,
                              textAlign: TextAlign.center,
                              style: TextStyle(
                                fontSize: 38,
                                fontWeight: FontWeight.w800,
                                letterSpacing: 6,
                                color: c.accent,
                              ),
                            ),
                            const SizedBox(height: 12),
                            Text(
                              _pollStatus,
                              textAlign: TextAlign.center,
                              style: TextStyle(fontSize: 13, color: c.inkMuted),
                            ),
                            const SizedBox(height: 16),
                            SecondaryButton(
                              label: tr('openVerify'),
                              onPressed: () async {
                                final uri = Uri.tryParse(
                                  _deviceInfo!
                                          .verificationUriComplete.isNotEmpty
                                      ? _deviceInfo!.verificationUriComplete
                                      : _deviceInfo!.verificationUri,
                                );
                                if (uri != null) {
                                  await launchUrl(
                                    uri,
                                    mode: LaunchMode.externalApplication,
                                  );
                                }
                              },
                            ),
                            const SizedBox(height: 14),
                            TextButton(
                              onPressed: _cancelKimi,
                              child: Text(
                                tr('cancel'),
                                style: TextStyle(color: c.inkMuted),
                              ),
                            ),
                          ],
                          if (kDebugMode && _mode == 'token') ...[
                            TextField(
                              controller: _tokenController,
                              obscureText: true,
                              autocorrect: false,
                              enableSuggestions: false,
                              onSubmitted: (_) => _handleTokenLogin(),
                              decoration: InputDecoration(
                                hintText: tr('loginPlaceholder'),
                                fillColor: c.card,
                              ),
                            ),
                            const SizedBox(height: 12),
                            PrimaryButton(
                              label: tr('login'),
                              onPressed: _handleTokenLogin,
                            ),
                            const SizedBox(height: 14),
                            TextButton(
                              onPressed: () => setState(() {
                                _error = '';
                                _mode = 'choose';
                              }),
                              child: Text(
                                tr('back'),
                                style: TextStyle(color: c.inkMuted),
                              ),
                            ),
                          ],
                          if (_error.isNotEmpty) ...[
                            const SizedBox(height: 14),
                            Text(
                              _error,
                              textAlign: TextAlign.center,
                              style: TextStyle(fontSize: 13, color: c.accent),
                            ),
                          ],
                        ],
                      ),
                    ),
                    if (AppConfig.canSwitchEnvironment) ...[
                      const SizedBox(height: 28),
                      Container(
                        padding: const EdgeInsets.fromLTRB(14, 12, 14, 12),
                        decoration: BoxDecoration(
                          color: c.card.withOpacity(c.isDark ? 0.55 : 0.75),
                          borderRadius: BorderRadius.circular(18),
                          border: Border.all(color: c.border),
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              tr('environmentSection'),
                              style: TextStyle(
                                fontSize: 13,
                                fontWeight: FontWeight.w600,
                                color: c.ink,
                              ),
                            ),
                            const SizedBox(height: 10),
                            SegmentedControl(
                              options: [
                                (
                                  key: 'dev',
                                  label: tr('devEnvironment'),
                                ),
                                (
                                  key: 'production',
                                  label: tr('productionEnvironment'),
                                ),
                              ],
                              value: AppConfig.environment.name,
                              onChanged: _changeEnvironment,
                            ),
                            const SizedBox(height: 8),
                            Text(
                              '${AppConfig.apiBase} · ${AppConfig.authBase}',
                              style: TextStyle(
                                fontSize: 11.5,
                                color: c.inkMuted,
                              ),
                            ),
                            const SizedBox(height: 4),
                            Text(
                              tr('environmentRestartHint'),
                              style: TextStyle(
                                fontSize: 11.5,
                                color: c.inkMuted,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ],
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
