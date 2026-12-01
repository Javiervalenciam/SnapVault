<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import Settings from '@lucide/svelte/icons/settings';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Layers from '@lucide/svelte/icons/layers';
  import XIcon from '@lucide/svelte/icons/x';
  import SelectInput, { type SelectOption } from './SelectInput.svelte';
  import ToggleSwitch from './ToggleSwitch.svelte';
  import { api } from '../lib/api';
  import type { Messages } from '../lib/i18n';
  import type {
    AppSettings,
    Locale,
    PreferredFormatPreset,
    QuickDownloadPrefs,
    VideoQualityPreset
  } from '../lib/types';

  interface Props {
    settings: AppSettings;
    quickPrefs: QuickDownloadPrefs;
    t: Messages;
    locale: Locale;
    drawerOpen: boolean;
    onCloseDrawer: () => void;
    onQuickPrefsChange: (next: QuickDownloadPrefs) => void;
    onSettingsPatch: (partial: Partial<AppSettings>) => Promise<void>;
  }

  let {
    settings,
    quickPrefs,
    t,
    locale,
    drawerOpen,
    onCloseDrawer,
    onQuickPrefsChange,
    onSettingsPatch
  }: Props = $props();

  const qualityOptions = $derived<SelectOption[]>(
    locale === 'es'
      ? [
          { value: 'max', label: 'Máxima calidad (hasta 4K)' },
          { value: '2160p', label: '4K Ultra HD (2160p)' },
          { value: '1080p', label: 'Full HD (1080p)' },
          { value: '720p', label: 'HD (720p)' },
          { value: '480p', label: 'SD (480p)' }
        ]
      : [
          { value: 'max', label: 'Maximum quality (up to 4K)' },
          { value: '2160p', label: '4K Ultra HD (2160p)' },
          { value: '1080p', label: 'Full HD (1080p)' },
          { value: '720p', label: 'HD (720p)' },
          { value: '480p', label: 'SD (480p)' }
        ]
  );

  const formatOptions = $derived<SelectOption[]>(
    locale === 'es'
      ? [
          { value: 'mp4', label: 'MP4 (video)' },
          { value: 'webm', label: 'WebM (video)' },
          { value: 'gif', label: 'GIF animado (para GIFs de X)' },
          { value: 'webp', label: 'WebP animado' },
          { value: 'original', label: 'Formato original' }
        ]
      : [
          { value: 'mp4', label: 'MP4 (video)' },
          { value: 'webm', label: 'WebM (video)' },
          { value: 'gif', label: 'Animated GIF (for X GIFs)' },
          { value: 'webp', label: 'Animated WebP' },
          { value: 'original', label: 'Original format' }
        ]
  );

  const concurrencyOptions: SelectOption[] = Array.from({ length: 8 }, (_, i) => ({
    value: String(i + 1),
    label: String(i + 1)
  }));

  function handleQualityChange(val: string) {
    const quality = val as VideoQualityPreset;
    onQuickPrefsChange({
      ...quickPrefs,
      quality,
      maxQualityEnabled: quality === 'max'
    });
  }

  function handleMaxToggle(enabled: boolean) {
    onQuickPrefsChange({
      ...quickPrefs,
      maxQualityEnabled: enabled,
      quality: enabled ? 'max' : quickPrefs.quality === 'max' ? '1080p' : quickPrefs.quality
    });
  }

  function handleFormatChange(val: string) {
    onQuickPrefsChange({
      ...quickPrefs,
      format: val as PreferredFormatPreset
    });
  }

  async function pickDownloadDir() {
    if (!api.isTauri()) return;
    const selected = await open({
      directory: true,
      multiple: false,
      defaultPath: settings.download_dir
    });
    if (typeof selected === 'string' && selected.trim()) {
      await onSettingsPatch({ download_dir: selected });
    }
  }
</script>

{#if drawerOpen}
  <button
    type="button"
    class="fixed inset-0 z-30 bg-black/60 backdrop-blur-[2px] xl:hidden"
    aria-label="Cerrar panel de ajustes rápidos"
    onclick={onCloseDrawer}
  ></button>
{/if}

<aside
  aria-label={t.quickSettingsTitle}
  class="fixed top-[46px] right-0 bottom-0 z-40 w-[332px] max-w-[90vw] p-4 transition-transform duration-200 ease-out xl:static xl:z-10 xl:w-[clamp(306px,22.5vw,366px)] xl:shrink-0 xl:translate-x-0 xl:py-6 xl:pr-6 xl:pl-2 {drawerOpen
    ? 'translate-x-0'
    : 'translate-x-full'}"
>
  <div class="sv-panel flex flex-col gap-5 p-5">
    <!-- Header -->
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2.5">
        <Settings size={17} strokeWidth={1.85} class="text-[var(--text-secondary)]" aria-hidden="true" />
        <h2 class="font-display text-[15.5px] font-semibold text-[var(--text-primary)]">
          {t.quickSettingsTitle}
        </h2>
      </div>

      <button
        type="button"
        class="inline-flex h-7 w-7 items-center justify-center rounded-lg text-[var(--text-muted)] hover:bg-white/8 hover:text-[var(--text-primary)] xl:hidden"
        aria-label="Cerrar"
        onclick={onCloseDrawer}
      >
        <XIcon size={15} aria-hidden="true" />
      </button>
    </div>

    <!-- 1. Video Quality -->
    <div class="flex flex-col gap-2">
      <label for="qs-quality" class="text-[12.5px] text-[var(--text-secondary)]">
        <span class="font-medium text-[var(--text-primary)]/90">{t.videoQualityLabel}</span>
        <span class="ml-1 text-[var(--text-muted)]">{t.videoQualityHint}</span>
      </label>
      <SelectInput
        id="qs-quality"
        label={t.videoQualityLabel}
        value={quickPrefs.quality}
        options={qualityOptions}
        leadingIcon="hd"
        onChange={handleQualityChange}
      />
    </div>

    <!-- 2. Preferred Format -->
    <div class="flex flex-col gap-2">
      <label for="qs-format" class="text-[12.5px] font-medium text-[var(--text-primary)]/90">
        {t.preferredFormatLabel}
      </label>
      <SelectInput
        id="qs-format"
        label={t.preferredFormatLabel}
        value={quickPrefs.format}
        options={formatOptions}
        leadingIcon="video"
        onChange={handleFormatChange}
      />
    </div>

    <!-- 3. Download Location -->
    <div class="flex flex-col gap-2">
      <span class="text-[12.5px] font-medium text-[var(--text-primary)]/90">
        {t.downloadLocationLabel}
      </span>
      <div class="flex items-center gap-2">
        <div
          class="sv-input sv-readout flex h-[42px] min-w-0 flex-1 items-center px-3 text-[12px] text-[var(--text-secondary)]"
          title={settings.download_dir}
        >
          <span class="truncate">{settings.download_dir || '—'}</span>
        </div>
        <button
          type="button"
          class="sv-icon-btn h-[42px] w-[42px] shrink-0 rounded-[11px]"
          title={t.chooseFolder}
          aria-label={t.chooseFolder}
          onclick={pickDownloadDir}
        >
          <FolderOpen size={17} strokeWidth={1.75} aria-hidden="true" />
        </button>
      </div>
    </div>

    <div class="border-t border-[var(--border-subtle)]"></div>

    <!-- 4. Download in Maximum Quality Toggle -->
    <div class="flex items-center justify-between gap-3">
      <div class="flex min-w-0 items-center gap-2.5">
        <span
          class="inline-flex h-[18px] shrink-0 items-center justify-center rounded-[4px] border border-[var(--border-strong)] bg-[var(--surface-elevated)] px-1 text-[9px] font-bold tracking-tight text-[var(--text-secondary)]"
          aria-hidden="true"
        >
          HD
        </span>
        <span class="text-[13px] font-medium text-[var(--text-primary)]">
          {t.maxQualityToggle}
        </span>
      </div>
      <ToggleSwitch
        checked={quickPrefs.maxQualityEnabled}
        label={t.maxQualityToggle}
        onChange={handleMaxToggle}
      />
    </div>

    <!-- 5. Concurrent Downloads -->
    <div class="flex items-center justify-between gap-3">
      <div class="flex min-w-0 items-center gap-2.5">
        <Layers size={16} strokeWidth={1.75} class="shrink-0 text-[var(--text-secondary)]" aria-hidden="true" />
        <label for="qs-concurrency" class="text-[13px] font-medium text-[var(--text-primary)]">
          {t.concurrentLabel}
        </label>
      </div>
      <SelectInput
        id="qs-concurrency"
        label={t.concurrentLabel}
        value={String(settings.max_concurrent_downloads)}
        options={concurrencyOptions}
        compact
        onChange={(val) => void onSettingsPatch({ max_concurrent_downloads: Number(val) })}
      />
    </div>
  </div>
</aside>
