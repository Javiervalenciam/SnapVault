import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import type {
  AppSettings,
  DetectedRoute,
  DownloadJob,
  EngineStatus,
  MediaFormat,
  MediaItem,
  OutputConversion,
  Platform,
  PostKind,
  ProgressSnapshot
} from './types';

export interface EnqueueItemInput {
  source_url: string;
  direct_url: string;
  audio_url: string | null;
  http_headers: [string, string][];
  platform: Platform;
  post_kind: PostKind;
  remote_id: string;
  title: string;
  author: string;
  thumbnail_path: string | null;
  format: MediaFormat;
  conversion: OutputConversion;
  item_index: number | null;
  filesize_approx: number | null;
}

const isTauri = (): boolean =>
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export function resolveThumbnailSrc(item: {
  cached_thumbnail_path?: string | null;
  thumbnail_path?: string | null;
  thumbnail_url?: string | null;
}): string | null {
  const localPath = item.cached_thumbnail_path ?? item.thumbnail_path ?? null;
  if (localPath) {
    if (localPath.startsWith('http://') || localPath.startsWith('https://') || localPath.startsWith('data:') || localPath.startsWith('/')) {
      return localPath;
    }
    if (isTauri()) {
      return convertFileSrc(localPath);
    }
  }
  return item.thumbnail_url ?? null;
}

export const api = {
  isTauri,

  async detectSupportedUrls(text: string): Promise<DetectedRoute[]> {
    if (!isTauri()) {
      const lines = text
        .split(/\s+/)
        .map((s) => s.trim())
        .filter((s) => s.startsWith('http://') || s.startsWith('https://'));
      const routes: DetectedRoute[] = [];
      for (const u of lines) {
        try {
          const host = new URL(u).hostname.replace(/^www\./, '').toLowerCase();
          if (host === 'x.com' || host === 'twitter.com' || host.endsWith('.x.com')) {
            routes.push({ normalized_url: u, platform: 'x', post_kind: 'single', likely_requires_auth: false });
          } else if (host === 'instagram.com' || host.endsWith('.instagram.com')) {
            const kind: PostKind = u.includes('/reel') ? 'reel_short' : u.includes('/stories') ? 'story' : 'single';
            routes.push({ normalized_url: u, platform: 'instagram', post_kind: kind, likely_requires_auth: kind === 'story' });
          } else if (host === 'tiktok.com' || host.endsWith('.tiktok.com')) {
            routes.push({ normalized_url: u, platform: 'tiktok', post_kind: 'reel_short', likely_requires_auth: false });
          } else if (host === 'facebook.com' || host.endsWith('.facebook.com') || host === 'fb.watch') {
            routes.push({ normalized_url: u, platform: 'facebook', post_kind: u.includes('/reel') ? 'reel_short' : 'single', likely_requires_auth: false });
          }
        } catch {
          // Ignore malformed URLs during live typing
        }
      }
      return routes;
    }
    return invoke<DetectedRoute[]>('detect_supported_urls', { text });
  },

  async analyzeUrls(text: string): Promise<MediaItem[]> {
    return invoke<MediaItem[]>('analyze_urls', { text });
  },

  async enqueueDownloads(items: EnqueueItemInput[]): Promise<DownloadJob[]> {
    return invoke<DownloadJob[]>('enqueue_downloads', { items });
  },

  async pauseDownload(jobId: string): Promise<void> {
    if (!isTauri()) return;
    return invoke('pause_download', { jobId });
  },

  async resumeDownload(jobId: string): Promise<void> {
    if (!isTauri()) return;
    return invoke('resume_download', { jobId });
  },

  async cancelDownload(jobId: string): Promise<void> {
    if (!isTauri()) return;
    return invoke('cancel_download', { jobId });
  },

  async listActiveDownloads(): Promise<DownloadJob[]> {
    if (!isTauri()) return [];
    return invoke<DownloadJob[]>('list_active_downloads');
  },

  async searchHistory(
    query: string,
    platform: Platform | null,
    limit = 250,
    offset = 0
  ): Promise<DownloadJob[]> {
    if (!isTauri()) return [];
    return invoke<DownloadJob[]>('search_download_history', {
      query: query.trim() ? query : null,
      platform,
      limit,
      offset
    });
  },

  async deleteHistoryItem(jobId: string): Promise<void> {
    if (!isTauri()) return;
    return invoke('delete_history_item', { jobId });
  },

  async clearHistory(): Promise<number> {
    if (!isTauri()) return 0;
    return invoke<number>('clear_history');
  },

  async getSettings(): Promise<AppSettings> {
    if (!isTauri()) {
      return {
        download_dir: 'C:\\Usuarios\\Descargas\\SnapVault',
        filename_template: '{platform}_{author}_{date}_{title}_{id}',
        max_concurrent_downloads: 3,
        request_delay_ms: 600,
        clipboard_watcher_enabled: false,
        minimize_to_tray: true,
        start_with_windows: false,
        legal_notice_accepted: true,
        locale: 'es',
        theme_mode: 'dark',
        accent_theme: 'emerald-pulse',
        cookies: { source: 'none', has_encrypted_cookies_txt: false, updated_at: null }
      };
    }
    return invoke<AppSettings>('get_settings');
  },

  async saveSettings(settings: AppSettings): Promise<AppSettings> {
    if (!isTauri()) return settings;
    return invoke<AppSettings>('save_settings', { settings });
  },

  async acceptLegalNotice(): Promise<AppSettings> {
    return invoke<AppSettings>('accept_legal_notice');
  },

  async importCookiesFile(filePath: string): Promise<AppSettings> {
    return invoke<AppSettings>('import_cookies_file', { filePath });
  },

  async clearStoredCookies(): Promise<AppSettings> {
    return invoke<AppSettings>('clear_stored_cookies');
  },

  async getEnginesStatus(): Promise<EngineStatus[]> {
    if (!isTauri()) return [];
    return invoke<EngineStatus[]>('get_engines_status');
  },

  async updateAllEngines(): Promise<EngineStatus[]> {
    return invoke<EngineStatus[]>('update_all_engines');
  },

  async revealInFolder(path: string): Promise<void> {
    if (!isTauri()) return;
    return invoke('reveal_in_folder', { path });
  },

  async openDownloadedFile(path: string): Promise<void> {
    if (!isTauri()) return;
    return invoke('open_downloaded_file', { path });
  },

  async openExternalUrl(url: string): Promise<void> {
    if (isTauri()) {
      await invoke('open_external_url', { url });
      return;
    }
    window.open(url, '_blank', 'noopener,noreferrer');
  },

  async writeClipboardText(text: string): Promise<void> {
    if (isTauri()) {
      await writeText(text);
      return;
    }
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
    }
  },

  async onProgress(handler: (snap: ProgressSnapshot) => void): Promise<UnlistenFn> {
    if (!isTauri()) return () => {};
    return listen<ProgressSnapshot>('download://progress', (ev) => handler(ev.payload));
  },

  async onExternalLinks(handler: (links: string) => void): Promise<UnlistenFn> {
    if (!isTauri()) return () => {};
    return listen<string>('app://external-links', (ev) => handler(ev.payload));
  }
};
