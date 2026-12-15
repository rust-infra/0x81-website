import { useEffect, useMemo, useRef, useState } from 'react';
import {
  Animated,
  Easing,
  Modal,
  PanResponder,
  Pressable,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';
import { MotionPressable } from '../MotionPressable';
import { useI18n } from '../../lib/i18n';
import { useReducedMotion } from '../../lib/motion';
import { useTheme } from '../../lib/theme-context';
import { serif } from '../../lib/ui';

export function EndSessionSheet({
  visible,
  onCancel,
  onConfirm,
  onSaveDraft,
  onDiscard,
  cancelLabel,
}: {
  visible: boolean;
  onCancel: () => void;
  onConfirm: () => void;
  onSaveDraft?: () => void;
  onDiscard?: () => void;
  cancelLabel?: string;
}) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const c = theme.colors;
  const reduceMotion = useReducedMotion();
  const { height } = useWindowDimensions();
  const anim = useRef(new Animated.Value(0)).current;
  const panY = useRef(new Animated.Value(0)).current;
  const [mounted, setMounted] = useState(visible);
  const hiddenY = Math.min(height * 0.7, 560);

  useEffect(() => {
    anim.stopAnimation();
    panY.stopAnimation();
    if (visible) {
      setMounted(true);
      anim.setValue(0);
      panY.setValue(0);
      if (reduceMotion) {
        anim.setValue(1);
        return;
      }
      let cancelled = false;
      const frame = requestAnimationFrame(() => {
        if (cancelled) return;
        Animated.timing(anim, {
          toValue: 1,
          duration: 260,
          easing: Easing.out(Easing.cubic),
          useNativeDriver: true,
        }).start();
      });
      return () => {
        cancelled = true;
        cancelAnimationFrame(frame);
      };
    }
    if (reduceMotion) {
      anim.setValue(0);
      setMounted(false);
      return;
    }
    Animated.timing(anim, {
      toValue: 0,
      duration: 200,
      easing: Easing.in(Easing.cubic),
      useNativeDriver: true,
    }).start(({ finished }) => {
      if (finished) setMounted(false);
    });
  }, [anim, panY, reduceMotion, visible]);

  const panResponder = useMemo(
    () =>
      PanResponder.create({
        onStartShouldSetPanResponder: () => true,
        onMoveShouldSetPanResponder: (_, gesture) => gesture.dy > 4,
        onPanResponderTerminationRequest: () => false,
        onPanResponderMove: (_, gesture) => {
          if (gesture.dy > 0) panY.setValue(gesture.dy);
        },
        onPanResponderRelease: (_, gesture) => {
          if (gesture.dy > 80 || gesture.vy > 0.8) {
            Animated.timing(panY, {
              toValue: hiddenY,
              duration: reduceMotion ? 0 : 160,
              easing: Easing.in(Easing.cubic),
              useNativeDriver: true,
            }).start(() => {
              onCancel();
            });
            return;
          }
          if (reduceMotion) {
            panY.setValue(0);
            return;
          }
          Animated.spring(panY, {
            toValue: 0,
            useNativeDriver: true,
            bounciness: 0,
            speed: 20,
          }).start();
        },
      }),
    [hiddenY, onCancel, panY, reduceMotion]
  );

  if (!mounted) return null;

  const backdropOpacity = anim.interpolate({
    inputRange: [0, 1],
    outputRange: [0, 1],
  });
  const translateY = Animated.add(
    anim.interpolate({ inputRange: [0, 1], outputRange: [hiddenY, 0] }),
    panY
  );

  return (
    <Modal visible transparent animationType="none" onRequestClose={onCancel}>
      <View style={styles.root}>
        <Animated.View
          style={[StyleSheet.absoluteFill, styles.mask, { opacity: backdropOpacity }]}
        >
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={t('cancel')}
            style={StyleSheet.absoluteFill}
            onPress={onCancel}
          />
        </Animated.View>

        <Animated.View
          style={[
            styles.sheet,
            {
              backgroundColor: c.studyCard,
              transform: [{ translateY }],
            },
          ]}
        >
          <View
            {...panResponder.panHandlers}
            accessibilityRole="adjustable"
            style={styles.dragZone}
          >
            <View style={[styles.handle, { backgroundColor: c.divider }]} />
          </View>
          <Text style={[styles.title, { color: c.studyText, fontFamily: serif }]}>
            {t('coachEndConfirm')}
          </Text>
          <Text style={{ color: c.studyMuted, lineHeight: 20 }}>{t('coachEndMessage')}</Text>
          <MotionPressable
            accessibilityRole="button"
            style={[
              styles.primary,
              { backgroundColor: c.accent },
            ]}
            onPress={onConfirm}
          >
            <Text style={{ color: c.buttonText, fontWeight: '700' }}>{t('coachFinishNow')}</Text>
          </MotionPressable>

          {onSaveDraft ? (
            <MotionPressable
              accessibilityRole="button"
              style={[
                styles.pauseDraft,
                { borderColor: c.border, backgroundColor: c.card },
              ]}
              onPress={onSaveDraft}
            >
              <Text style={{ color: c.studyText, fontWeight: '600', fontSize: 14 }}>
                {t('coachPauseSession')}
              </Text>
              <Text style={{ color: c.studyMuted, fontSize: 11, marginTop: 3, textAlign: 'center' }}>
                {t('coachPauseSessionHint')}
              </Text>
            </MotionPressable>
          ) : null}

          <MotionPressable
            accessibilityRole="button"
            style={[
              styles.cancel,
              { borderColor: c.border, backgroundColor: c.card },
            ]}
            onPress={onCancel}
          >
            <Text style={{ color: c.studyText, fontWeight: '600' }}>
              {cancelLabel ?? t('coachContinuePractice')}
            </Text>
          </MotionPressable>

          {onDiscard ? (
            <MotionPressable
              accessibilityRole="button"
              style={styles.discard}
              onPress={onDiscard}
            >
              <Text style={{ color: c.studyMuted, fontWeight: '600', fontSize: 13 }}>
                {t('coachDiscardSession')}
              </Text>
              <Text style={{ color: c.inkMuted, fontSize: 11, marginTop: 3 }}>
                {t('coachDiscardSessionHint')}
              </Text>
            </MotionPressable>
          ) : null}
        </Animated.View>
      </View>
    </Modal>
  );
}

const styles = StyleSheet.create({
  root: { flex: 1, justifyContent: 'flex-end' },
  mask: { backgroundColor: 'rgba(0,0,0,0.45)' },
  sheet: {
    borderTopLeftRadius: 24,
    borderTopRightRadius: 24,
    paddingHorizontal: 20,
    paddingTop: 6,
    paddingBottom: 34,
  },
  dragZone: { height: 26, alignItems: 'center', justifyContent: 'center' },
  handle: { width: 48, height: 4, borderRadius: 2 },
  title: { fontSize: 18, fontWeight: '700', marginBottom: 8 },
  primary: { alignItems: 'center', borderRadius: 14, paddingVertical: 14, marginTop: 20 },
  pauseDraft: {
    alignItems: 'center',
    borderWidth: 1,
    borderRadius: 14,
    paddingHorizontal: 14,
    paddingVertical: 11,
    marginTop: 9,
  },
  cancel: { alignItems: 'center', borderWidth: 1, borderRadius: 14, paddingVertical: 13, marginTop: 9 },
  discard: { alignItems: 'center', paddingTop: 14, paddingBottom: 4 },
});
