<script lang="ts">
  import Clock from '@lucide/svelte/icons/clock';
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import MediaCard, { type MediaCardItem } from './MediaCard.svelte';
  import type { Messages } from '../lib/i18n';

  interface Props {
    items: MediaCardItem[];
    savedIds: Set<string>;
    t: Messages;
    onViewHistory: () => void;
    onOpenFile: (path: string) => void;
    onShowFolder: (path: string) => void;
    onCopyUrl: (url: string) => void;
    onRedownload: (url: string) => void;
    onToggleSave: (item: MediaCardItem) => void;
    onRemoveHistory: (id: string) => void;
  }

  let {
    items,
    savedIds,
    t,
    onViewHistory,
    onOpenFile,
    onShowFolder,
    onCopyUrl,
    onRedownload,
    onToggleSave,
    onRemoveHistory
  }: Props = $props();

  let openMenuId = $state<string | null>(null);

  function closeMenu() {
    openMenuId = null;
  }
</script>

<svelte:window
  onclick={closeMenu}
  onkeydown={(e) => {
    if (e.key === 'Escape') closeMenu();
  }}
/>

<section
  class="sv-panel flex flex-col gap-4 px-5 py-4"
  aria-labelledby="recents-heading"
>
  <!-- Header Row -->
  <div class="flex flex-wrap items-start justify-between gap-2">
    <div class="flex items-start gap-2.5">
      <Clock size={18} strokeWidth={1.85} class="mt-0.5 shrink-0 text-[var(--text-secondary)]" aria-hidden="true" />
      <div>
        <h2 id="recents-heading" class="font-display text-[16.5px] leading-tight font-semibold text-[var(--text-primary)]">
          {t.recentsTitle}
        </h2>
        <p class="mt-0.5 text-[12px] text-[var(--text-muted)]">
          {t.recentsSub}
        </p>
      </div>
    </div>

    <button
      type="button"
      class="inline-flex cursor-pointer items-center gap-1.5 text-[12.5px] font-medium text-[var(--text-secondary)] transition-colors duration-150 hover:text-[var(--accent-mint)]"
      onclick={onViewHistory}
    >
      <span>{t.viewFullHistory}</span>
      <ArrowRight size={14} strokeWidth={1.9} aria-hidden="true" />
    </button>
  </div>

  <!-- Adaptive 3..5 Column Media Gallery -->
  {#if items.length === 0}
    <div class="flex items-center justify-center rounded-[12px] border border-dashed border-[var(--border-subtle)] bg-[var(--surface-input)]/60 px-4 py-6 text-center">
      <p class="text-[12.5px] text-[var(--text-muted)]">{t.recentsEmpty}</p>
    </div>
  {:else}
    <div class="grid grid-cols-2 gap-3.5 sm:grid-cols-3 lg:grid-cols-4 2xl:grid-cols-5">
      {#each items.slice(0, 5) as item (item.id)}
        <MediaCard
          {item}
          isSaved={savedIds.has(item.id) || savedIds.has(item.source_url)}
          menuOpen={openMenuId === item.id}
          {t}
          onToggleMenu={(id) => (openMenuId = openMenuId === id ? null : id)}
          onCloseMenu={closeMenu}
          {onOpenFile}
          {onShowFolder}
          {onCopyUrl}
          {onRedownload}
          {onToggleSave}
          onRemove={onRemoveHistory}
        />
      {/each}
    </div>
  {/if}
</section>
