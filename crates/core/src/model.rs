use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    X,
    Instagram,
    Facebook,
    TikTok,
}

impl Platform {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Instagram => "instagram",
            Self::Facebook => "facebook",
            Self::TikTok => "tiktok",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::X => "X (Twitter)",
            Self::Instagram => "Instagram",
            Self::Facebook => "Facebook",
            Self::TikTok => "TikTok",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostKind {
    Single,
    Carousel,
    ReelShort,
    Story,
    StoryHighlight,
    Gif,
    Slideshow,
    Thread,
}

impl PostKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Carousel => "carousel",
            Self::ReelShort => "reel_short",
            Self::Story => "story",
            Self::StoryHighlight => "story_highlight",
            Self::Gif => "gif",
            Self::Slideshow => "slideshow",
            Self::Thread => "thread",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineKind {
    YtDlp,
    GalleryDl,
    Ffmpeg,
}

impl EngineKind {
    pub const fn exe_name(self) -> &'static str {
        match self {
            Self::YtDlp => "yt-dlp.exe",
            Self::GalleryDl => "gallery-dl.exe",
            Self::Ffmpeg => "ffmpeg.exe",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaFormat {
    Mp4,
    Webm,
    Gif,
    Webp,
    Jpg,
    Png,
    Mp3,
    M4a,
}

impl MediaFormat {
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Webm => "webm",
            Self::Gif => "gif",
            Self::Webp => "webp",
            Self::Jpg => "jpg",
            Self::Png => "png",
            Self::Mp3 => "mp3",
            Self::M4a => "m4a",
        }
    }
}

/// Opción especial de post-procesado para GIFs de X (que son MP4 nativos) o unión AV.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputConversion {
    #[default]
    None,
    AnimatedGif,
    AnimatedWebp,
    RemuxMp4,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaVariant {
    pub format_id: String,
    pub label: String,
    pub direct_url: String,
    pub audio_url: Option<String>,
    pub format: MediaFormat,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub filesize_approx: Option<u64>,
    pub bitrate_kbps: Option<u32>,
    pub http_headers: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItem {
    pub id: Uuid,
    pub remote_id: String,
    pub source_url: String,
    pub platform: Platform,
    pub post_kind: PostKind,
    pub title: String,
    pub author: String,
    pub thumbnail_url: Option<String>,
    pub cached_thumbnail_path: Option<String>,
    pub duration_secs: Option<f64>,
    pub item_index: usize,
    pub total_items: usize,
    pub is_x_gif: bool,
    pub variants: Vec<MediaVariant>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobPriority {
    Low = 0,
    #[default]
    Normal = 1,
    High = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Downloading,
    PostProcessing,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadJob {
    pub id: Uuid,
    pub source_url: String,
    pub direct_url: String,
    pub audio_url: Option<String>,
    pub http_headers: Vec<(String, String)>,
    pub platform: Platform,
    pub post_kind: PostKind,
    pub title: String,
    pub author: String,
    pub thumbnail_path: Option<String>,
    pub format: MediaFormat,
    pub conversion: OutputConversion,
    pub target_dir: String,
    pub file_name: String,
    pub final_path: Option<String>,
    pub priority: JobPriority,
    pub status: JobStatus,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed_bps: u64,
    pub eta_secs: Option<u64>,
    pub retry_count: u32,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressSnapshot {
    pub job_id: Uuid,
    pub status: JobStatus,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub progress_pct: f32,
    pub speed_bps: u64,
    pub eta_secs: Option<u64>,
    pub final_path: Option<String>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Locale {
    #[default]
    Es,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccentTheme {
    CyberIndigo,
    #[default]
    EmeraldPulse,
    SunsetCoral,
    ObsidianCyan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrowserSource {
    #[default]
    None,
    Edge,
    Chrome,
    Firefox,
    CookiesFile,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CookieConfig {
    pub source: BrowserSource,
    pub has_encrypted_cookies_txt: bool,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineStatus {
    pub kind: EngineKind,
    pub installed: bool,
    pub version: Option<String>,
    pub sha256: Option<String>,
    pub executable_path: String,
    pub license: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub download_dir: String,
    pub filename_template: String,
    pub max_concurrent_downloads: u8,
    pub request_delay_ms: u64,
    pub clipboard_watcher_enabled: bool,
    pub minimize_to_tray: bool,
    pub start_with_windows: bool,
    pub legal_notice_accepted: bool,
    pub locale: Locale,
    pub theme_mode: ThemeMode,
    pub accent_theme: AccentTheme,
    pub cookies: CookieConfig,
}

impl AppSettings {
    pub fn clamped_concurrency(&self) -> usize {
        usize::from(self.max_concurrent_downloads.clamp(1, 8))
    }
}
