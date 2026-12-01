<script lang="ts">
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import XIcon from '@lucide/svelte/icons/x';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import CheckCircle2 from '@lucide/svelte/icons/check-circle-2';
  import AlertCircle from '@lucide/svelte/icons/alert-circle';
  import MediaThumbnail from './MediaThumbnail.svelte';
  import { resolveThumbnailSrc } from '../lib/api';
  import {
    formatBytes,
    formatEta,
    formatSpeed,
    jobCategoryLabel,
    jobStatusLabel,
    mediaFormatTag,
    platformLabel
  } from '../lib/format';
  import type { Messages } from '../lib/i18n';
  import type { DownloadJob, Locale } from '../lib/types';

  interface Props {
    job: DownloadJob;
    t: Messages;
    locale: Locale;
    onPause: (id: string) => void;
    onResume: (id: string) => void;
    onCancel: (id: string) => void;
    onOpenFolder: (path: string) => void;
  }

  let { job, t, locale, onPause, onResume, onCancel, onOpenFolder }: Props = $props();

  const pct = $derived(
    job.status === 'completed'
      ? 100
      : job.total_bytes && job.total_bytes > 0
        ? Math.min(100, Math.max(0, (job.downloaded_bytes / job.total_bytes) * 100))
        : 0
  );

  const thumbSrc = $derived(resolveThumbnailSrc(job));
  const categoryText = $derived(jobCategoryLabel(job, locale === 'es'));
  const formatText = $derived(mediaFormatTag(job.format, job.conversion));
  const sizeText = $derived(
    job.total_bytes && job.total_bytes > 0
      ? formatBytes(job.total_bytes)
      : job.downloaded_bytes > 0
        ? formatBytes(job.downloaded_bytes)
        : null
  );
  const statusText = $derived(jobStatusLabel(job.status, locale === 'es'));
  const isPausable = $derived(job.status === 'downloading' || job.status === 'queued');
  const isResumable = $derived(job.status === 'paused' || job.status === 'failed');
  const isCancellable = $derived(job.status !== 'completed' && job.status !== 'cancelled');
</script>

<article
  class="sv-card group flex items-center gap-3.5 px-3.5 py-3 hover:border-[var(--border-strong)]"
  data-status={job.status}
>
  <!-- 16:9 Media Thumbnail -->
  <div class="w-[106px] shrink-0 sm:w-[116px]">
    <MediaThumbnail
      src={thumbSrc}
      alt={job.title}
      format={job.format}
      postKind={job.post_kind}
      conversion={job.conversion}
      size="queue"
    />
  </div>

  <!-- Info + Progress -->
  <div class="flex min-w-0 flex-1 flex-col gap-1.5">
    <div class="flex items-start justify-between gap-2">
      <div class="min-w-0">
        <h3 class="truncate text-[14.5px] leading-snug font-semibold text-[var(--text-primary)]">
          {job.title}
        </h3>
        <p class="mt-0.5 flex flex-wrap items-center gap-x-1.5 text-[12px] text-[var(--text-secondary)]">
          <span>{categoryText}</span>
          {#if categoryText.toUpperCase() !== formatText}
            <span class="text-[var(--text-muted)]">·</span>
            <span>{formatText}</span>
          {/if}
          <span class="text-[var(--text-muted)]">·</span>
          <span>{platformLabel(job.platform)}</span>
          {#if sizeText}
            <span class="text-[var(--text-muted)]">·</span>
            <span class="sv-readout">{sizeText}</span>
          {/if}
          {#if job.status !== 'downloading'}
            <span class="text-[var(--text-muted)]">·</span>
            <span
              class="font-medium {job.status === 'completed'
                ? 'text-[var(--status-ok)]'
                : job.status === 'failed'
                  ? 'text-[var(--status-err)]'
                  : job.status === 'paused'
                    ? 'text-[var(--status-warn)]'
                    : 'text-[var(--accent-mint)]'}"
            >
              {statusText}
            </span>
          {/if}
        </p>
      </div>
    </div>

    {#if job.error_message && job.status === 'failed'}
      <p class="flex items-center gap-1.5 truncate text-[11.5px] text-[var(--status-err)]">
        <AlertCircle size={13} aria-hidden="true" class="shrink-0" />
        <span class="truncate">{job.error_message}</span>
      </p>
    {:else}
      <!-- Slim Glowing Emerald-Cyan Progress Bar + Live Tabular Metrics -->
      <div class="mt-1 flex items-center gap-3">
        <div
          class="sv-progress-track flex-1"
          role="progressbar"
          aria-valuenow={Math.round(pct)}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-label={job.title}
        >
          <div
            class="sv-progress-fill"
            style="transform: scaleX({pct / 100}); {job.status === 'paused' ? 'opacity: 0.52;' : ''}"
          ></div>
        </div>

        <div class="sv-readout flex shrink-0 items-center gap-3 text-[12px]">
          <span class="min-w-[36px] text-right font-semibold text-[var(--text-primary)]">
            {Math.round(pct)}%
          </span>
          {#if job.status === 'downloading'}
            <span class="min-w-[68px] text-right text-[var(--text-secondary)]">
              {formatSpeed(job.speed_bps)}
            </span>
            {#if job.eta_secs != null && job.eta_secs > 0}
              <span class="hidden text-[var(--text-muted)] sm:inline">
                {formatEta(job.eta_secs)}
              </span>
            {/if}
          {:else if job.status === 'post_processing'}
            <span class="text-[var(--accent-mint)]">FFmpeg…</span>
          {/if}
        </div>
      </div>
    {/if}
  </div>

  <!-- Action Controls -->
  <div class="flex shrink-0 items-center gap-1.5">
    {#if isPausable}
      <button
        type="button"
        class="sv-icon-btn"
        title={t.pause}
        aria-label="{t.pause}: {job.title}"
        onclick={() => onPause(job.id)}
      >
        <Pause size={15} strokeWidth={1.9} aria-hidden="true" />
      </button>
    {:else if isResumable}
      <button
        type="button"
        class="sv-icon-btn hover:border-[var(--accent)]/50 hover:text-[var(--accent-mint)]"
        title={t.resume}
        aria-label="{t.resume}: {job.title}"
        onclick={() => onResume(job.id)}
      >
        <Play size={15} strokeWidth={1.9} aria-hidden="true" />
      </button>
    {/if}

    {#if job.status === 'completed' && job.final_path}
      <span class="inline-flex h-8 w-8 items-center justify-center text-[var(--status-ok)]" aria-label={statusText}>
        <CheckCircle2 size={16} strokeWidth={2} aria-hidden="true" />
      </span>
      <button
        type="button"
        class="sv-icon-btn"
        title={t.openFolder}
        aria-label="{t.openFolder}: {job.title}"
        onclick={() => job.final_path && onOpenFolder(job.final_path)}
      >
        <FolderOpen size={15} strokeWidth={1.8} aria-hidden="true" />
      </button>
    {/if}

    {#if isCancellable}
      <button
        type="button"
        class="sv-icon-btn hover:border-[var(--status-err)]/45 hover:text-[var(--status-err)]"
        title={t.cancel}
        aria-label="{t.cancel}: {job.title}"
        onclick={() => onCancel(job.id)}
      >
        <XIcon size={15} strokeWidth={1.9} aria-hidden="true" />
      </button>
    {/if}
  </div>
</article>
