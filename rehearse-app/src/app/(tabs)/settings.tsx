import AsyncStorage from '@react-native-async-storage/async-storage';
import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';
import {
  FlatList,
  Modal,
  Pressable,
  ScrollView,
  StyleSheet,
  Switch,
  Text,
  View,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { MotionPressable } from '../../components/MotionPressable';
import { Reveal } from '../../components/Reveal';
import { Group, SectionLabel } from '../../components/Group';
import Segmented from '../../components/Segmented';
import { useAuth } from '../../lib/auth';
import { useI18n } from '../../lib/i18n';
import { getSyncedSettings, putSyncedSettings } from '../../lib/rehearse-api-runtime';
import {
  DEFAULT_REHEARSE_PREFS,
  loadRehearsePrefs,
  saveRehearsePrefs,
} from '../../lib/rehearse-storage';
import { applySyncedSettings, buildSyncedSettings } from '../../lib/rehearse-sync';
import type { CoachLanguage, CoachPrefs } from '../../lib/rehearse-types';
import {
  clearAudioCache,
  getSpeechSettings,
  resetSpeechSettings,
  saveSpeechSettings,
  speak,
  type SpeechSettings,
  type SttProvider,
} from '../../lib/speech';
import { useTheme } from '../../lib/theme-context';
import { useToast } from '../../lib/toast';
import { translations } from '../../lib/translations';
import { getHomeColors } from '../../lib/cozy-theme';
import {
  getWebspeechVoices,
  voicesForProvider,
  type VoiceOption,
} from '../../lib/voices';

const THEME_TEXT: Record<string, { label: string; description: string }> = {
  light: { label: 'themeLight', description: 'themeLightDesc' },
  dark: { label: 'themeDark', description: 'themeDarkDesc' },
};

// 分段控件用短标签：完整名（"ElevenLabs AI Voice"）在半宽按钮里放不下。
const TTS_SEGMENTS = [
  { key: 'webspeech', labelKey: 'segSystem' },
  { key: 'google', labelKey: 'segGoogle' },
  { key: 'elevenlabs', labelKey: 'segElevenLabs' },
  { key: 'aliyun', labelKey: 'segAliyun' },
] as const;

const STT_SEGMENTS = [
  { key: 'system', labelKey: 'segSystem' },
  { key: 'google-cloud', labelKey: 'segGoogle' },
  { key: 'gemini', labelKey: 'segGemini' },
] as const;

const LANGUAGES = [
  { key: 'zh-CN', labelKey: 'languageChinese' },
  { key: 'en', labelKey: 'languageEnglish' },
] as const;

const ACCENT_PREFERENCES: CoachLanguage[] = ['en-US', 'en-GB', 'en-IN', 'en-AU', 'zh-CN'];

type TtsProvider = (typeof TTS_SEGMENTS)[number]['key'];
type LangKey = (typeof LANGUAGES)[number]['key'];

export default function SettingsScreen() {
  const router = useRouter();
  const { theme, themeName, setTheme, themes } = useTheme();
  const { user, signOut } = useAuth();
  const { lang, setLang, t } = useI18n();
  const toast = useToast();
  const c = theme.colors;
  const cozy = getHomeColors(themeName);
  const [speech, setSpeech] = useState<SpeechSettings | null>(null);
  const [prefs, setPrefs] = useState<CoachPrefs>(DEFAULT_REHEARSE_PREFS);
  const [voicePicker, setVoicePicker] = useState<'en' | 'zh' | null>(null);
  const [systemVoices, setSystemVoices] = useState<VoiceOption[]>([]);
  const skippedFirstFocus = useRef(false);
  const prefsRef = useRef<CoachPrefs>(DEFAULT_REHEARSE_PREFS);
  const prefsEditedRef = useRef(false);
  // 最新一份语音设置。事件处理器闭包里的 `speech` 可能是上一次渲染的，
  // 连续两次改动（比如连点两个开关）会丢掉前一次。
  const speechRef = useRef<SpeechSettings | null>(null);
  // 本次进入设置页后用户改过设置。远端文档可能是改动之前的快照，
  // 这时再套用会把刚改的那一项冲掉。
  const editedRef = useRef(false);
  // 上传队列只保留「还有一份没发」这一个事实。文档在**发送那一刻**才从
  // 上面几个 ref 组装，所以连续改动合并成最后一次，且服务端最终拿到的是最新状态。
  const pendingPushRef = useRef(false);
  const pushingRef = useRef(false);

  // 排队上传读的是发送时的值，不是排队时的闭包。处理器改完状态要同步写这里，
  // 因为 setState 触发的重渲染发生在 push 之后。
  const themeNameRef = useRef(themeName);
  const langRef = useRef(lang);
  themeNameRef.current = themeName;
  langRef.current = lang;

  // 本机上次成功同步时服务端给的 updated_at。远端不比它新就不覆盖本机——
  // 两台设备各自改设置时，后写的那台赢（设计稿 §7.5.1）。
  //
  // 键按用户分开：同一台设备换账号登录时，上一个账号的同步时间不能拿来
  // 压住新账号的远端设置（本机的主题/语音是设备级的，会带过来）。
  const syncedAtKey = `rehearse_settings_synced_at:${user?.id ?? 'anonymous'}`;

  const flushSettings = useCallback(async () => {
    if (pushingRef.current) return;
    pushingRef.current = true;
    try {
      while (pendingPushRef.current) {
        pendingPushRef.current = false;
        const speech = speechRef.current;
        if (!speech) break;
        const doc = buildSyncedSettings(themeNameRef.current, langRef.current, speech);
        const saved = await putSyncedSettings(doc);
        if (saved?.updated_at) {
          await AsyncStorage.setItem(syncedAtKey, saved.updated_at);
        }
      }
      editedRef.current = false;
    } catch {
      // 离线：本机设置仍然生效，下一次改动会重新入队
    } finally {
      pushingRef.current = false;
    }
  }, [syncedAtKey]);

  const applySpeech = useCallback((next: SpeechSettings, persist = true) => {
    speechRef.current = next;
    setSpeech(next);
    if (persist) void saveSpeechSettings(next);
    // 加载完成前就点了主题/语言时，那一份还压在队列里。
    if (pendingPushRef.current) void flushSettings();
  }, [flushSettings]);

  useEffect(() => {
    if (speech?.provider === 'webspeech') {
      void getWebspeechVoices().then(setSystemVoices);
    }
  }, [speech?.provider]);

  useEffect(() => {
    void loadRehearsePrefs()
      .then((next) => {
        if (prefsEditedRef.current) return;
        prefsRef.current = next;
        setPrefs(next);
      })
      .catch(() => undefined);
  }, []);

  // 密钥与模型在二级页编辑，回到本页时要重新读一次本地设置，否则摘要行是旧的。
  useFocusEffect(
    useCallback(() => {
      if (!skippedFirstFocus.current) {
        skippedFirstFocus.current = true;
        return;
      }
      void getSpeechSettings().then((next) => applySpeech(next, false));
    }, [applySpeech])
  );

  const currentVoiceValue = (zh: boolean): string => {
    switch (speech?.provider) {
      case 'google':
        return zh ? speech.googleZhVoice || '' : speech.googleVoice || '';
      case 'elevenlabs':
        return zh ? speech.elevenLabsZhVoiceId || '' : speech.elevenLabsVoiceId || '';
      case 'aliyun':
        return zh ? speech.aliyunVoice || '' : speech.aliyunVoice || '';
      case 'webspeech':
        return zh ? speech.speech_zh_voice || '' : speech.speech_voice || '';
      default:
        return '';
    }
  };

  const currentVoiceName = (zh: boolean): string => {
    const id = currentVoiceValue(zh);
    if (!id) return '—';
    const list =
      speech?.provider === 'webspeech'
        ? systemVoices
        : voicesForProvider(speech?.provider, zh);
    const found = list.find((v) => v.id === id);
    return found ? found.name : id;
  };

  const updateSpeech = (patch: Partial<SpeechSettings>) => {
    const next = { ...(speechRef.current || {}), ...patch };
    applySpeech(next);
    void pushSettings();
  };

  const updatePrefs = (patch: Partial<CoachPrefs>) => {
    prefsEditedRef.current = true;
    const next = { ...prefsRef.current, ...patch };
    prefsRef.current = next;
    setPrefs(next);
    void saveRehearsePrefs(next).catch(() => undefined);
  };

  const pickVoice = (option: VoiceOption) => {
    if (!speech) return;
    if (speech.provider === 'google') {
      updateSpeech(voicePicker === 'zh' ? { googleZhVoice: option.id } : { googleVoice: option.id });
    } else if (speech.provider === 'elevenlabs') {
      updateSpeech(voicePicker === 'zh' ? { elevenLabsZhVoiceId: option.id } : { elevenLabsVoiceId: option.id });
    } else if (speech.provider === 'aliyun') {
      updateSpeech({ aliyunVoice: option.id });
    } else {
      updateSpeech(
        voicePicker === 'zh'
          ? { speech_zh_voice: option.id }
          : { speech_voice: option.id }
      );
    }
    setVoicePicker(null);
  };

  const openVoicePicker = (zh: boolean) => {
    if (speech?.provider === 'webspeech' && systemVoices.length === 0) {
      void getWebspeechVoices().then(setSystemVoices);
    }
    setVoicePicker(zh ? 'zh' : 'en');
  };

  const handleClearCache = async () => {
    const cleared = await clearAudioCache();
    toast(t('cacheCleared', { count: cleared }));
  };

  const handleTestVoice = () => {
    void speak('Hello, this is a voice test.');
  };

  const handleTestVoiceZh = () => {
    void speak('你好，这是语音测试。');
  };

  const handleReset = async () => {
    const defaults = await resetSpeechSettings();
    applySpeech(defaults, false);
    void pushSettings();
    toast(t('saved'));
  };

  // 本地先生效，再用远端「更新的那一份」覆盖。离线或服务端不可达时保持本机设置。
  const loadSettings = useCallback(async () => {
    const local = await getSpeechSettings();
    applySpeech(local, false);
    try {
      const remote = await getSyncedSettings();
      // 请求在飞的时候用户可能已经改了设置，这时远端是旧快照。
      if (editedRef.current) return;
      const remoteAt = remote?.updated_at;
      if (!remoteAt) return;
      const syncedAt = await AsyncStorage.getItem(syncedAtKey);
      if (syncedAt && remoteAt <= syncedAt) return;

      if (remote.theme && themes.some((th) => th.name === remote.theme)) {
        setTheme(remote.theme as typeof themes[number]['name']);
      }
      if (remote.language === 'zh-CN' || remote.language === 'en') {
        setLang(remote.language);
      }
      if (remote.speech) {
        applySpeech(applySyncedSettings(remote, local));
      }
      await AsyncStorage.setItem(syncedAtKey, remoteAt);
    } catch {
      // 离线：本机设置照常可用，下次进入本页再试
    }
  }, [applySpeech, setTheme, themes, setLang, syncedAtKey]);

  useEffect(() => {
    void loadSettings();
  }, [loadSettings]);

  // 每次本地改动后全量上传。凭据字段在 buildSyncedSettings 里被剔除（§7.5.1）。
  // 只入队、不并发：同时发两份全量文档时，先发的若后到，服务端会留下旧的一份。
  // 失败不打扰用户：本机设置已经生效，下一次改动会重新入队。
  const pushSettings = useCallback(() => {
    editedRef.current = true;
    pendingPushRef.current = true;
    void flushSettings();
  }, [flushSettings]);

  const changeLanguage = async (next: LangKey) => {
    langRef.current = next;
    setLang(next);
    void pushSettings();
    toast(translations[next].saved ?? t('saved'));
  };

  const speed = speech?.speech_speed ?? 0.9;
  const sttProvider: SttProvider = speech?.sttProvider ?? 'system';
  const ttsProvider: TtsProvider = (speech?.provider ?? 'webspeech') as TtsProvider;

  // 凭据入口按「识别 / 发音」拆开，各自紧跟对应的 provider 选择器；
  // 用系统识别或系统发音时不需要密钥，那两条就不渲染。
  const sttNeedsKey = sttProvider !== 'system';
  const sttKeyMissing =
    sttProvider === 'google-cloud'
      ? !speech?.googleCloudServiceAccountJson?.trim()
      : sttProvider === 'gemini'
        ? !speech?.geminiApiKey?.trim()
        : false;

  const ttsNeedsKey = ttsProvider !== 'webspeech';
  const ttsKeyMissing =
    ttsProvider === 'google'
      ? !speech?.googleKey
      : ttsProvider === 'elevenlabs'
        ? !speech?.elevenLabsKey
        : ttsProvider === 'aliyun'
          ? !speech?.aliyunKey
          : false;

  const showsEnVoice =
    ttsProvider === 'google' || ttsProvider === 'elevenlabs' || ttsProvider === 'webspeech';
  const showsZhVoice = showsEnVoice || ttsProvider === 'aliyun';

  return (
    <SafeAreaView style={[styles.container, { backgroundColor: c.paper }]} edges={['top']}>
      <View style={styles.header}>
        <Text style={[styles.headerTitle, { color: c.ink }]}>{t('tabSettings')}</Text>
      </View>

      <ScrollView contentContainerStyle={styles.body} showsVerticalScrollIndicator={false}>
        <Reveal>
          <SectionLabel>{t('appearance')}</SectionLabel>
          <Group>
          <View style={styles.themeRow}>
            <Text style={[styles.rowTitle, { color: c.ink }]}>{t('theme')}</Text>
            <View style={styles.swatchRow}>
              {themes.map((th) => {
                const active = th.name === themeName;
                return (
                  <MotionPressable
                    key={th.name}
                    style={styles.swatchItem}
                    onPress={() => {
                      themeNameRef.current = th.name;
                      setTheme(th.name);
                      void pushSettings();
                    }}
                    accessibilityRole="button"
                    accessibilityState={{ selected: active }}
                  >
                    <View
                      style={[
                        styles.swatch,
                        {
                          backgroundColor: th.preview,
                          borderColor: active ? c.accent : c.border,
                          borderWidth: active ? 2 : 1,
                        },
                      ]}
                    >
                      {active ? (
                        <Text style={[styles.swatchCheck, { color: c.accent }]}>✓</Text>
                      ) : null}
                    </View>
                    <Text
                      numberOfLines={1}
                      style={[
                        styles.swatchName,
                        { color: active ? c.buttonText : c.inkLight, fontWeight: active ? '800' : '700' },
                      ]}
                    >
                      {t(THEME_TEXT[th.name]?.label ?? '')}
                    </Text>
                  </MotionPressable>
                );
              })}
            </View>
          </View>

          <View style={styles.inlineRow}>
            <Text style={[styles.rowTitle, { color: c.ink }]}>{t('language')}</Text>
            <Segmented
              style={styles.inlineControl}
              options={LANGUAGES.map((l) => ({ key: l.key, label: t(l.labelKey) }))}
              value={lang}
              onChange={(key) => void changeLanguage(key)}
            />
          </View>
          </Group>
        </Reveal>

        <Reveal delay={60}>
          <SectionLabel>{t('speechSection')}</SectionLabel>
          <Group>
          <View style={styles.inlineRow}>
            <Text style={[styles.rowTitle, { color: c.ink }]}>{t('sttLabel')}</Text>
            <Segmented
              style={styles.inlineControl}
              options={STT_SEGMENTS.map((s) => ({ key: s.key, label: t(s.labelKey) }))}
              value={sttProvider}
              onChange={(key) => updateSpeech({ sttProvider: key })}
            />
          </View>

          {sttNeedsKey ? (
            <MotionPressable style={styles.row} onPress={() => router.push('/speech-settings?scope=stt')}>
              <View style={styles.rowBody}>
                <Text style={[styles.rowTitle, { color: c.ink }]}>{t('sttKeys')}</Text>
                {sttKeyMissing ? (
                  <Text style={[styles.rowDesc, { color: c.accent }]}>{t('notConfigured')}</Text>
                ) : null}
              </View>
              <Text style={{ color: c.inkMuted, fontSize: 17, fontWeight: '700' }}>›</Text>
            </MotionPressable>
          ) : null}

          <View style={styles.inlineRow}>
            <Text style={[styles.rowTitle, { color: c.ink }]}>{t('ttsLabel')}</Text>
            <Segmented
              style={styles.inlineControl}
              options={TTS_SEGMENTS.map((s) => ({ key: s.key, label: t(s.labelKey) }))}
              value={ttsProvider}
              onChange={(key) => updateSpeech({ provider: key })}
            />
          </View>

          {ttsNeedsKey ? (
            <MotionPressable style={styles.row} onPress={() => router.push('/speech-settings?scope=tts')}>
              <View style={styles.rowBody}>
                <Text style={[styles.rowTitle, { color: c.ink }]}>{t('ttsKeys')}</Text>
                {ttsKeyMissing ? (
                  <Text style={[styles.rowDesc, { color: c.accent }]}>{t('notConfigured')}</Text>
                ) : null}
              </View>
              <Text style={{ color: c.inkMuted, fontSize: 17, fontWeight: '700' }}>›</Text>
            </MotionPressable>
          ) : null}

          {showsEnVoice ? (
            <MotionPressable style={styles.row} onPress={() => openVoicePicker(false)}>
              <Text style={[styles.rowTitle, { color: c.ink }]}>{t('voiceEn')}</Text>
              <Text style={[styles.rowValue, { color: c.inkMuted }]} numberOfLines={1}>
                {currentVoiceName(false)}
              </Text>
            </MotionPressable>
          ) : null}

          {showsZhVoice ? (
            <MotionPressable style={styles.row} onPress={() => openVoicePicker(true)}>
              <Text style={[styles.rowTitle, { color: c.ink }]}>{t('voiceZh')}</Text>
              <Text style={[styles.rowValue, { color: c.inkMuted }]} numberOfLines={1}>
                {currentVoiceName(true)}
              </Text>
            </MotionPressable>
          ) : null}

          <View style={styles.row}>
            <Text style={[styles.rowTitle, { color: c.ink }]}>{t('speechSpeed')}</Text>
            <View style={styles.speedCtrl}>
              <MotionPressable
                style={[styles.speedBtn, { borderColor: c.border }]}
                onPress={() => updateSpeech({ speech_speed: Math.max(0.5, +(speed - 0.1).toFixed(1)) })}
              >
                <Text style={{ color: c.ink }}>−</Text>
              </MotionPressable>
              <Text style={[styles.speedVal, { color: c.ink }]}>{speed.toFixed(1)}×</Text>
              <MotionPressable
                style={[styles.speedBtn, { borderColor: c.border }]}
                onPress={() => updateSpeech({ speech_speed: Math.min(1.5, +(speed + 0.1).toFixed(1)) })}
              >
                <Text style={{ color: c.ink }}>＋</Text>
              </MotionPressable>
            </View>
          </View>

          <View style={[styles.row, styles.switchRow]}>
            <Text style={[styles.rowTitle, { color: c.ink }]}>{t('autoSpeak')}</Text>
            <Switch
              value={!!speech?.auto_play}
              onValueChange={(v) => updateSpeech({ auto_play: v })}
              trackColor={{ true: c.accent, false: c.divider }}
            />
          </View>

          <View style={[styles.row, styles.switchRow]}>
            <Text style={[styles.rowTitle, { color: c.ink }]}>{t('audioCache')}</Text>
            <Switch
              value={speech?.cacheEnabled !== false}
              onValueChange={(v) => updateSpeech({ cacheEnabled: v })}
              trackColor={{ true: c.accent, false: c.divider }}
            />
          </View>

          <View style={styles.testRow}>
            <MotionPressable style={[styles.testBtn, { borderColor: c.border }]} onPress={handleTestVoice}>
              <Text numberOfLines={1} style={{ color: c.ink, fontSize: 13 }}>
                {t('voiceTestEn')}
              </Text>
            </MotionPressable>
            <MotionPressable style={[styles.testBtn, { borderColor: c.border }]} onPress={handleTestVoiceZh}>
              <Text numberOfLines={1} style={{ color: c.ink, fontSize: 13 }}>
                {t('voiceTestZh')}
              </Text>
            </MotionPressable>
          </View>
          </Group>
        </Reveal>

        <Reveal delay={120}>
          <SectionLabel>{t('coachSettingsTitle')}</SectionLabel>
          <Group>
          <View style={styles.prefBlock}>
            <Text style={[styles.rowTitle, { color: c.ink }]}>{t('coachDefaultMode')}</Text>
            <Text style={[styles.rowDesc, { color: c.inkMuted }]}>
              {t('coachDefaultModeDesc')}
            </Text>
            <Segmented
              style={styles.prefControl}
              options={[
                { key: 'feedback', label: t('coachFeedbackMode') },
                { key: 'immersion', label: t('coachImmersion') },
              ] as const}
              value={prefs.defaultMode}
              onChange={(mode) => updatePrefs({ defaultMode: mode })}
            />
          </View>

          <View style={styles.prefBlock}>
            <Text style={[styles.rowTitle, { color: c.ink }]}>{t('coachAccentPreference')}</Text>
            <Text style={[styles.rowDesc, { color: c.inkMuted }]}>
              {t('coachAccentPreferenceDesc')}
            </Text>
            <View style={styles.accentChips}>
              {ACCENT_PREFERENCES.map((locale) => {
                const active = prefs.accentPreference === locale;
                return (
                  <MotionPressable
                    key={locale}
                    testID={`settings-coach-accent-${locale}`}
                    accessibilityRole="button"
                    accessibilityLabel={`${t('coachAccentPreference')}: ${locale}`}
                    accessibilityState={{ selected: active }}
                    hitSlop={4}
                    onPress={() => updatePrefs({ accentPreference: locale })}
                    style={[
                      styles.accentChip,
                      {
                        backgroundColor: active ? c.buttonBg : c.card,
                        borderColor: active ? c.buttonBg : c.border,
                      },
                    ]}
                  >
                    <Text
                      style={[
                        styles.accentChipText,
                        { color: active ? c.buttonText : c.inkLight, fontWeight: active ? '800' : '700' },
                      ]}
                    >
                      {locale}
                    </Text>
                  </MotionPressable>
                );
              })}
            </View>
          </View>

          <View style={[styles.row, styles.switchRow]}>
            <View style={styles.rowBody}>
              <Text style={[styles.rowTitle, { color: c.ink }]}>{t('coachAutoPlay')}</Text>
              <Text style={[styles.rowDesc, { color: c.inkMuted }]}>{t('coachAutoPlayDesc')}</Text>
            </View>
            <Switch
              testID="settings-coach-autoplay"
              value={prefs.autoPlay}
              onValueChange={(value) => updatePrefs({ autoPlay: value })}
              trackColor={{ true: c.accent, false: c.divider }}
            />
          </View>

          <MotionPressable
            testID="settings-coach-materials"
            style={styles.row}
            onPress={() => router.push('/rehearse/material')}
          >
            <View style={styles.rowBody}>
              <Text style={[styles.rowTitle, { color: c.ink }]}>{t('coachMaterials')}</Text>
              <Text style={[styles.rowDesc, { color: c.inkMuted }]}>
                {t('coachManageMaterials')}
              </Text>
            </View>
            <Text style={{ color: c.inkMuted, fontSize: 17, fontWeight: '700' }}>›</Text>
          </MotionPressable>

          <MotionPressable
            testID="settings-history"
            style={styles.row}
            onPress={() => router.push('/history')}
          >
            <View style={styles.rowBody}>
              <Text style={[styles.rowTitle, { color: c.ink }]}>{t('coachHistoryTitle')}</Text>
              <Text style={[styles.rowDesc, { color: c.inkMuted }]}>{t('coachHistoryDesc')}</Text>
            </View>
            <Text style={{ color: c.inkMuted, fontSize: 17, fontWeight: '700' }}>›</Text>
          </MotionPressable>
          </Group>
        </Reveal>

        <Reveal delay={180}>
          <SectionLabel>{t('account')}</SectionLabel>
          <Group>
          {user ? (
            <View style={styles.accountRow}>
              <View style={[styles.avatar, { backgroundColor: cozy.skySoft }]}>
                <Text style={[styles.avatarText, { color: cozy.skyDeep }]}>
                  {(user.name || '?').slice(0, 1).toUpperCase()}
                </Text>
              </View>
              <View style={styles.rowBody}>
                <Text style={[styles.rowTitle, { color: c.ink }]} numberOfLines={1}>
                  {user.name || 'User'}
                </Text>
                {user.email ? (
                  <Text style={[styles.rowDesc, { color: c.inkMuted }]} numberOfLines={1}>
                    {user.email}
                  </Text>
                ) : null}
              </View>
            </View>
          ) : null}
          <MotionPressable style={styles.row} onPress={signOut}>
            <Text style={{ color: cozy.accentDeep, fontSize: 14, fontWeight: '800' }}>
              {t('logout')}
            </Text>
          </MotionPressable>
          </Group>
        </Reveal>

        <Reveal delay={240}>
          <SectionLabel>{t('actionsLabel')}</SectionLabel>
          <View style={[styles.footerRow, { backgroundColor: c.card, borderColor: c.border }]}>
          <MotionPressable style={styles.footerTextBtn} onPress={handleClearCache}>
            <Text numberOfLines={1} style={{ color: cozy.accentDeep, fontSize: 12.5, fontWeight: '800' }}>
              {t('clearCache')}
            </Text>
          </MotionPressable>
          <MotionPressable style={styles.footerTextBtn} onPress={handleReset}>
            <Text numberOfLines={1} style={{ color: c.inkLight, fontSize: 12.5, fontWeight: '800' }}>
              {t('resetDefaults')}
            </Text>
          </MotionPressable>
          </View>
        </Reveal>
      </ScrollView>

      <Modal
        visible={voicePicker !== null}
        transparent
        animationType="slide"
        onRequestClose={() => setVoicePicker(null)}
      >
        <Pressable style={styles.mask} onPress={() => setVoicePicker(null)}>
          <Pressable style={[styles.sheet, { backgroundColor: c.card }]} onPress={(e) => e.stopPropagation()}>
            <Text style={[styles.sheetTitle, { color: c.ink }]}>
              {voicePicker === 'zh' ? t('voiceZh') : t('voiceEn')}
            </Text>
            <FlatList
              data={
                speech?.provider === 'webspeech'
                  ? systemVoices.filter((v) =>
                      voicePicker === 'zh'
                        ? /zh|cmn|yue/.test(v.language)
                        : !/zh|cmn|yue/.test(v.language)
                    )
                  : voicesForProvider(speech?.provider, voicePicker === 'zh')
              }
              keyExtractor={(item) => item.id}
              ListEmptyComponent={
                <Text style={[styles.sheetHint, { color: c.inkMuted }]}>
                  {t('noSystemVoices', {
                    language:
                      voicePicker === 'zh' ? t('languageChinese') : t('voiceEn'),
                  })}
                </Text>
              }
              renderItem={({ item }) => (
                <MotionPressable
                  style={[
                    styles.sheetRow,
                    currentVoiceValue(voicePicker === 'zh') === item.id && {
                      backgroundColor: c.tagBg,
                    },
                  ]}
                  onPress={() => pickVoice(item)}
                >
                  <Text style={[styles.rowTitle, { color: c.ink, flex: 1 }]} numberOfLines={1}>
                    {item.name}
                  </Text>
                  <Text style={{ color: c.inkMuted, fontSize: 12 }}>{item.language}</Text>
                </MotionPressable>
              )}
            />
          </Pressable>
        </Pressable>
      </Modal>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1 },
  header: { paddingHorizontal: 16, paddingTop: 4, paddingBottom: 8 },
  headerTitle: { fontSize: 20, fontWeight: '900', letterSpacing: -0.2 },
  // 与 rehearse / history 两个 Tab 对齐：浮动 Tab 栏约 90pt，48 会盖住最后一组。
  body: { paddingHorizontal: 16, paddingBottom: 150 },
  row: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 12,
    paddingHorizontal: 13,
    paddingVertical: 9,
  },
  switchRow: { paddingVertical: 10 },
  inlineRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
    paddingHorizontal: 13,
    paddingVertical: 9,
  },
  inlineControl: { flex: 1 },
  testRow: { flexDirection: 'row', gap: 8, paddingHorizontal: 13, paddingVertical: 8 },
  testBtn: {
    flex: 1,
    borderRadius: 10,
    borderWidth: 1,
    backgroundColor: 'transparent',
    paddingVertical: 8,
    alignItems: 'center',
    justifyContent: 'center',
  },
  rowBody: { flex: 1 },
  rowTitle: { fontSize: 14, fontWeight: '800' },
  rowDesc: { fontSize: 11.5, lineHeight: 16, marginTop: 2, color: '#7C7163' },
  rowValue: { fontSize: 12.5, fontWeight: '700', flexShrink: 1, maxWidth: '56%', textAlign: 'right' },
  prefBlock: { paddingHorizontal: 13, paddingVertical: 10 },
  prefControl: { marginTop: 9 },
  accentChips: { flexDirection: 'row', flexWrap: 'wrap', gap: 5, marginTop: 8 },
  accentChip: {
    borderWidth: 1,
    borderRadius: 999,
    paddingHorizontal: 10,
    paddingVertical: 5,
    minHeight: 28,
    justifyContent: 'center',
  },
  accentChipText: { fontSize: 11, fontWeight: '800' },
  themeRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    paddingHorizontal: 13,
    paddingVertical: 10,
  },
  swatchRow: { flexDirection: 'row', gap: 14, alignItems: 'center' },
  swatchItem: { alignItems: 'center', gap: 3 },
  swatch: {
    width: 30,
    height: 30,
    borderRadius: 9,
    alignItems: 'center',
    justifyContent: 'center',
  },
  swatchCheck: { fontSize: 14, fontWeight: '900' },
  swatchName: { fontSize: 10.5 },
  speedCtrl: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  speedBtn: {
    width: 30,
    height: 30,
    borderRadius: 15,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  speedVal: { fontSize: 14, fontWeight: '800', minWidth: 34, textAlign: 'center' },
  accountRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
    paddingHorizontal: 14,
    paddingVertical: 10,
  },
  avatar: {
    width: 34,
    height: 34,
    borderRadius: 17,
    alignItems: 'center',
    justifyContent: 'center',
  },
  avatarText: { fontSize: 13, fontWeight: '900' },
  footerRow: {
    flexDirection: 'row',
    gap: 18,
    justifyContent: 'center',
    borderWidth: 1,
    borderRadius: 16,
    paddingVertical: 10,
    paddingHorizontal: 10,
  },
  footerTextBtn: { paddingVertical: 4, paddingHorizontal: 8, alignItems: 'center' },
  mask: { flex: 1, backgroundColor: 'rgba(0,0,0,0.4)', justifyContent: 'flex-end' },
  sheet: {
    borderTopLeftRadius: 24,
    borderTopRightRadius: 24,
    padding: 24,
    paddingBottom: 40,
    maxHeight: '70%',
  },
  sheetTitle: { fontSize: 18, fontWeight: '900', marginBottom: 12 },
  sheetHint: { fontSize: 12, paddingBottom: 4 },
  sheetRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
    paddingHorizontal: 12,
    paddingVertical: 10,
    borderRadius: 10,
  },
});
