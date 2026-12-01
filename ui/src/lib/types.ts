export type Platform = 'x' | 'instagram' | 'facebook' | 'tiktok';
export type PostKind =
  | 'single'
  | 'carousel'
  | 'reel_short'
  | 'story'
  | 'story_highlight'
  | 'gif'
  | 'slideshow'
  | 'thread';

export type MediaFormat = 'mp4' | 'webm' | 'gif' | 'webp' | 'jpg' | 'png' | 'mp3' | 'm4a';
export type OutputConversion = 'none' | 'animated_gif' | 'animated_webp' | 'remux_mp4';
export type JobPriority = 'low' | 'normal' | 'high';
export type JobStatus =
  | 'queued'
  | 'downloading'
  | 'post_processing'
  | 'paused'
  | 'completed'
  | 'failed'
  | 'cancelled';

export type Locale = 'es' | 'en';
export type ThemeMode = 'system' | 'dark' | 'light';
export type AccentTheme = 'cyber-indigo' | 'emerald-pulse' | 'sunset-coral' | 'obsidian-cyan';
export type BrowserSource = 'none' | 'edge' | 'chrome' | 'firefox' | 'cookies_file';
export type EngineKind = 'yt_dlp' | 'gallery_dl' | 'ffmpeg';

export type NavTab = 'home' | 'downloads' | 'history' | 'saved' | 'settings';
export type VideoQualityPreset = 'max' | '2160p' | '1080p' | '720p' | '480p';
export type PreferredFormatPreset = 'mp4' | 'webm' | 'gif' | 'webp' | 'original';

export interface QuickDownloadPrefs {
  quality: VideoQualityPreset;
  format: PreferredFormatPreset;
  maxQualityEnabled: boolean;
}

export interface SavedEntry {
  id: string;
  source_url: string;
  platform: Platform;
  post_kind: PostKind;
  title: string;
  author: string;
  thumbnail_path: string | null;
  format: MediaFormat;
  total_bytes: number | null;
  final_path: string | null;
  saved_at: string;
}

export interface ToastMessage {
  id: number;
  text: string;
  tone: 'ok' | 'info' | 'warn' | 'err';
}

export interface DetectedRoute {
  normalized_url: string;
  platform: Platform;
  post_kind: PostKind;
  likely_requires_auth: boolean;
}

export interface MediaVariant {
  format_id: string;
  label: string;
  direct_url: string;
  audio_url: string | null;
  format: MediaFormat;
  width: number | null;
  height: number | null;
  filesize_approx: number | null;
  bitrate_kbps: number | null;
  http_headers: [string, string][];
}

export interface MediaItem {
  id: string;
  remote_id: string;
  source_url: string;
  platform: Platform;
  post_kind: PostKind;
  title: string;
  author: string;
  thumbnail_url: string | null;
  cached_thumbnail_path: string | null;
  duration_secs: number | null;
  item_index: number;
  total_items: number;
  is_x_gif: boolean;
  variants: MediaVariant[];
  created_at: string;
}

export interface DownloadJob {
  id: string;
  source_url: string;
  direct_url: string;
  audio_url: string | null;
  http_headers: [string, string][];
  platform: Platform;
  post_kind: PostKind;
  title: string;
  author: string;
  thumbnail_path: string | null;
  format: MediaFormat;
  conversion: OutputConversion;
  target_dir: string;
  file_name: string;
  final_path: string | null;
  priority: JobPriority;
  status: JobStatus;
  downloaded_bytes: number;
  total_bytes: number | null;
  speed_bps: number;
  eta_secs: number | null;
  retry_count: number;
  error_message: string | null;
  created_at: string;
  updated_at: string;
}

export interface ProgressSnapshot {
  job_id: string;
  status: JobStatus;
  downloaded_bytes: number;
  total_bytes: number | null;
  progress_pct: number;
  speed_bps: number;
  eta_secs: number | null;
  final_path: string | null;
  error_message: string | null;
}

export interface CookieConfig {
  source: BrowserSource;
  has_encrypted_cookies_txt: boolean;
  updated_at: string | null;
}

export interface AppSettings {
  download_dir: string;
  filename_template: string;
  max_concurrent_downloads: number;
  request_delay_ms: number;
  clipboard_watcher_enabled: boolean;
  minimize_to_tray: boolean;
  start_with_windows: boolean;
  legal_notice_accepted: boolean;
  locale: Locale;
  theme_mode: ThemeMode;
  accent_theme: AccentTheme;
  cookies: CookieConfig;
}

export interface EngineStatus {
  kind: EngineKind;
  installed: boolean;
  version: string | null;
  sha256: string | null;
  executable_path: string;
  license: string;
}

export interface SnapErrorPayload {
  code?: string;
  message?: string;
  actionable_hint?: string | null;
}
