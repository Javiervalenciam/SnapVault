<script lang="ts">
  import ImageIcon from '@lucide/svelte/icons/image';
  import Clapperboard from '@lucide/svelte/icons/clapperboard';
  import CircleDashed from '@lucide/svelte/icons/circle-dashed';
  import type { Messages } from '../lib/i18n';
  import type { Locale } from '../lib/types';

  interface Props {
    t: Messages;
    locale: Locale;
  }

  let { t, locale }: Props = $props();
</script>

<div class="flex flex-wrap items-center gap-1.5" aria-label={t.worksWith}>
  <span class="mr-1 text-[12px] font-medium text-[var(--text-muted)]">{t.worksWith}</span>

  <!-- X -->
  <span class="sv-chip">
    <svg viewBox="0 0 24 24" width="13" height="13" fill="currentColor" aria-hidden="true" class="text-[#F4F7F9]">
      <path d="M18.901 1.153h3.68l-8.04 9.19L24 22.846h-7.406l-5.8-7.584-6.638 7.584H.474l8.6-9.83L0 1.154h7.594l5.243 6.932ZM17.61 20.644h2.039L6.486 3.24H4.298Z" />
    </svg>
    <span>X</span>
  </span>

  <!-- Instagram -->
  <span class="sv-chip">
    <svg viewBox="0 0 24 24" width="13.5" height="13.5" fill="none" aria-hidden="true">
      <defs>
        <!-- unslop-anything-ignore slop-gradient -->
        <linearGradient id="svIgGrad" x1="2" y1="22" x2="22" y2="2" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color="#F59E0B" />
          <stop offset="50%" stop-color="#EC4899" />
          <stop offset="100%" stop-color="#8B5CF6" />
        </linearGradient>
      </defs>
      <rect x="3" y="3" width="18" height="18" rx="5" stroke="url(#svIgGrad)" stroke-width="2" />
      <circle cx="12" cy="12" r="4" stroke="url(#svIgGrad)" stroke-width="2" />
      <circle cx="17.2" cy="6.8" r="1.2" fill="#EC4899" />
    </svg>
    <span>Instagram</span>
  </span>

  <!-- TikTok -->
  <span class="sv-chip">
    <svg viewBox="0 0 24 24" width="13.5" height="13.5" fill="none" aria-hidden="true">
      <path
        d="M15.6 3c.5 2.4 2.1 4.1 4.4 4.5v2.8c-1.7 0-3.2-.5-4.4-1.5v6.4a5.6 5.6 0 1 1-4.8-5.5v2.9a2.8 2.8 0 1 0 2 2.7V3h2.8Z"
        fill="#25F4EE"
        transform="translate(-0.6 -0.4)"
        opacity="0.85"
      />
      <path
        d="M15.6 3c.5 2.4 2.1 4.1 4.4 4.5v2.8c-1.7 0-3.2-.5-4.4-1.5v6.4a5.6 5.6 0 1 1-4.8-5.5v2.9a2.8 2.8 0 1 0 2 2.7V3h2.8Z"
        fill="#FE2C55"
        transform="translate(0.5 0.4)"
        opacity="0.85"
      />
      <path
        d="M15.6 3c.5 2.4 2.1 4.1 4.4 4.5v2.8c-1.7 0-3.2-.5-4.4-1.5v6.4a5.6 5.6 0 1 1-4.8-5.5v2.9a2.8 2.8 0 1 0 2 2.7V3h2.8Z"
        fill="#F4F7F9"
      />
    </svg>
    <span>TikTok</span>
  </span>

  <!-- Facebook -->
  <span class="sv-chip">
    <svg viewBox="0 0 24 24" width="13.5" height="13.5" fill="none" aria-hidden="true">
      <circle cx="12" cy="12" r="10" fill="#1877F2" />
      <path
        d="M13.5 21.8v-7h2.3l.4-2.8h-2.7V10.2c0-.8.2-1.4 1.4-1.4h1.4V6.3c-.3 0-1.1-.1-2.1-.1-2.1 0-3.5 1.3-3.5 3.6v2.2H8.4v2.8h2.3v7h2.8Z"
        fill="#FFFFFF"
      />
    </svg>
    <span>Facebook</span>
  </span>

  <!-- GIFs -->
  <span class="sv-chip">
    <span class="inline-flex h-4 items-center rounded-[4px] border border-[#a78bfa]/40 bg-[#8b5cf6]/20 px-1 text-[9px] font-bold tracking-tight text-[#c4b5fd]">
      GIF
    </span>
    <span>GIFs</span>
  </span>

  <!-- Imágenes -->
  <span class="sv-chip">
    <ImageIcon size={13.5} strokeWidth={1.9} class="text-[#34d399]" aria-hidden="true" />
    <span>{locale === 'es' ? 'Imágenes' : 'Images'}</span>
  </span>

  <!-- Reels -->
  <span class="sv-chip">
    <Clapperboard size={13.5} strokeWidth={1.9} class="text-[#f472b6]" aria-hidden="true" />
    <span>Reels</span>
  </span>

  <!-- Historias -->
  <span class="sv-chip">
    <CircleDashed size={13.5} strokeWidth={1.9} class="text-[#c084fc]" aria-hidden="true" />
    <span>{locale === 'es' ? 'Historias' : 'Stories'}</span>
  </span>
</div>
