import { Tabs } from 'expo-router';
import { StyleSheet, Text, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { MotionPressable } from '../../components/MotionPressable';
import { TabIcon } from '../../components/TabIcons';
import {
  TAB_BAR_BOTTOM_GAP,
  TAB_BAR_HEIGHT,
  TAB_BAR_TOP_RESERVE,
  TAB_SCREENS,
  type TabIconName,
} from '../../lib/navigation-contract';
import { getHomeColors } from '../../lib/cozy-theme';
import { useI18n } from '../../lib/i18n';
import { useReducedMotion } from '../../lib/motion';
import { useTheme } from '../../lib/theme-context';

export default function TabsLayout() {
  const { theme } = useTheme();
  const { t } = useI18n();
  const reduceMotion = useReducedMotion();
  return (
    <Tabs
      screenOptions={{
        headerShown: false,
        tabBarActiveTintColor: theme.colors.ink,
        tabBarInactiveTintColor: theme.colors.inkLight,
        animation: reduceMotion ? 'none' : 'fade',
      }}
      tabBar={(props) => <AppTabBar {...props} />}
    >
      {TAB_SCREENS.map((screen) => (
        <Tabs.Screen
          key={screen.name}
          name={screen.name}
          options={{ title: t(screen.titleKey) }}
        />
      ))}
    </Tabs>
  );
}

type AppTabBarProps = {
  state: {
    index: number;
    routes: Array<{ key: string; name: string; params?: object }>;
  };
  descriptors: Record<string, { options?: { title?: string } }>;
  navigation: {
    emit: (event: {
      type: 'tabPress';
      target: string;
      canPreventDefault: true;
    }) => { defaultPrevented: boolean };
    navigate: (name: string, params?: object) => void;
  };
};

function AppTabBar({ state, descriptors, navigation }: AppTabBarProps) {
  const insets = useSafeAreaInsets();
  const { theme } = useTheme();
  const { t } = useI18n();
  const c = theme.colors;
  const routes = state.routes;
  const activeRoute = state.routes[state.index];
  const cozy = activeRoute?.name === 'rehearse' ? getHomeColors(theme.name) : null;

  return (
    <View
      pointerEvents="box-none"
      style={[styles.outer, { height: TAB_BAR_HEIGHT + TAB_BAR_TOP_RESERVE + insets.bottom }]}
    >
      <View
        style={[
          styles.bar,
          {
            marginBottom: insets.bottom + TAB_BAR_BOTTOM_GAP,
            backgroundColor: cozy ? cozy.tabBg : c.navBg,
            borderColor: cozy ? cozy.tabBorder : c.border,
          },
          cozy
            ? {
                marginHorizontal: 16,
                paddingHorizontal: 6,
                paddingVertical: 6,
                shadowColor: cozy.shadow,
                shadowOpacity: cozy.tabShadowOpacity,
              }
            : null,
        ]}
      >
        {routes.map((route) => {
          const index = state.routes.findIndex((item) => item.key === route.key);
          const focused = state.index === index;
          const options = descriptors[route.key]?.options;
          const label = options?.title ?? t(TAB_SCREENS.find((item) => item.name === route.name)?.titleKey ?? '');
          const iconName = TAB_SCREENS.find((item) => item.name === route.name)?.icon as
            | TabIconName
            | undefined;
          const onPress = () => {
            const event = navigation.emit({
              type: 'tabPress',
              target: route.key,
              canPreventDefault: true,
            });
            if (!focused && !event.defaultPrevented) {
              navigation.navigate(route.name, route.params);
            }
          };
          return (
            <MotionPressable
              key={route.key}
              accessibilityRole="button"
              accessibilityState={focused ? { selected: true } : {}}
              accessibilityLabel={label}
              onPress={onPress}
              style={
                cozy
                  ? [
                      styles.cozyItem,
                      focused && styles.cozyItemActive,
                      focused ? { backgroundColor: cozy.tabActiveBg } : null,
                    ]
                  : styles.item
              }
              scaleTo={0.94}
            >
              {iconName ? (
                <TabIcon
                  name={iconName}
                  color={
                    cozy
                      ? focused
                        ? cozy.tabActiveFg
                        : cozy.tabInactive
                      : focused
                        ? c.ink
                        : c.navText
                  }
                  focused={focused}
                  pillColor={cozy ? 'transparent' : c.accentLight}
                />
              ) : null}
              <Text
                maxFontSizeMultiplier={cozy ? 1.2 : undefined}
                style={
                  cozy
                    ? [
                        styles.cozyLabel,
                        {
                          color: focused ? cozy.tabActiveFg : cozy.tabInactive,
                          fontWeight: focused ? '800' : '700',
                        },
                      ]
                    : [
                        styles.label,
                        {
                          color: focused ? c.ink : c.navText,
                          fontWeight: focused ? '600' : '500',
                        },
                      ]
                }
              >
                {label}
              </Text>
            </MotionPressable>
          );
        })}
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  outer: {
    position: 'absolute',
    left: 0,
    right: 0,
    bottom: 0,
    justifyContent: 'flex-end',
  },
  bar: {
    height: TAB_BAR_HEIGHT,
    marginHorizontal: 22,
    borderWidth: 1,
    borderRadius: 999,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-around',
    shadowColor: '#000',
    shadowOpacity: 0.08,
    shadowRadius: 18,
    shadowOffset: { width: 0, height: 4 },
    elevation: 8,
  },
  item: { flex: 1, alignItems: 'center', justifyContent: 'center', gap: 3 },
  cozyItem: {
    flex: 1,
    height: 46,
    borderRadius: 999,
    alignItems: 'center',
    justifyContent: 'center',
    gap: 1,
  },
  cozyItemActive: { flex: 1.18 },
  label: { fontSize: 9 },
  cozyLabel: { fontSize: 9.5 },
});
