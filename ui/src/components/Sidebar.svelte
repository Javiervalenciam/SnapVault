<script lang="ts">
  import Home from '@lucide/svelte/icons/home';
  import Download from '@lucide/svelte/icons/download';
  import History from '@lucide/svelte/icons/history';
  import Bookmark from '@lucide/svelte/icons/bookmark';
  import Settings from '@lucide/svelte/icons/settings';
  import BrandLogo from './BrandLogo.svelte';
  import type { Messages } from '../lib/i18n';
  import type { Locale, NavTab } from '../lib/types';

  interface Props {
    activeTab: NavTab;
    activeCount: number;
    savedCount: number;
    t: Messages;
    locale: Locale;
    mobileOpen: boolean;
    onSelectTab: (tab: NavTab) => void;
    onCloseMobile: () => void;
  }

  let {
    activeTab,
    activeCount,
    savedCount,
    t,
    locale,
    mobileOpen,
    onSelectTab,
    onCloseMobile
  }: Props = $props();

  let tipIndex = $state(0);

  const tipsEs = [
    {
      title: 'Descarga videos, GIFs e imágenes',
      sub: 'Desde tus redes y sitios favoritos, en máxima calidad.'
    },
    {
      title: 'Captura al instante con Ctrl + V',
      sub: 'Pega uno o varios enlaces por línea y analiza sin pasos extra.'
    },
    {
      title: 'Carruseles, Reels e Historias',
      sub: 'Elige resolución exacta o convierte GIFs de X a GIF y WebP.'
    },
    {
      title: 'Sesiones seguras con DPAPI',
      sub: 'Tus cookies cifradas localmente en Windows, sin telemetría.'
    }
  ];

  const tipsEn = [
    {
      title: 'Download videos, GIFs & images',
      sub: 'From your favorite social networks and sites, in maximum quality.'
    },
    {
      title: 'Instant capture with Ctrl + V',
      sub: 'Paste one or multiple URLs per line and analyze in one step.'
    },
    {
      title: 'Carousels, Reels & Stories',
      sub: 'Pick exact resolution or convert X GIFs into animated GIF/WebP.'
    },
    {
      title: 'Encrypted DPAPI Vault',
      sub: 'Your cookies stay locally encrypted on Windows, zero telemetry.'
    }
  ];

  const tips = $derived(locale === 'es' ? tipsEs : tipsEn);
  const currentTip = $derived(tips[tipIndex] ?? tips[0]!);

  function selectNav(tab: NavTab) {
    onSelectTab(tab);
    onCloseMobile();
  }
</script>

{#if mobileOpen}
  <button
    type="button"
    class="fixed inset-0 z-30 bg-black/60 backdrop-blur-[2px] lg:hidden"
    aria-label="Cerrar menú lateral"
    onclick={onCloseMobile}
  ></button>
{/if}

<aside
  aria-label="Navegación lateral"
  class="fixed top-[46px] bottom-0 left-0 z-40 flex w-[256px] shrink-0 flex-col border-r border-[var(--border-subtle)] bg-[var(--bg-sidebar)] px-4 pt-5 pb-4 backdrop-blur-md transition-transform duration-200 ease-out lg:static lg:z-10 lg:w-[clamp(228px,16.5vw,268px)] lg:translate-x-0 {mobileOpen
    ? 'translate-x-0'
    : '-translate-x-full'}"
>
  <!-- Top Brand Header -->
  <div class="mb-6 flex items-center gap-3 px-1">
    <BrandLogo size={42} uid="sidebar" />
    <div class="min-w-0">
      <div class="font-display truncate text-[21px] leading-tight font-bold text-[var(--text-primary)]">
        SnapVault
      </div>
      <p class="truncate text-[11.5px] leading-snug text-[var(--text-muted)]">
        {t.brandSubtitle}
      </p>
    </div>
  </div>

  <!-- Primary Navigation -->
  <nav class="flex flex-col gap-1.5" aria-label="Navegación principal">
    <button
      type="button"
      class="sv-nav-item"
      aria-current={activeTab === 'home' ? 'page' : undefined}
      onclick={() => selectNav('home')}
    >
      <Home
        size={18}
        strokeWidth={1.75}
        class={activeTab === 'home' ? 'text-[var(--accent-mint)]' : 'text-[var(--text-secondary)]'}
        aria-hidden="true"
      />
      <span>{t.navHome}</span>
    </button>

    <button
      type="button"
      class="sv-nav-item"
      aria-current={activeTab === 'downloads' ? 'page' : undefined}
      onclick={() => selectNav('downloads')}
    >
      <Download
        size={18}
        strokeWidth={1.75}
        class={activeTab === 'downloads' ? 'text-[var(--accent-mint)]' : 'text-[var(--text-secondary)]'}
        aria-hidden="true"
      />
      <span class="flex-1 text-left">{t.navDownloads}</span>
      {#if activeCount > 0}
        <span
          class="sv-readout inline-flex h-5 min-w-[20px] items-center justify-center rounded-full bg-[var(--accent)] px-1.5 text-[11px] font-bold text-[var(--on-accent)]"
        >
          {activeCount}
        </span>
      {/if}
    </button>

    <button
      type="button"
      class="sv-nav-item"
      aria-current={activeTab === 'history' ? 'page' : undefined}
      onclick={() => selectNav('history')}
    >
      <History
        size={18}
        strokeWidth={1.75}
        class={activeTab === 'history' ? 'text-[var(--accent-mint)]' : 'text-[var(--text-secondary)]'}
        aria-hidden="true"
      />
      <span>{t.navHistory}</span>
    </button>

    <button
      type="button"
      class="sv-nav-item"
      aria-current={activeTab === 'saved' ? 'page' : undefined}
      onclick={() => selectNav('saved')}
    >
      <Bookmark
        size={18}
        strokeWidth={1.75}
        class={activeTab === 'saved' ? 'text-[var(--accent-mint)]' : 'text-[var(--text-secondary)]'}
        aria-hidden="true"
      />
      <span class="flex-1 text-left">{t.navSaved}</span>
      {#if savedCount > 0}
        <span
          class="sv-readout inline-flex h-5 min-w-[20px] items-center justify-center rounded-full bg-white/8 px-1.5 text-[11px] font-medium text-[var(--text-secondary)]"
        >
          {savedCount}
        </span>
      {/if}
    </button>

    <button
      type="button"
      class="sv-nav-item"
      aria-current={activeTab === 'settings' ? 'page' : undefined}
      title="Ctrl+,"
      onclick={() => selectNav('settings')}
    >
      <Settings
        size={18}
        strokeWidth={1.75}
        class={activeTab === 'settings' ? 'text-[var(--accent-mint)]' : 'text-[var(--text-secondary)]'}
        aria-hidden="true"
      />
      <span>{t.navSettings}</span>
    </button>
  </nav>

  <!-- Bottom Feature Showcase Card (Exact Mockup Composition) -->
  <div
    class="relative mt-auto overflow-hidden rounded-[18px] border border-[var(--border-subtle)] px-4 pt-5 pb-4 text-center"
    style="background: radial-gradient(85% 65% at 50% 18%, rgba(0, 229, 168, 0.16) 0%, rgba(11, 29, 36, 0.78) 60%, rgba(6, 18, 24, 0.90) 100%);"
  >
    <!-- Layered Translucent Media Cards Vector Illustration -->
    <div class="mx-auto mb-3.5 flex justify-center">
      <svg width="92" height="72" viewBox="0 0 92 72" fill="none" aria-hidden="true">
        <defs>
          <linearGradient id="svCardBack" x1="12" y1="8" x2="54" y2="56" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#39F5CF" stop-opacity="0.30" />
            <stop offset="100%" stop-color="#0D3B3A" stop-opacity="0.65" />
          </linearGradient>
          <linearGradient id="svCardMid" x1="42" y1="12" x2="84" y2="62" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#00D9C5" stop-opacity="0.34" />
            <stop offset="100%" stop-color="#0A2C34" stop-opacity="0.72" />
          </linearGradient>
          <linearGradient id="svCardFront" x1="25" y1="14" x2="67" y2="58" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#39F5CF" stop-opacity="0.58" />
            <stop offset="55%" stop-color="#00B88F" stop-opacity="0.46" />
            <stop offset="100%" stop-color="#0B3332" stop-opacity="0.86" />
          </linearGradient>
        </defs>
        <!-- Left tilted card -->
        <g transform="rotate(-14 34 38)">
          <rect
            x="16"
            y="14"
            width="36"
            height="42"
            rx="9"
            fill="url(#svCardBack)"
            stroke="#39F5CF"
            stroke-opacity="0.32"
            stroke-width="1.2"
          />
        </g>
        <!-- Right tilted card -->
        <g transform="rotate(14 58 38)">
          <rect
            x="40"
            y="14"
            width="36"
            height="42"
            rx="9"
            fill="url(#svCardMid)"
            stroke="#00D9C5"
            stroke-opacity="0.35"
            stroke-width="1.2"
          />
        </g>
        <!-- Center front glowing video card -->
        <rect
          x="26"
          y="15"
          width="40"
          height="42"
          rx="10"
          fill="url(#svCardFront)"
          stroke="#7DFCE1"
          stroke-opacity="0.58"
          stroke-width="1.35"
        />
        <!-- Play glyph optically centered -->
        <path
          d="M42.5 29.8C42.5 28.6 43.8 27.9 44.8 28.5L53.2 33.7C54.1 34.3 54.1 35.7 53.2 36.3L44.8 41.5C43.8 42.1 42.5 41.4 42.5 40.2V29.8Z"
          fill="#E9FFF9"
          fill-opacity="0.92"
        />
      </svg>
    </div>

    <p class="font-display text-[14px] leading-[1.32] font-semibold text-[var(--text-primary)]">
      {currentTip.title}
    </p>
    <p class="mt-1.5 text-[11.5px] leading-[1.45] text-[var(--text-secondary)]">
      {currentTip.sub}
    </p>

    <!-- Interactive 4-dot pagination -->
    <div class="mt-3.5 flex items-center justify-center gap-1.5" role="tablist" aria-label="Consejos de SnapVault">
      {#each tips as tip, i}
        <button
          type="button"
          role="tab"
          aria-selected={tipIndex === i}
          aria-label={tip.title}
          class="h-1.5 rounded-full transition-[width,background-color] duration-200 {tipIndex === i
            ? 'w-4 bg-[var(--accent)]'
            : 'w-1.5 bg-[var(--border-strong)] hover:bg-[var(--text-muted)]'}"
          onclick={() => (tipIndex = i)}
        ></button>
      {/each}
    </div>
  </div>
</aside>
