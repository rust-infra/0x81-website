import type { MicroRequest } from './api-client';

const SERVICE = 'micro-rehearse-backend';

export type PodcastClipState =
  | 'missing'
  | 'queued'
  | 'processing'
  | 'ready'
  | 'failed';

export interface PodcastClipStatus {
  key: string;
  status: PodcastClipState;
  url?: string;
  error?: string;
  queuePosition?: number;
  version?: string;
}

export interface PodcastClipApi {
  request: (
    text: string,
    options?: { enqueue?: boolean }
  ) => Promise<PodcastClipStatus>;
  status: (key: string) => Promise<PodcastClipStatus>;
}

export interface PodcastClipSource {
  uri: string;
  headers: { Authorization: string };
}

function normalizeClip(value: Partial<PodcastClipStatus>): PodcastClipStatus {
  const clip: PodcastClipStatus = {
    key: value.key ?? '',
    status: value.status ?? 'missing',
  };
  if (value.url) clip.url = value.url;
  if (value.error) clip.error = value.error;
  if (typeof value.queuePosition === 'number') {
    clip.queuePosition = value.queuePosition;
  }
  if (value.version) clip.version = value.version;
  return clip;
}

export function createPodcastClipApi(micro: MicroRequest): PodcastClipApi {
  return {
    request: async (text, options) => {
      const body: Record<string, unknown> = { text };
      if (options?.enqueue !== undefined) body.enqueue = options.enqueue;
      return normalizeClip(
        await micro<Partial<PodcastClipStatus>>(
          SERVICE,
          'PodcastService.CreateClip',
          body
        )
      );
    },
    status: async (key) =>
      normalizeClip(
        await micro<Partial<PodcastClipStatus>>(
          SERVICE,
          'PodcastService.GetClip',
          { key }
        )
      ),
  };
}

export function resolvePodcastClipSource(
  status: PodcastClipStatus,
  token: string | null,
  baseUrl: string
): PodcastClipSource | null {
  if (status.status !== 'ready' || !status.url || !token) return null;
  return {
    uri: `${baseUrl}${status.url}`,
    headers: { Authorization: `Bearer ${token}` },
  };
}

function blobToDataUri(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result));
    reader.onerror = () => reject(reader.error ?? new Error('poster read failed'));
    reader.readAsDataURL(blob);
  });
}

export async function loadPodcastPoster(
  token: string | null,
  baseUrl: string,
  fetchImpl: typeof fetch = fetch
): Promise<string | null> {
  if (!token) return null;
  const response = await fetchImpl(`${baseUrl}/api/rehearse/podcast/poster`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!response.ok) return null;
  return blobToDataUri(await response.blob());
}
