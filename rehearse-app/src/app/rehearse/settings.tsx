import { Redirect } from 'expo-router';

// 演练偏好已经合并进主设置页（`(tabs)/settings.tsx`）。
// 保留旧路由并重定向，避免历史深链、快捷入口和已保存的跳转落到空白页。
export default function CoachSettingsRedirect() {
  return <Redirect href="/(tabs)/settings" />;
}
