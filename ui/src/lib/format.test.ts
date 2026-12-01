import { describe, expect, it } from 'vitest';
import {
  formatBytes,
  formatDuration,
  formatEta,
  formatSpeed,
  pickPreferredConversion,
  pickPreferredVariantIndex,
  platformLabel,
  postKindLabel
} from './format';
import type { MediaItem } from './types';

describe('SnapVault UI formatters', () => {
  it('formats byte sizes cleanly', () => {
    expect(formatBytes(null)).toBe('—');
    expect(formatBytes(512)).toBe('512 B');
    expect(formatBytes(1048576)).toBe('1.0 MB');
  });

  it('formats transfer speed, ETA and media duration with tabular precision', () => {
    expect(formatSpeed(0)).toBe('0.0 MB/s');
    expect(formatSpeed(5 * 1024 * 1024)).toBe('5.0 MB/s');
    expect(formatEta(65)).toBe('01:05');
    expect(formatEta(null)).toBe('--:--');
    expect(formatDuration(266)).toBe('04:26');
    expect(formatDuration(3665)).toBe('1:01:05');
    expect(formatDuration(null)).toBeNull();
  });

  it('maps platforms and post kinds in Spanish and English', () => {
    expect(platformLabel('x')).toBe('X');
    expect(platformLabel('tiktok')).toBe('TikTok');
    expect(postKindLabel('carousel', true)).toBe('Carrusel');
    expect(postKindLabel('carousel', false)).toBe('Carousel');
  });

  it('selects preferred media variant and X GIF conversion from Quick Settings', () => {
    const sampleItem: MediaItem = {
      id: 'item-1',
      remote_id: '123',
      source_url: 'https://x.com/u/status/123',
      platform: 'x',
      post_kind: 'gif',
      title: 'Sample',
      author: 'u',
      thumbnail_url: null,
      cached_thumbnail_path: null,
      duration_secs: 8,
      item_index: 0,
      total_items: 1,
      is_x_gif: true,
      created_at: '2026-11-30T00:00:00Z',
      variants: [
        {
          format_id: '2160',
          label: '4K',
          direct_url: 'https://example.com/4k.mp4',
          audio_url: null,
          format: 'mp4',
          width: 3840,
          height: 2160,
          filesize_approx: 400_000_000,
          bitrate_kbps: 15000,
          http_headers: []
        },
        {
          format_id: '720',
          label: '720p',
          direct_url: 'https://example.com/720.mp4',
          audio_url: null,
          format: 'mp4',
          width: 1280,
          height: 720,
          filesize_approx: 45_000_000,
          bitrate_kbps: 3000,
          http_headers: []
        }
      ]
    };

    expect(
      pickPreferredVariantIndex(sampleItem, {
        quality: 'max',
        format: 'mp4',
        maxQualityEnabled: true
      })
    ).toBe(0);
    expect(
      pickPreferredVariantIndex(sampleItem, {
        quality: '720p',
        format: 'mp4',
        maxQualityEnabled: false
      })
    ).toBe(1);
    expect(
      pickPreferredConversion(sampleItem, {
        quality: 'max',
        format: 'gif',
        maxQualityEnabled: true
      })
    ).toBe('animated_gif');
  });
});
