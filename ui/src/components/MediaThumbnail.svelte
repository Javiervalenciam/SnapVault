<script lang="ts">
  import Play from '@lucide/svelte/icons/play';
  import ImageIcon from '@lucide/svelte/icons/image';
  import Music from '@lucide/svelte/icons/music';
  import Film from '@lucide/svelte/icons/film';
  import type { MediaFormat, OutputConversion, PostKind } from '../lib/types';
  import { formatDuration, mediaKindCategory } from '../lib/format';

  interface Props {
    src: string | null;
    alt: string;
    format: MediaFormat;
    postKind?: PostKind;
    conversion?: OutputConversion;
    durationSecs?: number | null;
    size?: 'queue' | 'card';
  }

  let {
    src,
    alt,
    format,
    postKind = 'single',
    conversion = 'none',
    durationSecs = null,
    size = 'card'
  }: Props = $props();

  let imgFailed = $state(false);

  const category = $derived(mediaKindCategory(format, postKind, conversion));
  const durationLabel = $derived(formatDuration(durationSecs));
  const showImage = $derived(Boolean(src) && !imgFailed);

  const placeholderBg = $derived.by(() => {
    switch (category) {
      case 'gif':
        return 'linear-gradient(135deg, #1b1736 0%, #102a38 55%, #0c1d27 100%)';
      case 'image':
        return 'linear-gradient(135deg, #0b2c33 0%, #0f3d3e 55%, #0a1f28 100%)';
      case 'audio':
        return 'linear-gradient(135deg, #152236 0%, #0d2b31 100%)';
      default:
        return 'linear-gradient(135deg, #0e2c34 0%, #10373c 50%, #081b23 100%)';
    }
  });
</script>

<div
  class="sv-thumb relative aspect-video w-full overflow-hidden rounded-[10px] bg-[var(--surface-elevated)]"
  style={!showImage ? `background: ${placeholderBg};` : undefined}
>
  {#if showImage}
    <img
      src={src!}
      {alt}
      loading="lazy"
      decoding="async"
      onerror={() => (imgFailed = true)}
      class="block h-full w-full object-cover transition-[filter] duration-200 ease-out group-hover:brightness-105"
    />
    <div
      class="pointer-events-none absolute inset-0 bg-gradient-to-t from-black/45 via-transparent to-black/10"
      aria-hidden="true"
    ></div>
  {:else}
    <!-- Clean vector fallback when no cached thumbnail exists -->
    <div class="flex h-full w-full items-center justify-center">
      {#if category === 'image'}
        <ImageIcon size={size === 'queue' ? 20 : 24} strokeWidth={1.55} class="text-[#39f5cf]/70" aria-hidden="true" />
      {:else if category === 'audio'}
        <Music size={size === 'queue' ? 20 : 24} strokeWidth={1.55} class="text-[#39f5cf]/70" aria-hidden="true" />
      {:else if category === 'gif'}
        <span class="rounded-md border border-[#39f5cf]/35 bg-[#00e5a8]/12 px-2 py-0.5 text-[11px] font-bold tracking-wider text-[#39f5cf]">
          GIF
        </span>
      {:else}
        <Film size={size === 'queue' ? 20 : 24} strokeWidth={1.55} class="text-[#39f5cf]/70" aria-hidden="true" />
      {/if}
    </div>
  {/if}

  <!-- Center Play Triangle for Queue Video Thumbnails -->
  {#if size === 'queue' && category === 'video' && showImage}
    <div class="pointer-events-none absolute inset-0 flex items-center justify-center" aria-hidden="true">
      <span class="inline-flex h-7 w-7 items-center justify-center rounded-full bg-black/58 text-white/95">
        <Play size={12} fill="currentColor" strokeWidth={0} class="translate-x-[1px]" />
      </span>
    </div>
  {/if}

  <!-- Bottom-Left Kind Glyph on Gallery Cards -->
  {#if size === 'card'}
    <span
      class="pointer-events-none absolute bottom-1.5 left-1.5 inline-flex h-5 w-5 items-center justify-center rounded-md bg-black/68 text-white/92"
      aria-hidden="true"
    >
      {#if category === 'image'}
        <ImageIcon size={11} strokeWidth={2} />
      {:else if category === 'audio'}
        <Music size={11} strokeWidth={2} />
      {:else}
        <Play size={10} fill="currentColor" strokeWidth={0} class="translate-x-[0.5px]" />
      {/if}
    </span>
  {/if}

  <!-- Bottom-Right Duration or GIF Badge -->
  {#if category === 'gif'}
    <span
      class="sv-readout pointer-events-none absolute right-1.5 bottom-1.5 rounded-[5px] bg-black/78 px-1.5 py-0.5 text-[10px] leading-none font-bold tracking-wide text-white"
    >
      GIF
    </span>
  {:else if durationLabel}
    <span
      class="sv-readout pointer-events-none absolute right-1.5 bottom-1.5 rounded-[5px] bg-black/78 px-1.5 py-0.5 text-[10px] leading-none font-semibold text-white"
    >
      {durationLabel}
    </span>
  {/if}
</div>
