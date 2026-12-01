import type { DownloadJob, QuickDownloadPrefs, SavedEntry } from './types';

const PREFS_KEY = 'snapvault.quick_prefs.v2';
const SAVED_KEY = 'snapvault.saved_items.v2';

export const DEFAULT_QUICK_PREFS: QuickDownloadPrefs = {
  quality: 'max',
  format: 'mp4',
  maxQualityEnabled: true
};

export function loadQuickPrefs(): QuickDownloadPrefs {
  if (typeof window === 'undefined') return { ...DEFAULT_QUICK_PREFS };
  try {
    const raw = window.localStorage.getItem(PREFS_KEY);
    if (!raw) return { ...DEFAULT_QUICK_PREFS };
    const parsed = JSON.parse(raw) as Partial<QuickDownloadPrefs>;
    const quality =
      parsed.quality && ['max', '2160p', '1080p', '720p', '480p'].includes(parsed.quality)
        ? parsed.quality
        : 'max';
    const format =
      parsed.format && ['mp4', 'webm', 'gif', 'webp', 'original'].includes(parsed.format)
        ? parsed.format
        : 'mp4';
    const maxQualityEnabled =
      typeof parsed.maxQualityEnabled === 'boolean' ? parsed.maxQualityEnabled : quality === 'max';
    return { quality, format, maxQualityEnabled };
  } catch {
    return { ...DEFAULT_QUICK_PREFS };
  }
}

export function saveQuickPrefs(prefs: QuickDownloadPrefs): void {
  if (typeof window === 'undefined') return;
  try {
    window.localStorage.setItem(PREFS_KEY, JSON.stringify(prefs));
  } catch {
    // Ignore storage quota errors
  }
}

export function loadSavedEntries(): SavedEntry[] {
  if (typeof window === 'undefined') return [];
  try {
    const raw = window.localStorage.getItem(SAVED_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? (parsed as SavedEntry[]) : [];
  } catch {
    return [];
  }
}

export function persistSavedEntries(entries: SavedEntry[]): void {
  if (typeof window === 'undefined') return;
  try {
    window.localStorage.setItem(SAVED_KEY, JSON.stringify(entries));
  } catch {
    // Ignore storage quota errors
  }
}

export function jobToSavedEntry(job: DownloadJob): SavedEntry {
  return {
    id: job.id,
    source_url: job.source_url,
    platform: job.platform,
    post_kind: job.post_kind,
    title: job.title,
    author: job.author,
    thumbnail_path: job.thumbnail_path,
    format: job.format,
    total_bytes: job.total_bytes ?? (job.downloaded_bytes > 0 ? job.downloaded_bytes : null),
    final_path: job.final_path,
    saved_at: new Date().toISOString()
  };
}
