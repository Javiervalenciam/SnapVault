<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import ExternalLink from '@lucide/svelte/icons/external-link';
  import Copy from '@lucide/svelte/icons/copy';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import Bookmark from '@lucide/svelte/icons/bookmark';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import CheckCircle2 from '@lucide/svelte/icons/check-circle-2';
  import AlertTriangle from '@lucide/svelte/icons/alert-triangle';
  import Clock from '@lucide/svelte/icons/clock';
  import { api } from '../lib/api';
  import {
    formatBytes,
    mediaFormatTag,
    platformBadgeStyle,
    platformLabel,
    postKindLabel
  } from '../lib/format';
  import type { Messages } from '../lib/i18n';
  import type { DownloadJob, Locale, Platform } from '../lib/types';

  interface Props {
    t: Messages;
    locale: Locale;
    savedIds: Set<string>;
    refreshToken: number;
    onOpenFile: (path: string) => void;
    onShowFolder: (path: string) => void;
    onCopyUrl: (url: string) => void;
    onRedownload: (url: string) => void;
    onToggleSaveJob: (job: DownloadJob) => void;
    onHistoryMutated: () => void;
  }

  let {
    t,
    locale,
    savedIds,
    refreshToken,
    onOpenFile,
    onShowFolder,
    onCopyUrl,
    onRedownload,
    onToggleSaveJob,
    onHistoryMutated
  }: Props = $props();

  const ROW_HEIGHT = 76;
  const OVERSCAN = 6;

  let query = $state('');
  let selectedPlatform = $state<Platform | null>(null);
  let items = $state<DownloadJob[]>([]);
  let scrollTop = $state(0);
  let viewportHeight = $state(460);

  async function refreshHistory() {
    items = await api.searchHistory(query, selectedPlatform, 500, 0);
  }

  $effect(() => {
    void query;
    void selectedPlatform;
    void refreshToken;
    void refreshHistory();
  });

  const totalHeight = $derived(items.length * ROW_HEIGHT);
  const startIndex = $derived(Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - OVERSCAN));
  const endIndex = $derived(
    Math.min(items.length, Math.ceil((scrollTop + viewportHeight) / ROW_HEIGHT) + OVERSCAN)
  );
  const visibleSlice = $derived(items.slice(startIndex, endIndex));
  const offsetY = $derived(startIndex * ROW_HEIGHT);

  async function handleClear() {
    await api.clearHistory();
    await refreshHistory();
    onHistoryMutated();
  }

  async function handleDeleteOne(jobId: string) {
    await api.deleteHistoryItem(jobId);
    items = items.filter((j) => j.id !== jobId);
    onHistoryMutated();
  }

  const platforms: (Platform | null)[] = [null, 'x', 'instagram', 'facebook', 'tiktok'];
</script>

<section class="flex h-full min-h-[420px] flex-col gap-4 pb-4" aria-labelledby="history-heading">
  <div class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h2 id="history-heading" class="font-display text-[22px] font-bold text-[var(--text-primary)]">
        {t.historyTitle}
      </h2>
      <p class="mt-0.5 text-[12.5px] text-[var(--text-secondary)]">
        {items.length} {locale === 'es' ? 'elemento(s) registrados' : 'recorded item(s)'}
      </p>
    </div>

    <button type="button" class="sv-btn sv-btn-ghost text-xs" disabled={items.length === 0} onclick={handleClear}>
      <Trash2 size={14} strokeWidth={1.8} aria-hidden="true" />
      <span>{t.historyClear}</span>
    </button>
  </div>

  <div class="flex flex-wrap items-center gap-2.5">
    <div class="relative min-w-[220px] flex-1">
      <Search
        size={15}
        strokeWidth={1.8}
        class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-[var(--text-muted)]"
        aria-hidden="true"
      />
      <input
        type="search"
        bind:value={query}
        placeholder={t.historySearch}
        aria-label={t.historySearch}
        class="sv-input h-[40px] w-full pr-3 pl-9 text-xs"
      />
    </div>

    <div class="flex flex-wrap items-center gap-1.5" role="group" aria-label="Filtro por plataforma">
      {#each platforms as p}
        <button
          type="button"
          class="sv-btn min-h-[34px] px-3 text-xs {selectedPlatform === p ? 'sv-btn-primary' : 'sv-btn-ghost'}"
          onclick={() => (selectedPlatform = p)}
        >
          {p === null ? t.filterAll : platformLabel(p)}
        </button>
      {/each}
    </div>
  </div>

  {#if items.length === 0}
    <div class="sv-panel flex flex-1 flex-col items-center justify-center gap-2.5 p-10 text-center">
      <Clock size={26} strokeWidth={1.6} class="text-[var(--text-muted)]" aria-hidden="true" />
      <p class="text-[13.5px] text-[var(--text-secondary)]">{t.historyEmpty}</p>
    </div>
  {:else}
    <div
      class="sv-panel sv-scroll flex-1 overflow-y-auto"
      bind:clientHeight={viewportHeight}
      onscroll={(e) => (scrollTop = e.currentTarget.scrollTop)}
      role="list"
    >
      <div style="height: {totalHeight}px; position: relative;">
        <div style="transform: translateY({offsetY}px);">
          {#each visibleSlice as job (job.id)}
            {@const isBookmarked = savedIds.has(job.id) || savedIds.has(job.source_url)}
            <div
              role="listitem"
              style="height: {ROW_HEIGHT}px;"
              class="flex items-center justify-between gap-3 border-b border-[var(--border-subtle)] px-4 transition-colors duration-150 hover:bg-white/[0.03]"
            >
              <div class="min-w-0 flex-1">
                <div class="flex items-center gap-2">
                  <span
                    class="rounded-full border px-2 py-0.5 text-[10.5px] font-semibold"
                    style={platformBadgeStyle(job.platform)}
                  >
                    {platformLabel(job.platform)}
                  </span>
                  <span class="sv-readout text-[11px] text-[var(--text-muted)]">
                    {mediaFormatTag(job.format, job.conversion)} · {postKindLabel(job.post_kind, locale === 'es')} · @{job.author}
                  </span>
                </div>
                <p class="mt-1 truncate text-[13.5px] font-medium text-[var(--text-primary)]">{job.title}</p>
              </div>

              <div class="flex shrink-0 items-center gap-2">
                <span class="sv-readout mr-1 text-xs text-[var(--text-secondary)]">
                  {formatBytes(job.total_bytes || job.downloaded_bytes)}
                </span>

                {#if job.status === 'completed'}
                  <CheckCircle2 size={16} class="text-[var(--status-ok)]" aria-label="Completado" />
                {:else if job.status === 'failed'}
                  <AlertTriangle size={16} class="text-[var(--status-err)]" aria-label="Error" />
                {/if}

                {#if job.final_path}
                  <button
                    type="button"
                    class="sv-icon-btn h-8 w-8"
                    title={t.openFile}
                    aria-label={t.openFile}
                    onclick={() => job.final_path && onOpenFile(job.final_path)}
                  >
                    <ExternalLink size={14} strokeWidth={1.8} aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="sv-icon-btn h-8 w-8"
                    title={t.showInFolder}
                    aria-label={t.showInFolder}
                    onclick={() => job.final_path && onShowFolder(job.final_path)}
                  >
                    <FolderOpen size={14} strokeWidth={1.8} aria-hidden="true" />
                  </button>
                {/if}

                <button
                  type="button"
                  class="sv-icon-btn h-8 w-8"
                  title={t.copyOriginalUrl}
                  aria-label={t.copyOriginalUrl}
                  onclick={() => onCopyUrl(job.source_url)}
                >
                  <Copy size={14} strokeWidth={1.8} aria-hidden="true" />
                </button>

                <button
                  type="button"
                  class="sv-icon-btn h-8 w-8"
                  title={t.redownload}
                  aria-label={t.redownload}
                  onclick={() => onRedownload(job.source_url)}
                >
                  <RotateCcw size={14} strokeWidth={1.8} aria-hidden="true" />
                </button>

                <button
                  type="button"
                  class="sv-icon-btn h-8 w-8 {isBookmarked ? 'border-[var(--border-active)] text-[var(--accent)]' : ''}"
                  title={isBookmarked ? t.removeFavorite : t.saveFavorite}
                  aria-label={isBookmarked ? t.removeFavorite : t.saveFavorite}
                  onclick={() => onToggleSaveJob(job)}
                >
                  <Bookmark size={14} strokeWidth={1.8} class={isBookmarked ? 'fill-current' : ''} aria-hidden="true" />
                </button>

                <button
                  type="button"
                  class="sv-icon-btn h-8 w-8 hover:border-[var(--status-err)]/45 hover:text-[var(--status-err)]"
                  title={t.removeFromHistory}
                  aria-label={t.removeFromHistory}
                  onclick={() => handleDeleteOne(job.id)}
                >
                  <Trash2 size={14} strokeWidth={1.8} aria-hidden="true" />
                </button>
              </div>
            </div>
          {/each}
        </div>
      </div>
    </div>
  {/if}
</section>
