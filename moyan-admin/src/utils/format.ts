import dayjs from "dayjs";

export function formatDateTime(
  value: string | null | undefined,
  fallback = "—",
): string {
  return value ? dayjs(value).format("YYYY-MM-DD HH:mm") : fallback;
}

export function formatDateTimeSeconds(
  value: string | null | undefined,
  fallback = "—",
): string {
  return value ? dayjs(value).format("YYYY-MM-DD HH:mm:ss") : fallback;
}

export function providerLabel(provider: string): string {
  const labels: Record<string, string> = {
    google: "Google",
    kimi: "Kimi",
    telegram: "Telegram",
    wechat: "微信",
  };
  return labels[provider.toLowerCase()] ?? provider;
}
