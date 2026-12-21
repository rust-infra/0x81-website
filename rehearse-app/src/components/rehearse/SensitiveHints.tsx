import { StyleSheet, Text, View } from 'react-native';
import { MotionPressable } from '../MotionPressable';
import { Reveal } from '../Reveal';
import type { SensitiveHit } from '../../lib/sensitive-scan';
import { useI18n } from '../../lib/i18n';
import { useTheme } from '../../lib/theme-context';
import { CoachGlyph } from './CoachUi';

export function SensitiveHints({
  hits,
  onDelete,
}: {
  hits: SensitiveHit[];
  onDelete: () => void;
}) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const c = theme.colors;
  if (hits.length === 0) return null;
  return (
    <Reveal>
    <View
      style={[
        styles.card,
        { backgroundColor: c.accentLight, borderLeftColor: c.accent },
      ]}
    >
      <View style={styles.titleRow}>
        <CoachGlyph name="alert" color={c.accent} size={17} />
        <Text style={{ color: c.accent, fontWeight: '900', fontSize: 12 }}>
          {t('coachSensitiveTitle', { count: hits.length })}
        </Text>
      </View>
      <View style={styles.hits}>
        {hits.map((hit) => (
          <Text
            key={`${hit.start}-${hit.value}`}
            style={[styles.hit, { color: c.inkLight, backgroundColor: c.card, borderColor: c.border }]}
          >
            {hit.value}
          </Text>
        ))}
      </View>
      <View style={styles.row}>
        <Text style={{ color: c.inkMuted, fontSize: 11, flex: 1 }}>
          {t('coachSensitiveHint')}
        </Text>
        <MotionPressable
          onPress={onDelete}
          style={[styles.delete, { backgroundColor: c.accentLight, borderColor: c.accent }]}
        >
          <Text style={{ color: c.accent, fontWeight: '900', fontSize: 10.5 }}>
            {t('coachDeleteAll')}
          </Text>
        </MotionPressable>
      </View>
    </View>
    </Reveal>
  );
}

const styles = StyleSheet.create({
  card: { borderLeftWidth: 3, borderRadius: 14, padding: 10, marginTop: 8 },
  titleRow: { flexDirection: 'row', alignItems: 'center', gap: 6 },
  hits: { flexDirection: 'row', flexWrap: 'wrap', gap: 5, marginTop: 7 },
  hit: {
    fontSize: 11,
    fontWeight: '800',
    borderRadius: 999,
    borderWidth: 1,
    overflow: 'hidden',
    paddingHorizontal: 9,
    paddingVertical: 3,
  },
  row: { flexDirection: 'row', alignItems: 'center', gap: 10, marginTop: 9 },
  delete: { borderWidth: 1, borderRadius: 999, paddingHorizontal: 10, paddingVertical: 4 },
});
