<script lang="ts">
  import Bookmark from '@lucide/svelte/icons/bookmark';
  import Search from '@lucide/svelte/icons/search';
  import MediaCard, { type MediaCardItem } from './MediaCard.svelte';
  import type { Messages } from '../lib/i18n';
  import type { SavedEntry } from '../lib/types';

  interface Props {
    entries: SavedEntry[];
    t: Messages;
    onOpenFile: (path: string) => void;
    onShowFolder: (path: string) => void;
    onCopyUrl: (url: string) => void;
    onRedownload: (url: string) => void;
    onRemoveSaved: (id: string) => void;
  }

  let {
    entries,
    t,
    onOpenFile,
    onShowFolder,
    onCopyUrl,
    onRedownload,
    onRemoveSaved
  }: Props = $props();

  let query = $state('');
  let openMenuId = $state<string | null>(null);

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return entries;
    return entries.filter(
      (e) =>
        e.title.toLowerCase().includes(q) ||
        e.author.toLowerCase().includes(q) ||
        e.source_url.toLowerCase().includes(q)
    );
  });

  function toCard(entry: SavedEntry): MediaCardItem {
    return {
      id: entry.id,
      title: entry.title,
      source_url: entry.source_url,
      platform: entry.platform,
      post_kind: entry.post_kind,
      format: entry.format,
      thumbnail_path: entry.thumbnail_path,
      total_bytes: entry.total_bytes,
      final_path: entry.final_path
    };
  }
</script>

<svelte:window
  onclick={() => (openMenuId = null)}
  onkeydown={(e) => {
    if (e.key === 'Escape') openMenuId = null;
  }}
/>

<section class="flex flex-col gap-5 pb-6" aria-labelledby="saved-heading">
  <div class="flex flex-wrap items-end justify-between gap-3">
    <div>
      <h2 id="saved-heading" class="font-display text-[22px] font-bold text-[var(--text-primary)]">
        {t.savedTitle}
      </h2>
      <p class="mt-0.5 text-[13px] text-[var(--text-secondary)]">{t.savedSub}</p>
    </div>

    {#if entries.length > 0}
      <div class="relative w-full max-w-[280px]">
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
          class="sv-input h-[38px] w-full pr-3 pl-9 text-xs"
        />
      </div>
    {/if}
  </div>

  {#if filtered.length === 0}
    <div class="sv-panel flex flex-col items-center justify-center gap-2.5 px-6 py-12 text-center">
      <div class="flex h-12 w-12 items-center justify-center rounded-2xl border border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--accent-mint)]">
        <Bookmark size={22} strokeWidth={1.7} aria-hidden="true" />
      </div>
      <p class="max-w-md text-[13.5px] text-[var(--text-secondary)]">{t.savedEmpty}</p>
    </div>
  {:else}
    <div class="sv-panel p-5">
      <div class="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
        {#each filtered as entry (entry.id)}
          <MediaCard
            item={toCard(entry)}
            isSaved={true}
            menuOpen={openMenuId === entry.id}
            {t}
            onToggleMenu={(id) => (openMenuId = openMenuId === id ? null : id)}
            onCloseMenu={() => (openMenuId = null)}
            {onOpenFile}
            {onShowFolder}
            {onCopyUrl}
            {onRedownload}
            onToggleSave={(item) => onRemoveSaved(item.id)}
            onRemove={onRemoveSaved}
            removeLabel={t.removeFavorite}
          />
        {/each}
      </div>
    </div>
  {/if}
</section>
