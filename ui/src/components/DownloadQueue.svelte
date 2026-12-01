<script lang="ts">
  import Download from '@lucide/svelte/icons/download';
  import Pause from '@lucide/svelte/icons/pause';
  import XIcon from '@lucide/svelte/icons/x';
  import DownloadCard from './DownloadCard.svelte';
  import type { Messages } from '../lib/i18n';
  import type { DownloadJob, Locale } from '../lib/types';

  interface Props {
    jobs: DownloadJob[];
    t: Messages;
    locale: Locale;
    onPause: (id: string) => void;
    onResume: (id: string) => void;
    onCancel: (id: string) => void;
    onPauseAll: () => void;
    onCancelAll: () => void;
    onOpenFolder: (path: string) => void;
  }

  let {
    jobs,
    t,
    locale,
    onPause,
    onResume,
    onCancel,
    onPauseAll,
    onCancelAll,
    onOpenFolder
  }: Props = $props();

  const runningCount = $derived(
    jobs.filter((j) => j.status === 'downloading' || j.status === 'queued' || j.status === 'post_processing').length
  );
  const cancellableCount = $derived(
    jobs.filter((j) => j.status !== 'completed' && j.status !== 'cancelled').length
  );
</script>

<section class="flex flex-col gap-3" aria-labelledby="active-downloads-heading">
  <!-- Header Row -->
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2.5">
      <Download size={18} strokeWidth={2} class="text-[var(--accent)]" aria-hidden="true" />
      <h2 id="active-downloads-heading" class="font-display text-[17px] font-semibold text-[var(--text-primary)]">
        {t.queueTitle}
      </h2>
      {#if jobs.length > 0}
        <span
          class="sv-readout inline-flex h-[22px] min-w-[22px] items-center justify-center rounded-full border border-[var(--border-active)] bg-[var(--accent-soft)] px-1.5 text-[11.5px] font-semibold text-[var(--accent-mint)]"
        >
          {jobs.length}
        </span>
      {/if}
    </div>

    <div class="flex items-center gap-4 text-[12.5px]">
      <button
        type="button"
        disabled={runningCount === 0}
        onclick={onPauseAll}
        class="inline-flex cursor-pointer items-center gap-1.5 text-[var(--text-secondary)] transition-colors duration-150 hover:text-[var(--text-primary)] disabled:cursor-not-allowed disabled:opacity-40"
      >
        <Pause size={13.5} strokeWidth={1.9} aria-hidden="true" />
        <span>{t.pauseAll}</span>
      </button>

      <button
        type="button"
        disabled={cancellableCount === 0}
        onclick={onCancelAll}
        class="inline-flex cursor-pointer items-center gap-1.5 text-[var(--text-secondary)] transition-colors duration-150 hover:text-[var(--status-err)] disabled:cursor-not-allowed disabled:opacity-40"
      >
        <XIcon size={14} strokeWidth={1.9} aria-hidden="true" />
        <span>{t.cancelAll}</span>
      </button>
    </div>
  </div>

  <!-- Queue List or Compact Empty State -->
  {#if jobs.length === 0}
    <div
      class="sv-card flex flex-wrap items-center justify-between gap-4 px-5 py-4"
      style="background: radial-gradient(60% 110% at 8% 50%, rgba(0, 229, 168, 0.08) 0%, rgba(12, 27, 34, 0.72) 72%);"
    >
      <div class="flex items-center gap-4">
        <div
          class="flex h-12 w-12 shrink-0 items-center justify-center rounded-[14px] border border-[var(--border-active)]/70 bg-[var(--accent-soft)] text-[var(--accent-mint)]"
          aria-hidden="true"
        >
          <Download size={22} strokeWidth={1.8} />
        </div>
        <div class="min-w-0">
          <p class="font-display text-[15px] font-semibold text-[var(--text-primary)]">
            {t.queueEmptyTitle}
          </p>
          <p class="mt-0.5 text-[12.5px] text-[var(--text-secondary)]">
            {t.queueEmptySub}
          </p>
        </div>
      </div>

      <div class="flex items-center gap-2 text-[11.5px] text-[var(--text-muted)]">
        <kbd
          class="sv-readout rounded-md border border-[var(--border-strong)] bg-[var(--surface-elevated)] px-2 py-1 text-[11px] font-semibold text-[var(--text-primary)]"
        >
          Ctrl + V
        </kbd>
        <span class="hidden sm:inline">{t.queueEmptyHint}</span>
      </div>
    </div>
  {:else}
    <div class="flex flex-col gap-2.5" role="list" aria-live="polite">
      {#each jobs as job (job.id)}
        <div role="listitem">
          <DownloadCard {job} {t} {locale} {onPause} {onResume} {onCancel} {onOpenFolder} />
        </div>
      {/each}
    </div>
  {/if}
</section>
