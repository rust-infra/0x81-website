import {
  createContext,
  useContext,
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { Animated, Easing, Platform, StyleSheet, Text } from 'react-native';
import { translate } from './i18n';
import { useReducedMotion } from './motion';

const ToastContext = createContext<(message: string) => void>(() => {});

export function ToastProvider({ children }: { children: ReactNode }) {
  const reduceMotion = useReducedMotion();
  const [message, setMessage] = useState<string | null>(null);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const sequenceRef = useRef(0);
  const progress = useRef(new Animated.Value(0)).current;

  useEffect(
    () => () => {
      if (timerRef.current) clearTimeout(timerRef.current);
      progress.stopAnimation();
    },
    [progress]
  );

  const show = (msg: string) => {
    setMessage(msg);
    const sequence = ++sequenceRef.current;
    if (timerRef.current) clearTimeout(timerRef.current);
    progress.stopAnimation();
    if (reduceMotion) {
      progress.setValue(1);
    } else {
      progress.setValue(0);
      Animated.timing(progress, {
        toValue: 1,
        duration: 180,
        easing: Easing.out(Easing.cubic),
        useNativeDriver: true,
      }).start();
    }
    timerRef.current = setTimeout(() => {
      if (sequence !== sequenceRef.current) return;
      if (reduceMotion) {
        setMessage(null);
        return;
      }
      Animated.timing(progress, {
        toValue: 0,
        duration: 220,
        easing: Easing.in(Easing.cubic),
        useNativeDriver: true,
      }).start(({ finished }) => {
        if (finished && sequence === sequenceRef.current) setMessage(null);
      });
    }, 2200);
  };

  return (
    <ToastContext.Provider value={show}>
      {children}
      {message ? (
        <Animated.View
          pointerEvents="none"
          style={[
            styles.toast,
            {
              opacity: progress,
              transform: [
                {
                  translateY: progress.interpolate({
                    inputRange: [0, 1],
                    outputRange: [-8, 0],
                  }),
                },
              ],
            },
          ]}
        >
          <Text accessibilityLiveRegion="polite" style={styles.text}>
            {message}
          </Text>
        </Animated.View>
      ) : null}
    </ToastContext.Provider>
  );
}

export function useToast() {
  return useContext(ToastContext);
}

export function confirmAsync(title: string, message: string): Promise<boolean> {
  if (Platform.OS === 'web') {
    return Promise.resolve(
      typeof window !== 'undefined' ? window.confirm(message) : true
    );
  }
  return new Promise((resolve) => {
    const { Alert } = require('react-native');
    Alert.alert(title, message, [
      { text: translate('cancel'), style: 'cancel', onPress: () => resolve(false) },
      { text: translate('confirm'), style: 'destructive', onPress: () => resolve(true) },
    ]);
  });
}

const styles = StyleSheet.create({
  toast: {
    position: 'absolute',
    top: 60,
    alignSelf: 'center',
    backgroundColor: 'rgba(0,0,0,0.78)',
    borderRadius: 999,
    paddingHorizontal: 18,
    paddingVertical: 10,
    zIndex: 1000,
    maxWidth: '80%',
  },
  text: { color: '#FFFFFF', fontSize: 14 },
});
