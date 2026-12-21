import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useEffect, useMemo, useState } from 'react';
import { ScrollView, StyleSheet, Switch, Text, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { MotionPressable } from '../../components/MotionPressable';
import { Reveal } from '../../components/Reveal';
import Segmented from '../../components/Segmented';
import { CoachGlyph, CoachHeader } from '../../components/rehearse/CoachUi';
import {
  buildPodcastEpisodes,
  episodeMinutes,
  type PodcastEpisode,
} from '../../lib/podcast';
import {
  clearAudioCache,
  getSpeechSettings,
  saveSpeechSettings,
} from '../../lib/speech';
import {
  loadPodcastProgress,
  type PodcastProgress,
} from '../../lib/podcast-progress';
import { useI18n } from '../../lib/i18n';
import { animateNextLayout, useReducedMotion } from '../../lib/motion';
import { getHomeColors } from '../../lib/cozy-theme';
import { useTheme } from '../../lib/theme-context';
import { useToast } from '../../lib/toast';

type Deck = '第一册' | '第二册';

export default function PodcastScreen() {
  const router = useRouter();
  const { t } = useI18n();
  const { theme } = useTheme();
  const toast = useToast();
  const reduceMotion = useReducedMotion();
  const c = theme.colors;
  const cozy = getHomeColors(theme.name);
  const [deck, setDeck] = useState<Deck>('第一册');
  const [cacheEnabled, setCacheEnabled] = useState(true);
  const [voiceProvider, setVoiceProvider] = useState('webspeech');
  const [resume, setResume] = useState<PodcastProgress | null>(null);
  const episodes = useMemo(() => buildPodcastEpisodes(deck), [deck]);
  const resumeEpisode = useMemo(() => {
    if (!resume) return undefined;
    return (
      episodes.find((episode) => episode.id === resume.episodeId) ??
      episodes[resume.episodeIndex]
    );
  }, [episodes, resume]);

  const goBack = () => {
    if (router.canGoBack()) router.back();
    else router.replace('/(tabs)/rehearse');
  };

  useEffect(() => {
    getSpeechSettings()
      .then((settings) => {
        setCacheEnabled(!!settings.cacheEnabled);
        setVoiceProvider(settings.provider || 'webspeech');
      })
      .catch(() => {});
  }, []);

  useFocusEffect(
    useCallback(() => {
      let cancelled = false;
      loadPodcastProgress(deck)
        .then((progress) => {
          if (!cancelled) setResume(progress);
        })
        .catch(() => {
          if (!cancelled) setResume(null);
        });
      return () => {
        cancelled = true;
      };
    }, [deck])
  );

  const toggleCache = async (value: boolean) => {
    const settings = await getSpeechSettings();
    await saveSpeechSettings({ ...settings, cacheEnabled: value });
    setCacheEnabled(value);
    toast(t(value ? 'podcastCacheOn' : 'podcastCacheOff'));
  };

  const clearCache = async () => {
    const count = await clearAudioCache();
    toast(count > 0 ? t('podcastCacheCleared', { count }) : t('podcastCacheEmpty'));
  };
  const groups = useMemo(() => {
    const out: Array<{ key: string; title: string; number: number; track: PodcastEpisode['track']; items: PodcastEpisode[] }> = [];
    for (const episode of episodes) {
      const key = `${episode.track}-${episode.lessonNumber}`;
      const last = out[out.length - 1];
      if (last && last.key === key) last.items.push(episode);
      else
        out.push({
          key,
          title: episode.lessonTitle,
          number: episode.lessonNumber,
          track: episode.track,
          items: [episode],
        });
    }
    return out;
  }, [episodes]);

  const open = (episode: PodcastEpisode) => {
    router.push({
      pathname: '/rehearse/podcast-player',
      params: { scenarioId: episode.id, deck },
    });
  };

  const openResume = () => {
    if (!resumeEpisode || !resume) return;
    router.push({
      pathname: '/rehearse/podcast-player',
      params: {
        scenarioId: resumeEpisode.id,
        deck,
        turn: String(resume.turnIndex),
      },
    });
  };

  const deckOptions = [
    { key: '第一册' as const, label: t('englishDeck1') },
    { key: '第二册' as const, label: t('englishDeck2') },
  ];

  return (
    <SafeAreaView style={[styles.screen, { backgroundColor: c.paper }]} edges={['top', 'bottom']}>
      <View style={styles.shell}>
      <CoachHeader title={t('podcastTitle')} onBack={goBack} />
      <View style={styles.deckRow}>
        <Segmented
          options={deckOptions}
          value={deck}
          onChange={(next) => {
            if (next === deck) return;
            animateNextLayout(reduceMotion);
            setDeck(next);
          }}
          style={styles.deckSegmented}
        />
      </View>
      <ScrollView contentContainerStyle={styles.body} showsVerticalScrollIndicator={false}>
        {resumeEpisode && resume ? (
          <Reveal>
            <MotionPressable
            accessibilityRole="button"
            onPress={openResume}
            style={[
              styles.resumeCard,
              { backgroundColor: c.card, borderColor: cozy.accentSoft },
            ]}
          >
            <View style={[styles.resumeDot, { backgroundColor: cozy.accentSoft }]}>
              <CoachGlyph name="arrowRight" color={cozy.accentDeep} size={14} />
            </View>
            <View style={styles.resumeBody}>
              <Text style={[styles.resumeLabel, { color: cozy.accentDeep }]}>
                {t('podcastResume')}
              </Text>
              <Text
                numberOfLines={1}
                style={[styles.resumeTitle, { color: c.ink }]}
              >
                {resumeEpisode.title}
              </Text>
              <Text style={[styles.resumeMeta, { color: c.inkMuted }]}>
                {t('podcastLinePosition', {
                  current: Math.min(
                    resume.turnIndex + 1,
                    resumeEpisode.turns.length
                  ),
                  total: resumeEpisode.turns.length,
                })}
              </Text>
            </View>
            <CoachGlyph name="arrowRight" color={c.inkMuted} size={16} />
            </MotionPressable>
          </Reveal>
        ) : null}

        <Reveal delay={40}>
          <MotionPressable
          accessibilityRole="button"
          disabled={episodes.length === 0}
          onPress={() => episodes[0] && open(episodes[0])}
          style={[
            styles.playAll,
            resumeEpisode
              ? { borderWidth: 1, borderColor: c.border, backgroundColor: c.card }
              : { backgroundColor: c.buttonBg },
          ]}
        >
          <CoachGlyph
            name="play"
            color={resumeEpisode ? c.ink : c.buttonText}
            size={13}
          />
          <Text
            style={[
              styles.playAllText,
              { color: resumeEpisode ? c.ink : c.buttonText },
            ]}
          >
            {t(resumeEpisode ? 'podcastPlayAllFromStart' : 'podcastPlayAll')}
          </Text>
          </MotionPressable>
        </Reveal>

        {groups.map((group, index) => (
          <Reveal key={group.key} delay={80 + index * 40}>
            <View style={styles.group}>
            <View style={styles.lessonRow}>
              <Text style={[styles.lessonLabel, { color: c.ink }]}>
                {group.track === 'tech' ? `${t('englishTech')} · ` : ''}Lesson {group.number} ·{' '}
                {group.title}
              </Text>
              <View style={[styles.lessonLine, { backgroundColor: c.divider }]} />
            </View>
            <View style={[styles.card, { backgroundColor: c.card, borderColor: c.border }]}>
              {group.items.map((episode, epIndex) => (
                <MotionPressable
                  key={episode.id}
                  accessibilityRole="button"
                  onPress={() => open(episode)}
                  style={[
                    styles.episodeRow,
                    epIndex === 0
                      ? { borderTopWidth: 0 }
                      : { borderTopColor: c.divider },
                  ]}
                >
                  <View style={[styles.playDot, { backgroundColor: cozy.amberSoft }]}>
                    <CoachGlyph name="play" color={cozy.amberDeep} size={12} />
                  </View>
                  <View style={styles.episodeBody}>
                    <Text style={[styles.episodeTitle, { color: c.ink }]} numberOfLines={2}>
                      {episode.title}
                    </Text>
                    <Text style={[styles.episodeMeta, { color: c.inkMuted }]}>
                      {episode.turns.length} {t('podcastTurns')} · ~{episodeMinutes(episode.turns)} min
                    </Text>
                  </View>
                </MotionPressable>
              ))}
            </View>
            </View>
          </Reveal>
        ))}

        <Reveal delay={120 + groups.length * 40}>
          <View style={[styles.cacheCard, { backgroundColor: c.card, borderColor: c.border }]}>
          <View style={styles.cacheHead}>
            <View style={styles.cacheCopy}>
              <Text style={[styles.cacheTitle, { color: c.ink }]}>{t('podcastCacheTitle')}</Text>
              <Text style={[styles.cacheDesc, { color: c.inkMuted }]}>
                {t('podcastCacheDesc')}
              </Text>
            </View>
            <Switch
              accessibilityLabel={t('podcastCacheTitle')}
              value={cacheEnabled}
              onValueChange={(value) => void toggleCache(value)}
              trackColor={{ false: c.border, true: c.accent }}
              thumbColor={cacheEnabled ? '#FFFFFF' : c.inkMuted}
            />
          </View>
          {voiceProvider === 'webspeech' ? (
            <Text style={[styles.cacheHint, { color: c.inkMuted }]}>
              {t('podcastCacheNativeHint')}
            </Text>
          ) : null}
          <MotionPressable
            accessibilityRole="button"
            onPress={() => void clearCache()}
            style={[styles.cacheClear, { borderColor: c.border }]}
          >
            <Text style={[styles.cacheClearText, { color: cozy.accentDeep }]}>
              {t('podcastCacheClear')}
            </Text>
          </MotionPressable>
          </View>
        </Reveal>
      </ScrollView>
      </View>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1 },
  shell: { flex: 1, width: '100%', maxWidth: 760, alignSelf: 'center' },
  deckRow: { paddingHorizontal: 16, paddingBottom: 10 },
  deckSegmented: {},
  body: { paddingHorizontal: 16, paddingBottom: 32, gap: 12 },
  playAll: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 7,
    borderRadius: 999,
    paddingVertical: 11,
  },
  playAllText: { fontSize: 12.5, fontWeight: '900' },
  resumeCard: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 9,
    borderWidth: 1,
    borderRadius: 16,
    paddingHorizontal: 10,
    paddingVertical: 9,
  },
  resumeDot: {
    width: 28,
    height: 28,
    borderRadius: 9,
    alignItems: 'center',
    justifyContent: 'center',
  },
  resumeBody: { flex: 1, minWidth: 0, gap: 1 },
  resumeLabel: { fontSize: 9.5, fontWeight: '900' },
  resumeTitle: { fontSize: 11.5, fontWeight: '800' },
  resumeMeta: { fontSize: 9.5, fontWeight: '700', fontVariant: ['tabular-nums'] },
  group: { gap: 6 },
  lessonRow: { flexDirection: 'row', alignItems: 'center', gap: 7, paddingHorizontal: 2 },
  lessonLabel: { fontSize: 11.5, fontWeight: '900' },
  lessonLine: { flex: 1, height: 1 },
  card: { borderWidth: 1, borderRadius: 18, overflow: 'hidden', paddingHorizontal: 9 },
  episodeRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 9,
    paddingHorizontal: 2,
    paddingVertical: 9,
    borderTopWidth: StyleSheet.hairlineWidth,
  },
  playDot: { width: 30, height: 30, borderRadius: 10, alignItems: 'center', justifyContent: 'center' },
  episodeBody: { flex: 1, gap: 1 },
  episodeTitle: { fontSize: 11.5, fontWeight: '800', lineHeight: 16 },
  episodeMeta: { fontSize: 9.5, fontWeight: '700' },
  cacheCard: { borderWidth: 1, borderRadius: 16, padding: 10, gap: 8 },
  cacheHead: { flexDirection: 'row', alignItems: 'center', gap: 10 },
  cacheCopy: { flex: 1, gap: 3 },
  cacheTitle: { fontSize: 11.5, fontWeight: '900' },
  cacheDesc: { fontSize: 9.5, lineHeight: 14 },
  cacheHint: { fontSize: 10, lineHeight: 15 },
  cacheClear: {
    alignSelf: 'flex-start',
    borderWidth: 1,
    borderRadius: 999,
    paddingHorizontal: 12,
    paddingVertical: 5,
  },
  cacheClearText: { fontSize: 11, fontWeight: '800' },
});
