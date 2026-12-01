<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import Minus from '@lucide/svelte/icons/minus';
  import Square from '@lucide/svelte/icons/square';
  import Copy from '@lucide/svelte/icons/copy';
  import XIcon from '@lucide/svelte/icons/x';
  import PanelLeft from '@lucide/svelte/icons/panel-left';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import Download from '@lucide/svelte/icons/download';
  import BrandLogo from './BrandLogo.svelte';
  import { api } from '../lib/api';
  import type { Messages } from '../lib/i18n';

  interface Props {
    t: Messages;
    activeCount: number;
    activeSpeedText: string;
    onToggleSidebar: () => void;
    onToggleQuickSettings: () => void;
  }

  let { t, activeCount, activeSpeedText, onToggleSidebar, onToggleQuickSettings }: Props = $props();
  let isMaximized = $state(false);

  $effect(() => {
    if (!api.isTauri()) return;
    const win = getCurrentWindow();
    let unlistenResize: (() => void) | null = null;
    void win.isMaximized().then((m) => (isMaximized = m)).catch(() => {});
    void win
      .onResized(async () => {
        try {
          isMaximized = await win.isMaximized();
        } catch {
          // Ignore
        }
      })
      .then((fn) => (unlistenResize = fn))
      .catch(() => {});

    return () => {
      unlistenResize?.();
    };
  });

  async function minimizeWin() {
    if (!api.isTauri()) return;
    await getCurrentWindow().minimize();
  }

  async function toggleMaxWin() {
    if (!api.isTauri()) return;
    const win = getCurrentWindow();
    await win.toggleMaximize();
    isMaximized = await win.isMaximized();
  }

  async function closeWin() {
    if (!api.isTauri()) return;
    await getCurrentWindow().close();
  }
</script>

<header
  data-tauri-drag-region
  class="relative z-30 flex h-[46px] shrink-0 items-center justify-between border-b border-[var(--border-subtle)] bg-[var(--bg-titlebar)] px-3.5 backdrop-blur-md"
>
  <!-- Left: Responsive Sidebar trigger + Brand Mark -->
  <div class="flex items-center gap-2.5" data-tauri-drag-region>
    <button
      type="button"
      class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-[var(--text-secondary)] transition-[background-color,color] duration-150 hover:bg-white/6 hover:text-[var(--text-primary)] lg:hidden"
      title={t.toggleSidebar}
      aria-label={t.toggleSidebar}
      onclick={onToggleSidebar}
    >
      <PanelLeft size={16} strokeWidth={1.75} aria-hidden="true" />
    </button>

    <div class="flex items-center gap-2" data-tauri-drag-region>
      <BrandLogo size={22} uid="titlebar" />
      <span
        data-tauri-drag-region
        class="font-display text-[13.5px] font-semibold tracking-tight text-[var(--text-primary)]"
      >
        SnapVault
      </span>
    </div>

    {#if activeCount > 0}
      <span
        class="sv-readout ml-1.5 hidden items-center gap-1.5 rounded-full border border-[var(--border-active)] bg-[var(--accent-soft)] px-2.5 py-0.5 text-[11px] font-semibold text-[var(--accent-mint)] sm:inline-flex"
      >
        <Download size={11} strokeWidth={2.2} aria-hidden="true" />
        {activeCount} · {activeSpeedText}
      </span>
    {/if}
  </div>

  <!-- Right: Compact drawer trigger on medium viewports + Windows 11 Window Controls -->
  <div class="flex items-center gap-1">
    <button
      type="button"
      class="mr-1 inline-flex h-8 items-center gap-1.5 rounded-lg border border-[var(--border-subtle)] bg-[var(--surface-secondary)] px-2.5 text-xs font-medium text-[var(--text-secondary)] transition-[background-color,color,border-color] duration-150 hover:border-[var(--border-strong)] hover:text-[var(--text-primary)] xl:hidden"
      title={t.toggleQuickSettings}
      aria-label={t.toggleQuickSettings}
      onclick={onToggleQuickSettings}
    >
      <SlidersHorizontal size={14} strokeWidth={1.75} aria-hidden="true" />
      <span class="hidden sm:inline">{t.quickSettingsTitle}</span>
    </button>

    <div class="flex items-center">
      <button
        type="button"
        class="inline-flex h-9 w-11 items-center justify-center rounded-md text-[var(--text-secondary)] transition-[background-color,color] duration-150 hover:bg-white/8 hover:text-[var(--text-primary)]"
        title={t.winMinimize}
        aria-label={t.winMinimize}
        onclick={minimizeWin}
      >
        <Minus size={14} strokeWidth={1.75} aria-hidden="true" />
      </button>

      <button
        type="button"
        class="inline-flex h-9 w-11 items-center justify-center rounded-md text-[var(--text-secondary)] transition-[background-color,color] duration-150 hover:bg-white/8 hover:text-[var(--text-primary)]"
        title={t.winMaximize}
        aria-label={t.winMaximize}
        onclick={toggleMaxWin}
      >
        {#if isMaximized}
          <Copy size={12.5} strokeWidth={1.75} aria-hidden="true" />
        {:else}
          <Square size={12.5} strokeWidth={1.75} aria-hidden="true" />
        {/if}
      </button>

      <button
        type="button"
        class="inline-flex h-9 w-11 items-center justify-center rounded-md text-[var(--text-secondary)] transition-[background-color,color] duration-150 hover:bg-[#f87171]/20 hover:text-[#f87171]"
        title={t.winClose}
        aria-label={t.winClose}
        onclick={closeWin}
      >
        <XIcon size={15} strokeWidth={1.75} aria-hidden="true" />
      </button>
    </div>
  </div>
</header>
