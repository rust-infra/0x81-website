import { Redirect } from 'expo-router';
import * as Google from 'expo-auth-session/providers/google';
import * as WebBrowser from 'expo-web-browser';
import { useEffect, useRef, useState } from 'react';
import {
  KeyboardAvoidingView,
  Platform,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  View,
} from 'react-native';
import Svg, { Circle, Defs, LinearGradient, Path, Rect, Stop } from 'react-native-svg';
import { MotionPressable } from '../components/MotionPressable';
import { Reveal } from '../components/Reveal';
import { CoachGlyph } from '../components/rehearse/CoachUi';
import {
  googleMobileLogin,
  kimiDevice,
  kimiTokenPoll,
  type KimiDeviceInfo,
} from '../lib/api';
import { useAuth } from '../lib/auth';
import { getGoogleClientId, getGoogleRedirectUri } from '../lib/config';
import { useI18n } from '../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../lib/motion';
import { getHomeColors } from '../lib/cozy-theme';
import { useTheme } from '../lib/theme-context';

function randomDeviceId(): string {
  return `rehearse-${Math.random().toString(36).slice(2)}${Date.now().toString(36)}`;
}

/**
 * 登录页（设计稿第 1 屏）。
 *
 * 结构按稿子：居中的麦克风标记 + 职演 + 一句话 + 场景行，底部两个按钮
 * （Google 主、Kimi 次）+「已有墨言账号」提示。**不出现「注册」**——用户要么
 * 有 0x81 账号，要么就是新用户，两条路都指向同一个按钮。
 *
 * ⚠️ 与稿子的一处有意差异：底部多一个「开发：粘贴 token」的**小字链接**。
 * 本地开发没有 Google/Kimi 账号时，这是唯一能进 App 的路（rehearse-backend
 * 只验签、不签发）。它被刻意降级成 11px 的弱化文本，不参与正式登录的层级。
 */
export default function LoginScreen() {
  const { token, signIn } = useAuth();
  const { theme } = useTheme();
  const { t } = useI18n();
  const reduceMotion = useReducedMotion();
  const cozy = getHomeColors(theme.name);
  const c = theme.colors;
  const [mode, setMode] = useState<'choose' | 'kimi' | 'token'>('choose');
  const [tokenInput, setTokenInput] = useState('');
  const [error, setError] = useState('');
  const [deviceInfo, setDeviceInfo] = useState<KimiDeviceInfo | null>(null);
  const [pollStatus, setPollStatus] = useState('');
  const deviceIdRef = useRef<string>('');
  const pollTimerRef = useRef<ReturnType<typeof setInterval> | null>(null);
  const aliveRef = useRef(true);

  const changeMode = (next: 'choose' | 'kimi' | 'token') => {
    animateNextLayout(reduceMotion);
    setMode(next);
  };

  const [googleRequest, googleResponse, googlePrompt] = Google.useAuthRequest({
    clientId: getGoogleClientId(),
    redirectUri: getGoogleRedirectUri(),
  });

  if (token) {
    return <Redirect href="/(tabs)" />;
  }

  useEffect(() => {
    return () => {
      aliveRef.current = false;
      if (pollTimerRef.current) clearInterval(pollTimerRef.current);
    };
  }, []);

  useEffect(() => {
    if (googleResponse?.type === 'success' && googleResponse.params?.code) {
      void handleGoogleCode(googleResponse.params.code);
    } else if (googleResponse?.type === 'error') {
      setError(t('loginFailed'));
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [googleResponse]);

  const handleGoogleCode = async (code: string) => {
    setError('');
    try {
      const login = await googleMobileLogin(code);
      await signIn(login.token, login.user);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleGoogleLogin = () => {
    if (!getGoogleClientId()) {
      setError(t('googleNotConfigured'));
      return;
    }
    void googlePrompt();
  };

  const startKimiLogin = async () => {
    setError('');
    setPollStatus(t('kimiFetchingCode'));
    try {
      const deviceId = randomDeviceId();
      deviceIdRef.current = deviceId;
      const info = await kimiDevice(deviceId);
      setDeviceInfo(info);
      changeMode('kimi');
      setPollStatus(t('kimiAuthorize'));
      await WebBrowser.openBrowserAsync(info.verification_uri_complete);
      startPolling(info);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setPollStatus('');
    }
  };

  const startPolling = (info: KimiDeviceInfo) => {
    if (pollTimerRef.current) clearInterval(pollTimerRef.current);
    const intervalMs = Math.max(info.interval, 2) * 1000;
    const poll = async () => {
      if (!aliveRef.current) return;
      try {
        const result = await kimiTokenPoll(info.device_code, deviceIdRef.current);
        if (result.status === 'ok') {
          if (pollTimerRef.current) clearInterval(pollTimerRef.current);
          setPollStatus(t('kimiAuthorizing'));
          await signIn(result.token, result.user);
        }
      } catch (err) {
        if (!aliveRef.current) return;
        if (pollTimerRef.current) clearInterval(pollTimerRef.current);
        setError(err instanceof Error ? err.message : String(err));
        setPollStatus('');
      }
    };
    pollTimerRef.current = setInterval(poll, intervalMs);
  };

  const cancelKimi = () => {
    if (pollTimerRef.current) clearInterval(pollTimerRef.current);
    setDeviceInfo(null);
    setPollStatus('');
    setError('');
    changeMode('choose');
  };

  const handleLogin = async () => {
    const value = tokenInput.trim();
    if (!value) {
      setError(t('loginTokenRequired'));
      return;
    }
    await signIn(value, {
      id: 'local',
      name: t('devUserName'),
      email: '',
      avatar: '',
      provider: 'local',
    });
  };

  return (
    <KeyboardAvoidingView
      style={[styles.container, { backgroundColor: c.paper }]}
      behavior={Platform.OS === 'ios' ? 'padding' : undefined}
    >
      <ScrollView
        style={styles.scroll}
        contentContainerStyle={styles.inner}
        keyboardShouldPersistTaps="handled"
        showsVerticalScrollIndicator={false}
      >
        <Reveal style={styles.hero}>
          <View style={styles.artWrap}>
            <LoginArt />
            <View style={[styles.artTag, { backgroundColor: cozy.glassBg, borderColor: cozy.glassBorder, borderWidth: 1 }]}>
              <Text style={[styles.artTagText, { color: c.ink }]}>{t('loginArtTag')}</Text>
            </View>
          </View>
          <View style={[styles.mark, { backgroundColor: c.accentLight }]}>
            <CoachGlyph name="mic" color={c.accent} size={28} />
          </View>
          <Text style={[styles.title, { color: c.ink }]}>{t('appName')}</Text>
          <Text style={[styles.tagline, { color: c.inkLight }]}>{t('appDesc')}</Text>
          <Text style={[styles.scopes, { color: c.inkMuted }]}>{t('loginScopes')}</Text>
        </Reveal>

        <Reveal delay={100} style={styles.actions}>
          {mode === 'choose' && (
            <>
              <MotionPressable
                accessibilityRole="button"
                style={[styles.button, { backgroundColor: c.buttonBg }]}
                onPress={handleGoogleLogin}
              >
                <GoogleGlyph color={c.buttonText} />
                <Text style={[styles.buttonText, { color: c.buttonText }]}>
                  {t('loginGoogle')}
                </Text>
              </MotionPressable>
              <MotionPressable
                accessibilityRole="button"
                style={[styles.ghost, { borderColor: c.border, backgroundColor: c.card }]}
                onPress={startKimiLogin}
              >
                <Text style={[styles.buttonText, { color: c.ink }]}>{t('loginKimi')}</Text>
              </MotionPressable>
              <Text style={[styles.note, { color: c.inkMuted }]}>
                {t('loginExistingAccount')}
              </Text>
              <MotionPressable
                accessibilityRole="button"
                hitSlop={8}
                onPress={() => {
                  setError('');
                  changeMode('token');
                }}
              >
                <Text style={[styles.devLink, { color: c.inkMuted }]}>{t('loginDevToken')}</Text>
              </MotionPressable>
            </>
          )}

          {mode === 'kimi' && deviceInfo && (
            <Reveal style={styles.kimiBox}>
              <Text style={[styles.kimiHint, { color: c.inkMuted }]}>{t('loginHint')}</Text>
              <Text style={[styles.userCode, { color: c.accent }]}>{deviceInfo.user_code}</Text>
              <Text style={[styles.kimiHint, { color: c.inkMuted }]}>{pollStatus}</Text>
              <MotionPressable
                style={[styles.ghost, { borderColor: c.border, backgroundColor: c.card }]}
                onPress={() => WebBrowser.openBrowserAsync(deviceInfo.verification_uri_complete)}
              >
                <Text style={[styles.buttonText, { color: c.ink }]}>{t('openVerify')}</Text>
              </MotionPressable>
              <MotionPressable onPress={cancelKimi}>
                <Text style={[styles.cancel, { color: c.inkMuted }]}>{t('cancel')}</Text>
              </MotionPressable>
            </Reveal>
          )}

          {mode === 'token' && (
            <>
              <TextInput
                style={[
                  styles.input,
                  { backgroundColor: c.inputBg, color: c.ink, borderColor: c.border },
                ]}
                placeholder={t('loginPlaceholder')}
                placeholderTextColor={c.inkMuted}
                value={tokenInput}
                onChangeText={setTokenInput}
                secureTextEntry
                autoCapitalize="none"
                autoCorrect={false}
              />
              <MotionPressable
                style={[styles.button, { backgroundColor: c.buttonBg }]}
                onPress={handleLogin}
              >
                <Text style={[styles.buttonText, { color: c.buttonText }]}>{t('login')}</Text>
              </MotionPressable>
              <MotionPressable onPress={() => changeMode('choose')}>
                <Text style={[styles.cancel, { color: c.inkMuted }]}>{t('back')}</Text>
              </MotionPressable>
            </>
          )}

          {error ? (
            <Reveal>
              <Text style={[styles.error, { color: c.accent }]}>{error}</Text>
            </Reveal>
          ) : null}
        </Reveal>
      </ScrollView>
    </KeyboardAvoidingView>
  );
}

/** 登录页顶部的小舞台插画（对应设计稿 20 屏的 mini-art）。 */
function LoginArt() {
  return (
    <Svg width="100%" height="100%" viewBox="0 0 300 104" preserveAspectRatio="xMidYMid slice">
      <Defs>
        <LinearGradient id="loginBg" x1="0" y1="0" x2="1" y2="1">
          <Stop offset="0" stopColor="#FFE8C8" />
          <Stop offset="1" stopColor="#F2D9B5" />
        </LinearGradient>
      </Defs>
      <Rect width="300" height="104" fill="url(#loginBg)" />
      <Rect x="92" y="18" width="116" height="68" rx="18" fill="#FFF9EC" />
      <Circle cx="150" cy="46" r="16" fill="#FBE7DC" />
      <Path d="M141 64c3-8 15-8 18 0" stroke="#BE452F" strokeWidth="3" fill="none" strokeLinecap="round" />
      <Path d="M144 45h4M153 45h4" stroke="#BE452F" strokeWidth="2.5" strokeLinecap="round" />
      <Path d="M146 52c3 2 6 2 9 0" stroke="#BE452F" strokeWidth="2.5" fill="none" strokeLinecap="round" />
    </Svg>
  );
}

/**
 * Google 的「G」。设计稿里是单色（跟随按钮文字色），不是品牌四色——
 * 主按钮已经是深底白字，再塞四色会抢层级。
 */
function GoogleGlyph({ color, size = 17 }: { color: string; size?: number }) {
  return (
    <Svg width={size} height={size} viewBox="0 0 24 24" fill={color}>
      <Path d="M21.6 12.2c0-.7-.06-1.36-.18-2H12v3.8h5.4a4.6 4.6 0 0 1-2 3v2.5h3.2c1.9-1.74 3-4.3 3-7.3z" />
      <Path d="M12 22c2.7 0 4.96-.9 6.6-2.42l-3.2-2.5c-.9.6-2.04.95-3.4.95-2.6 0-4.8-1.76-5.6-4.12H3.1v2.6A10 10 0 0 0 12 22z" />
      <Path d="M6.4 13.9a6 6 0 0 1 0-3.8V7.5H3.1a10 10 0 0 0 0 9l3.3-2.6z" />
      <Path d="M12 6.06c1.47 0 2.8.5 3.83 1.5l2.86-2.86A10 10 0 0 0 3.1 7.5l3.3 2.6C7.2 7.82 9.4 6.06 12 6.06z" />
    </Svg>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  scroll: { flex: 1 },
  inner: {
    flexGrow: 1,
    paddingHorizontal: 22,
    paddingTop: 24,
    paddingBottom: 28,
    justifyContent: 'center',
  },
  hero: { alignItems: 'center' },
  artWrap: { width: '100%', height: 104, borderRadius: 18, overflow: 'hidden' },
  artTag: {
    position: 'absolute',
    left: 9,
    top: 8,
    borderRadius: 999,
    paddingHorizontal: 9,
    paddingVertical: 4,
  },
  artTagText: { fontSize: 10, fontWeight: '900' },
  mark: {
    width: 58,
    height: 58,
    borderRadius: 20,
    alignItems: 'center',
    justifyContent: 'center',
    marginTop: 12,
    marginBottom: 10,
  },
  title: { fontSize: 22, fontWeight: '900', letterSpacing: 0.2 },
  tagline: { fontSize: 12.5, fontWeight: '600', marginTop: 5, textAlign: 'center' },
  scopes: { fontSize: 10.5, fontWeight: '600', marginTop: 6 },
  actions: { gap: 10, marginTop: 20 },
  button: {
    borderRadius: 999,
    paddingVertical: 14,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 9,
  },
  ghost: {
    borderRadius: 999,
    borderWidth: 1,
    paddingVertical: 13,
    alignItems: 'center',
  },
  buttonText: { fontSize: 15, fontWeight: '900' },
  note: { fontSize: 10.5, lineHeight: 15, textAlign: 'center', marginTop: 2 },
  devLink: { fontSize: 10.5, textAlign: 'center', marginTop: 6, textDecorationLine: 'underline' },
  input: {
    borderWidth: 1,
    borderRadius: 12,
    paddingHorizontal: 14,
    paddingVertical: 12,
    fontSize: 15,
  },
  error: { fontSize: 13, textAlign: 'center' },
  kimiBox: { alignItems: 'center', gap: 10 },
  kimiHint: { fontSize: 13, textAlign: 'center' },
  userCode: { fontSize: 40, fontWeight: '800', letterSpacing: 6, marginVertical: 4 },
  cancel: { fontSize: 13, marginTop: 4, textAlign: 'center' },
});
