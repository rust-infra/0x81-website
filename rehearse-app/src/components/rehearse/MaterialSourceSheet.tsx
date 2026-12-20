import { Modal, Pressable, StyleSheet, Text, View } from 'react-native';
import { MotionPressable } from '../MotionPressable';
import { useI18n } from '../../lib/i18n';
import { getCoachToneColors, type CoachTone } from './CoachUi';
import { getHomeColors } from '../../lib/cozy-theme';
import { useTheme } from '../../lib/theme-context';
import { CoachGlyph, type CoachGlyphName } from './CoachUi';

export type MaterialSource = 'camera' | 'library' | 'document' | 'paste';

export function MaterialSourceSheet({
  visible,
  title,
  onSelect,
  onCancel,
}: {
  visible: boolean;
  title: string;
  onSelect: (source: MaterialSource) => void;
  onCancel: () => void;
}) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const c = theme.colors;
  const cozy = getHomeColors(theme.name);
  const options: Array<{
    source: MaterialSource;
    icon: CoachGlyphName;
    title: string;
    desc: string;
    tone: CoachTone;
  }> = [
    { source: 'camera', icon: 'camera', title: t('coachCamera'), desc: t('coachCameraDesc'), tone: 'terra' },
    { source: 'library', icon: 'image', title: t('coachGallery'), desc: t('coachGalleryDesc'), tone: 'sky' },
    { source: 'document', icon: 'file', title: t('coachFile'), desc: t('coachFileDesc'), tone: 'violet' },
    { source: 'paste', icon: 'text', title: t('coachPasteText'), desc: t('coachPasteDesc'), tone: 'amber' },
  ];

  return (
    <Modal visible={visible} transparent animationType="slide" onRequestClose={onCancel}>
      <Pressable style={styles.mask} onPress={onCancel}>
        <Pressable
          style={[styles.sheet, { backgroundColor: c.card }]}
          onPress={(event) => event.stopPropagation()}
        >
          <View style={[styles.handle, { backgroundColor: c.divider }]} />
          <Text style={[styles.title, { color: c.ink }]}>{title}</Text>
          {options.map((option, index) => (
            <MotionPressable
              key={option.source}
              onPress={() => onSelect(option.source)}
              style={[
                styles.row,
                index > 0 && { borderTopWidth: StyleSheet.hairlineWidth, borderTopColor: c.divider },
              ]}
            >
              <View
                style={[
                  styles.icon,
                  { backgroundColor: getCoachToneColors(cozy, option.tone).bg },
                ]}
              >
                <CoachGlyph
                  name={option.icon}
                  color={getCoachToneColors(cozy, option.tone).fg}
                  size={18}
                />
              </View>
              <View style={{ flex: 1 }}>
                <Text style={[styles.rowTitle, { color: c.ink }]}>{option.title}</Text>
                <Text style={[styles.rowDesc, { color: c.inkMuted }]}>{option.desc}</Text>
              </View>
            </MotionPressable>
          ))}
          <MotionPressable
            onPress={onCancel}
            style={[styles.cancel, { borderColor: c.border }]}
          >
            <Text style={{ color: c.ink, fontWeight: '800', fontSize: 12.5 }}>{t('cancel')}</Text>
          </MotionPressable>
        </Pressable>
      </Pressable>
    </Modal>
  );
}

const styles = StyleSheet.create({
  mask: { flex: 1, backgroundColor: 'rgba(31,27,23,0.42)', justifyContent: 'flex-end' },
  sheet: {
    borderTopLeftRadius: 24,
    borderTopRightRadius: 24,
    paddingHorizontal: 16,
    paddingTop: 10,
    paddingBottom: 34,
  },
  handle: { width: 42, height: 4, borderRadius: 2, alignSelf: 'center', marginBottom: 14 },
  title: { fontSize: 16, fontWeight: '900', marginBottom: 4 },
  row: { flexDirection: 'row', alignItems: 'center', gap: 10, paddingVertical: 11 },
  icon: { width: 34, height: 34, borderRadius: 12, alignItems: 'center', justifyContent: 'center' },
  rowTitle: { fontSize: 13.5, fontWeight: '800' },
  rowDesc: { fontSize: 11, marginTop: 2 },
  cancel: {
    marginTop: 10,
    borderWidth: 1,
    borderRadius: 14,
    paddingVertical: 11,
    alignItems: 'center',
  },
});
