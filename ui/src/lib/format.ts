import type {
  DownloadJob,
  JobStatus,
  MediaFormat,
  MediaItem,
  OutputConversion,
  Platform,
  PostKind,
  QuickDownloadPrefs
} from './types';

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes == null || bytes <= 0) return '—';
  const units = ['B', 'KB', 'MB', 'GB'];
  let val = bytes;
  let idx = 0;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx++;
  }
  return `${val.toFixed(idx === 0 ? 0 : 1)} ${units[idx]}`;
}

export function formatSpeed(bps: number): string {
  if (!bps || bps <= 0) return '0.0 MB/s';
  if (bps < 1024 * 1024) {
    return `${(bps / 1024).toFixed(0)} KB/s`;
  }
  return `${(bps / (1024 * 1024)).toFixed(1)} MB/s`;
}

export function formatEta(secs: number | null | undefined): string {
  if (secs == null || secs < 0 || !Number.isFinite(secs)) return '--:--';
  const m = Math.floor(secs / 60);
  const s = Math.floor(secs % 60);
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

export function formatDuration(secs: number | null | undefined): string | null {
  if (secs == null || secs <= 0 || !Number.isFinite(secs)) return null;
  const total = Math.round(secs);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  if (h > 0) {
    return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  }
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

export function platformLabel(p: Platform): string {
  switch (p) {
    case 'x':
      return 'X';
    case 'instagram':
      return 'Instagram';
    case 'facebook':
      return 'Facebook';
    case 'tiktok':
      return 'TikTok';
  }
}

export function platformBadgeStyle(p: Platform): string {
  switch (p) {
    case 'x':
      return 'background: rgba(244, 247, 249, 0.08); color: #F4F7F9; border-color: rgba(244, 247, 249, 0.22);';
    case 'instagram':
      return 'background: rgba(236, 72, 153, 0.14); color: #F472B6; border-color: rgba(236, 72, 153, 0.34);';
    case 'facebook':
      return 'background: rgba(59, 130, 246, 0.15); color: #60A5FA; border-color: rgba(59, 130, 246, 0.34);';
    case 'tiktok':
      return 'background: rgba(0, 217, 197, 0.14); color: #39F5CF; border-color: rgba(0, 217, 197, 0.34);';
  }
}

export function postKindLabel(k: PostKind, es = true): string {
  const mapEs: Record<PostKind, string> = {
    single: 'Publicación',
    carousel: 'Carrusel',
    reel_short: 'Reel / Short',
    story: 'Historia',
    story_highlight: 'Destacada',
    gif: 'GIF Animado',
    slideshow: 'Slideshow',
    thread: 'Hilo'
  };
  const mapEn: Record<PostKind, string> = {
    single: 'Post',
    carousel: 'Carousel',
    reel_short: 'Reel / Short',
    story: 'Story',
    story_highlight: 'Highlight',
    gif: 'Animated GIF',
    slideshow: 'Slideshow',
    thread: 'Thread'
  };
  return es ? mapEs[k] : mapEn[k];
}

export function mediaFormatTag(fmt: MediaFormat, conversion?: OutputConversion): string {
  if (conversion === 'animated_gif') return 'GIF';
  if (conversion === 'animated_webp') return 'WEBP';
  return fmt.toUpperCase();
}

export function mediaKindCategory(
  fmt: MediaFormat,
  kind?: PostKind,
  conversion?: OutputConversion
): 'video' | 'gif' | 'image' | 'audio' {
  if (conversion === 'animated_gif' || fmt === 'gif' || kind === 'gif') return 'gif';
  if (fmt === 'jpg' || fmt === 'png' || (fmt === 'webp' && conversion !== 'animated_webp')) {
    return 'image';
  }
  if (fmt === 'mp3' || fmt === 'm4a') return 'audio';
  return 'video';
}

export function jobCategoryLabel(
  job: Pick<DownloadJob, 'format' | 'post_kind' | 'conversion'>,
  es = true
): string {
  const cat = mediaKindCategory(job.format, job.post_kind, job.conversion);
  if (cat === 'gif') return 'GIF';
  if (cat === 'image') return es ? 'Imagen' : 'Image';
  if (cat === 'audio') return 'Audio';
  return 'Video';
}

export function jobStatusLabel(status: JobStatus, es = true): string {
  const mapEs: Record<JobStatus, string> = {
    queued: 'Pendiente',
    downloading: 'Descargando',
    post_processing: 'Procesando',
    paused: 'Pausada',
    completed: 'Completada',
    failed: 'Error',
    cancelled: 'Cancelada'
  };
  const mapEn: Record<JobStatus, string> = {
    queued: 'Queued',
    downloading: 'Downloading',
    post_processing: 'Processing',
    paused: 'Paused',
    completed: 'Completed',
    failed: 'Error',
    cancelled: 'Cancelled'
  };
  return es ? mapEs[status] : mapEn[status];
}

const QUALITY_HEIGHT_CAP: Record<QuickDownloadPrefs['quality'], number | null> = {
  max: null,
  '2160p': 2160,
  '1080p': 1080,
  '720p': 720,
  '480p': 480
};

export function pickPreferredVariantIndex(item: MediaItem, prefs: QuickDownloadPrefs): number {
  if (item.variants.length <= 1) return 0;

  const targetCap = prefs.maxQualityEnabled ? null : QUALITY_HEIGHT_CAP[prefs.quality];
  const preferredFmt = prefs.format === 'mp4' || prefs.format === 'webm' ? prefs.format : null;

  let bestIdx = 0;
  let bestScore = -Infinity;

  item.variants.forEach((v, idx) => {
    const height = v.height ?? 0;
    let score = 0;

    if (preferredFmt && v.format === preferredFmt) {
      score += 500;
    }

    if (targetCap == null) {
      score += height > 0 ? height : 1000 - idx * 10;
    } else if (height > 0) {
      if (height <= targetCap) {
        score += 2000 + height;
      } else {
        score += 1000 - (height - targetCap);
      }
    } else {
      score += 100 - idx * 5;
    }

    if (v.bitrate_kbps) {
      score += Math.min(200, v.bitrate_kbps / 100);
    }

    if (score > bestScore) {
      bestScore = score;
      bestIdx = idx;
    }
  });

  return bestIdx;
}

export function pickPreferredConversion(
  item: MediaItem,
  prefs: QuickDownloadPrefs
): OutputConversion {
  if (item.is_x_gif) {
    if (prefs.format === 'gif') return 'animated_gif';
    if (prefs.format === 'webp') return 'animated_webp';
  }
  return 'none';
}
