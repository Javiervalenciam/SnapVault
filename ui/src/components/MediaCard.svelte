<script lang="ts">
  import MoreVertical from '@lucide/svelte/icons/more-vertical';
  import Film from '@lucide/svelte/icons/film';
  import ImageIcon from '@lucide/svelte/icons/image';
  import Music from '@lucide/svelte/icons/music';
  import ExternalLink from '@lucide/svelte/icons/external-link';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Copy from '@lucide/svelte/icons/copy';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import Bookmark from '@lucide/svelte/icons/bookmark';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import MediaThumbnail from './MediaThumbnail.svelte';
  import { resolveThumbnailSrc } from '../lib/api';
  import { formatBytes, mediaFormatTag, mediaKindCategory } from '../lib/format';
  import type { Messages } from '../lib/i18n';
  import type { MediaFormat, OutputConversion, Platform, PostKind } from '../lib/types';

  export interface MediaCardItem {
    id: string;
    title: string;
    source_url: string;
    platform: Platform;
    post_kind: PostKind;
    format: MediaFormat;
    conversion?: OutputConversion;
    thumbnail_path: string | null;
    total_bytes: number | null;
    final_path: string | null;
    duration_secs?: number | null;
  }

  interface Props {
    item: MediaCardItem;
    isSaved: boolean;
    menuOpen: boolean;
    t: Messages;
    onToggleMenu: (id: string) => void;
    onCloseMenu: () => void;
    onOpenFile: (path: string) => void;
    onShowFolder: (path: string) => void;
    onCopyUrl: (url: string) => void;
    onRedownload: (url: string) => void;
    onToggleSave: (item: MediaCardItem) => void;
    onRemove?: (id: string) => void;
    removeLabel?: string;
  }

  let {
    item,
    isSaved,
    menuOpen,
    t,
    onToggleMenu,
    onCloseMenu,
    onOpenFile,
    onShowFolder,
    onCopyUrl,
    onRedownload,
    onToggleSave,
    onRemove,
    removeLabel
  }: Props = $props();

  const thumb = $derived(resolveThumbnailSrc({ thumbnail_path: item.thumbnail_path }));
  const fmtTag = $derived(mediaFormatTag(item.format, item.conversion));
  const category = $derived(mediaKindCategory(item.format, item.post_kind, item.conversion));
  const sizeText = $derived(formatBytes(item.total_bytes));

  function handleAction(fn: () => void) {
    onCloseMenu();
    fn();
  }
</script>

<article class="group relative flex min-w-0 flex-col gap-2">
  <button
    type="button"
    class="block w-full cursor-pointer rounded-[10px] text-left focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)]"
    title={item.final_path ? t.openFile : item.title}
    onclick={() => {
      if (item.final_path) {
        onOpenFile(item.final_path);
      } else {
        onRedownload(item.source_url);
      }
    }}
  >
    <MediaThumbnail
      src={thumb}
      alt={item.title}
      format={item.format}
      postKind={item.post_kind}
      conversion={item.conversion}
      durationSecs={item.duration_secs ?? null}
      size="card"
    />
  </button>

  <div class="flex items-start justify-between gap-1.5 px-0.5">
    <div class="min-w-0 flex-1">
      <p
        class="truncate text-[12.5px] leading-snug font-medium text-[var(--text-primary)]"
        title={item.title}
      >
        {item.title}
      </p>
      <p class="sv-readout mt-0.5 flex items-center gap-1.5 text-[11px] text-[var(--text-muted)]">
        {#if category === 'image'}
          <ImageIcon size={11.5} strokeWidth={1.8} class="shrink-0 text-[var(--text-secondary)]" aria-hidden="true" />
        {:else if category === 'audio'}
          <Music size={11.5} strokeWidth={1.8} class="shrink-0 text-[var(--text-secondary)]" aria-hidden="true" />
        {:else}
          <Film size={11.5} strokeWidth={1.8} class="shrink-0 text-[var(--text-secondary)]" aria-hidden="true" />
        {/if}
        <span class="truncate">{fmtTag} · {sizeText}</span>
      </p>
    </div>

    <div class="relative shrink-0">
      <button
        type="button"
        class="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-lg text-[var(--text-muted)] transition-[background-color,color] duration-150 hover:bg-white/8 hover:text-[var(--text-primary)]"
        aria-label="Opciones para {item.title}"
        aria-haspopup="menu"
        aria-expanded={menuOpen}
        onclick={(e) => {
          e.stopPropagation();
          onToggleMenu(item.id);
        }}
      >
        <MoreVertical size={14} strokeWidth={1.9} aria-hidden="true" />
      </button>

      {#if menuOpen}
        <div
          role="menu"
          class="absolute right-0 bottom-8 z-40 w-[200px] overflow-hidden rounded-[12px] border border-[var(--border-strong)] bg-[#0c1d25]/96 p-1.5 text-xs shadow-2xl backdrop-blur-xl"
          style="transform-origin: bottom right;"
        >
          {#if item.final_path}
            <button
              type="button"
              role="menuitem"
              class="flex w-full cursor-pointer items-center gap-2 rounded-lg px-2.5 py-2 text-left text-[var(--text-primary)] transition-colors duration-100 hover:bg-white/8"
              onclick={() => handleAction(() => item.final_path && onOpenFile(item.final_path))}
            >
              <ExternalLink size={13.5} class="text-[var(--accent-mint)]" aria-hidden="true" />
              <span>{t.openFile}</span>
            </button>
            <button
              type="button"
              role="menuitem"
              class="flex w-full cursor-pointer items-center gap-2 rounded-lg px-2.5 py-2 text-left text-[var(--text-primary)] transition-colors duration-100 hover:bg-white/8"
              onclick={() => handleAction(() => item.final_path && onShowFolder(item.final_path))}
            >
              <FolderOpen size={13.5} class="text-[var(--text-secondary)]" aria-hidden="true" />
              <span>{t.showInFolder}</span>
            </button>
          {/if}

          <button
            type="button"
            role="menuitem"
            class="flex w-full cursor-pointer items-center gap-2 rounded-lg px-2.5 py-2 text-left text-[var(--text-primary)] transition-colors duration-100 hover:bg-white/8"
            onclick={() => handleAction(() => onCopyUrl(item.source_url))}
          >
            <Copy size={13.5} class="text-[var(--text-secondary)]" aria-hidden="true" />
            <span>{t.copyOriginalUrl}</span>
          </button>

          <button
            type="button"
            role="menuitem"
            class="flex w-full cursor-pointer items-center gap-2 rounded-lg px-2.5 py-2 text-left text-[var(--text-primary)] transition-colors duration-100 hover:bg-white/8"
            onclick={() => handleAction(() => onRedownload(item.source_url))}
          >
            <RotateCcw size={13.5} class="text-[var(--text-secondary)]" aria-hidden="true" />
            <span>{t.redownload}</span>
          </button>

          <button
            type="button"
            role="menuitem"
            class="flex w-full cursor-pointer items-center gap-2 rounded-lg px-2.5 py-2 text-left text-[var(--text-primary)] transition-colors duration-100 hover:bg-white/8"
            onclick={() => handleAction(() => onToggleSave(item))}
          >
            <Bookmark
              size={13.5}
              class={isSaved ? 'fill-[var(--accent)] text-[var(--accent)]' : 'text-[var(--text-secondary)]'}
              aria-hidden="true"
            />
            <span>{isSaved ? t.removeFavorite : t.saveFavorite}</span>
          </button>

          {#if onRemove}
            <div class="my-1 border-t border-[var(--border-subtle)]"></div>
            <button
              type="button"
              role="menuitem"
              class="flex w-full cursor-pointer items-center gap-2 rounded-lg px-2.5 py-2 text-left text-[var(--status-err)] transition-colors duration-100 hover:bg-[#f87171]/12"
              onclick={() => handleAction(() => onRemove(item.id))}
            >
              <Trash2 size={13.5} aria-hidden="true" />
              <span>{removeLabel ?? t.removeFromHistory}</span>
            </button>
          {/if}
        </div>
      {/if}
    </div>
  </div>
</article>
