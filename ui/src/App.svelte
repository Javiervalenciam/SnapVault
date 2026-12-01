<script lang="ts">
  import { readText } from '@tauri-apps/plugin-clipboard-manager';
  import Download from '@lucide/svelte/icons/download';
  import Film from '@lucide/svelte/icons/film';
  import AlertCircle from '@lucide/svelte/icons/alert-circle';
  import ShieldAlert from '@lucide/svelte/icons/shield-alert';
  import XIcon from '@lucide/svelte/icons/x';

  import AmbientBackground from './components/AmbientBackground.svelte';
  import TitleBar from './components/TitleBar.svelte';
  import Sidebar from './components/Sidebar.svelte';
  import LinkCapture from './components/LinkCapture.svelte';
  import PlatformChips from './components/PlatformChips.svelte';
  import DownloadQueue from './components/DownloadQueue.svelte';
  import RecentMediaGallery from './components/RecentMediaGallery.svelte';
  import MediaThumbnail from './components/MediaThumbnail.svelte';
  import QuickSettings from './components/QuickSettings.svelte';
  import AuthorFooter from './components/AuthorFooter.svelte';
  import ToastStack from './components/ToastStack.svelte';
  import type { MediaCardItem } from './components/MediaCard.svelte';

  import { api, resolveThumbnailSrc } from './lib/api';
  import {
    formatBytes,
    formatSpeed,
    pickPreferredConversion,
    pickPreferredVariantIndex,
    platformBadgeStyle,
    platformLabel,
    postKindLabel
  } from './lib/format';
  import { I18N } from './lib/i18n';
  import {
    jobToSavedEntry,
    loadQuickPrefs,
    loadSavedEntries,
    persistSavedEntries,
    saveQuickPrefs
  } from './lib/prefs';
  import type {
    AppSettings,
    DetectedRoute,
    DownloadJob,
    EngineStatus,
    MediaItem,
    NavTab,
    OutputConversion,
    QuickDownloadPrefs,
    SavedEntry,
    SnapErrorPayload,
    ToastMessage
  } from './lib/types';

  let activeTab = $state<NavTab>('home');
  let urlInput = $state('');
  let isDragging = $state(false);
  let isAnalyzing = $state(false);
  let detectedRoutes = $state<DetectedRoute[]>([]);
  let previewItems = $state<MediaItem[]>([]);
  let selectedVariantIdx = $state<Record<string, number>>({});
  let selectedGifConversion = $state<Record<string, OutputConversion>>({});
  let jobs = $state<DownloadJob[]>([]);
  let recentHistory = $state<DownloadJob[]>([]);
  let historyRefreshToken = $state(0);
  let engines = $state<EngineStatus[]>([]);
  let errorCard = $state<SnapErrorPayload | null>(null);
  let clipboardCandidate = $state<string | null>(null);
  let lastDismissedClip = $state('');

  let mobileSidebarOpen = $state(false);
  let mobileQuickSettingsOpen = $state(false);
  let quickPrefs = $state<QuickDownloadPrefs>(loadQuickPrefs());
  let savedEntries = $state<SavedEntry[]>(loadSavedEntries());
  let toasts = $state<ToastMessage[]>([]);
  let nextToastId = 1;

  let settings = $state<AppSettings>({
    download_dir: 'C:\\Usuarios\\Descargas\\SnapVault',
    filename_template: '{platform}_{author}_{date}_{title}_{id}',
    max_concurrent_downloads: 3,
    request_delay_ms: 600,
    clipboard_watcher_enabled: false,
    minimize_to_tray: true,
    start_with_windows: false,
    legal_notice_accepted: true,
    locale: 'es',
    theme_mode: 'dark',
    accent_theme: 'emerald-pulse',
    cookies: { source: 'none', has_encrypted_cookies_txt: false, updated_at: null }
  });

  const t = $derived(I18N[settings.locale]);
  const resolvedIsLight = $derived.by(() => {
    if (settings.theme_mode === 'light') return true;
    if (settings.theme_mode === 'dark') return false;
    return typeof window !== 'undefined' && !window.matchMedia('(prefers-color-scheme: dark)').matches;
  });

  const totalSpeedBps = $derived(
    jobs
      .filter((j) => j.status === 'downloading')
      .reduce((sum, j) => sum + (j.speed_bps || 0), 0)
  );
  const activeCount = $derived(
    jobs.filter(
      (j) =>
        j.status === 'downloading' ||
        j.status === 'queued' ||
        j.status === 'post_processing' ||
        j.status === 'paused'
    ).length
  );
  const enginesReadyCount = $derived(engines.filter((e) => e.installed).length);

  const savedIds = $derived(
    new Set(savedEntries.flatMap((e) => [e.id, e.source_url]))
  );

  const recentGalleryItems = $derived.by<MediaCardItem[]>(() => {
    const merged: MediaCardItem[] = [];
    const seen = new Set<string>();
    for (const j of recentHistory) {
      if (j.status === 'cancelled') continue;
      if (seen.has(j.id)) continue;
      seen.add(j.id);
      merged.push({
        id: j.id,
        title: j.title,
        source_url: j.source_url,
        platform: j.platform,
        post_kind: j.post_kind,
        format: j.format,
        conversion: j.conversion,
        thumbnail_path: j.thumbnail_path,
        total_bytes: j.total_bytes ?? (j.downloaded_bytes > 0 ? j.downloaded_bytes : null),
        final_path: j.final_path
      });
      if (merged.length >= 5) break;
    }
    return merged;
  });

  const duplicateCount = $derived.by(() => {
    const lines = urlInput
      .split(/\s+/)
      .map((l) => l.trim().replace(/[?#].*$/, '').replace(/\/+$/, '').toLowerCase())
      .filter(Boolean);
    return Math.max(0, lines.length - new Set(lines).size);
  });

  function pushToast(text: string, tone: ToastMessage['tone'] = 'info') {
    const id = nextToastId++;
    toasts = [...toasts.slice(-2), { id, text, tone }];
    setTimeout(() => {
      toasts = toasts.filter((x) => x.id !== id);
    }, 2600);
  }

  function syncThemeAttributes(s: AppSettings) {
    const root = document.documentElement;
    const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    const resolvedTheme =
      s.theme_mode === 'system' ? (prefersDark ? 'dark' : 'light') : s.theme_mode;
    root.setAttribute('data-theme', resolvedTheme);
    root.setAttribute('data-accent', s.accent_theme);
    root.setAttribute('lang', s.locale);
  }

  $effect(() => {
    syncThemeAttributes(settings);
  });

  async function refreshRecents() {
    recentHistory = await api.searchHistory('', null, 12, 0);
    historyRefreshToken += 1;
  }

  $effect(() => {
    let unlistenProgress: (() => void) | null = null;
    let unlistenExternal: (() => void) | null = null;

    (async () => {
      const [loadedSettings, activeJobs, historyList, engineList] = await Promise.all([
        api.getSettings(),
        api.listActiveDownloads(),
        api.searchHistory('', null, 12, 0),
        api.getEnginesStatus()
      ]);
      settings = loadedSettings;
      jobs = activeJobs;
      recentHistory = historyList;
      engines = engineList;

      unlistenProgress = await api.onProgress((snap) => {
        const idx = jobs.findIndex((j) => j.id === snap.job_id);
        if (idx >= 0) {
          const existing = jobs[idx]!;
          jobs[idx] = {
            ...existing,
            status: snap.status,
            downloaded_bytes: snap.downloaded_bytes,
            total_bytes: snap.total_bytes ?? existing.total_bytes,
            speed_bps: snap.speed_bps,
            eta_secs: snap.eta_secs,
            final_path: snap.final_path ?? existing.final_path,
            error_message: snap.error_message ?? existing.error_message
          };
          if (snap.status === 'completed') {
            void refreshRecents();
          }
        } else {
          void api.listActiveDownloads().then((fresh) => {
            jobs = fresh;
          });
          if (snap.status === 'completed') {
            void refreshRecents();
          }
        }
      });

      unlistenExternal = await api.onExternalLinks((links) => {
        urlInput = links;
        activeTab = 'home';
        void handleAnalyze();
      });
    })();

    const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
    const onSystemTheme = () => syncThemeAttributes(settings);
    mediaQuery.addEventListener('change', onSystemTheme);

    const onWindowFocus = async () => {
      if (!settings.clipboard_watcher_enabled || !api.isTauri()) return;
      try {
        const clip = await readText();
        if (!clip || clip === lastDismissedClip || clip === urlInput.trim()) return;
        const found = await api.detectSupportedUrls(clip);
        if (found.length > 0) {
          clipboardCandidate = found.map((r) => r.normalized_url).join('\n');
        }
      } catch {
        // Silent when clipboard has no text
      }
    };
    window.addEventListener('focus', onWindowFocus);

    return () => {
      unlistenProgress?.();
      unlistenExternal?.();
      mediaQuery.removeEventListener('change', onSystemTheme);
      window.removeEventListener('focus', onWindowFocus);
    };
  });

  function parseError(err: unknown): SnapErrorPayload {
    if (err && typeof err === 'object') {
      const obj = err as Record<string, unknown>;
      return {
        code: typeof obj.code === 'string' ? obj.code : 'error',
        message: typeof obj.message === 'string' ? obj.message : String(err),
        actionable_hint: typeof obj.actionable_hint === 'string' ? obj.actionable_hint : null
      };
    }
    return { code: 'error', message: String(err), actionable_hint: null };
  }

  async function onInputChanged(val: string) {
    urlInput = val;
    errorCard = null;
    if (val.trim().length > 8) {
      detectedRoutes = await api.detectSupportedUrls(val);
    } else {
      detectedRoutes = [];
    }
  }

  async function handlePasteClick() {
    if (api.isTauri()) {
      try {
        const clip = await readText();
        if (clip && clip.trim()) {
          await onInputChanged(clip.trim());
          return;
        }
      } catch {
        // Fallback below
      }
    } else if (navigator.clipboard?.readText) {
      try {
        const clip = await navigator.clipboard.readText();
        if (clip && clip.trim()) {
          await onInputChanged(clip.trim());
          return;
        }
      } catch {
        // Browser clipboard denied
      }
    }
  }

  async function handlePasteAndAnalyze() {
    await handlePasteClick();
    if (urlInput.trim()) {
      await handleAnalyze();
    }
  }

  async function handleAnalyze() {
    if (!urlInput.trim() || isAnalyzing) return;
    isAnalyzing = true;
    errorCard = null;
    try {
      const extracted = await api.analyzeUrls(urlInput);
      previewItems = extracted;
      const nextVar: Record<string, number> = {};
      const nextGif: Record<string, OutputConversion> = {};
      for (const item of extracted) {
        nextVar[item.id] = pickPreferredVariantIndex(item, quickPrefs);
        nextGif[item.id] = pickPreferredConversion(item, quickPrefs);
      }
      selectedVariantIdx = nextVar;
      selectedGifConversion = nextGif;
    } catch (err) {
      errorCard = parseError(err);
    } finally {
      isAnalyzing = false;
    }
  }

  async function handleEnqueuePreview() {
    if (previewItems.length === 0) {
      if (urlInput.trim()) await handleAnalyze();
      if (previewItems.length === 0) return;
    }
    errorCard = null;
    try {
      const payload = previewItems.map((item) => {
        const vIdx = selectedVariantIdx[item.id] ?? 0;
        const variant = item.variants[vIdx] ?? item.variants[0]!;
        const conv = item.is_x_gif ? (selectedGifConversion[item.id] ?? 'none') : 'none';
        return {
          source_url: item.source_url,
          direct_url: variant.direct_url,
          audio_url: variant.audio_url,
          http_headers: variant.http_headers,
          platform: item.platform,
          post_kind: item.post_kind,
          remote_id: item.remote_id,
          title: item.title,
          author: item.author,
          thumbnail_path: item.cached_thumbnail_path,
          format: variant.format,
          conversion: conv,
          item_index: item.total_items > 1 ? item.item_index : null,
          filesize_approx: variant.filesize_approx
        };
      });
      const created = await api.enqueueDownloads(payload);
      jobs = [...created, ...jobs];
      previewItems = [];
      urlInput = '';
      detectedRoutes = [];
    } catch (err) {
      errorCard = parseError(err);
    }
  }

  async function handlePauseAll() {
    const targets = jobs.filter((j) => j.status === 'downloading' || j.status === 'queued');
    await Promise.allSettled(targets.map((j) => api.pauseDownload(j.id)));
  }

  async function handleCancelAll() {
    const targets = jobs.filter((j) => j.status !== 'completed' && j.status !== 'cancelled');
    await Promise.allSettled(targets.map((j) => api.cancelDownload(j.id)));
  }

  function handleQuickPrefsChange(next: QuickDownloadPrefs) {
    quickPrefs = next;
    saveQuickPrefs(next);
    if (previewItems.length > 0) {
      const nextVar: Record<string, number> = {};
      const nextGif: Record<string, OutputConversion> = {};
      for (const item of previewItems) {
        nextVar[item.id] = pickPreferredVariantIndex(item, next);
        nextGif[item.id] = pickPreferredConversion(item, next);
      }
      selectedVariantIdx = nextVar;
      selectedGifConversion = nextGif;
    }
  }

  async function handleSettingsPatch(partial: Partial<AppSettings>) {
    try {
      const updated = await api.saveSettings({ ...settings, ...partial });
      settings = updated;
      pushToast(t.saveSaved, 'ok');
    } catch (err) {
      errorCard = parseError(err);
    }
  }

  async function handleCopyUrl(url: string) {
    await api.writeClipboardText(url);
    pushToast(t.linkCopied, 'ok');
  }

  async function handleRedownload(url: string) {
    activeTab = 'home';
    await onInputChanged(url);
    await handleAnalyze();
  }

  async function handleOpenFile(path: string) {
    try {
      await api.openDownloadedFile(path);
    } catch (err) {
      const parsed = parseError(err);
      pushToast(parsed.message ?? 'No se pudo abrir el archivo', 'err');
    }
  }

  function toggleSavedCard(item: MediaCardItem) {
    const exists = savedEntries.some((e) => e.id === item.id || e.source_url === item.source_url);
    if (exists) {
      savedEntries = savedEntries.filter((e) => e.id !== item.id && e.source_url !== item.source_url);
      persistSavedEntries(savedEntries);
      pushToast(t.removedFromSaved, 'info');
    } else {
      const nextEntry: SavedEntry = {
        id: item.id,
        source_url: item.source_url,
        platform: item.platform,
        post_kind: item.post_kind,
        title: item.title,
        author: item.platform,
        thumbnail_path: item.thumbnail_path,
        format: item.format,
        total_bytes: item.total_bytes,
        final_path: item.final_path,
        saved_at: new Date().toISOString()
      };
      savedEntries = [nextEntry, ...savedEntries];
      persistSavedEntries(savedEntries);
      pushToast(t.addedToSaved, 'ok');
    }
  }

  function toggleSavedJob(job: DownloadJob) {
    const exists = savedEntries.some((e) => e.id === job.id || e.source_url === job.source_url);
    if (exists) {
      savedEntries = savedEntries.filter((e) => e.id !== job.id && e.source_url !== job.source_url);
      persistSavedEntries(savedEntries);
      pushToast(t.removedFromSaved, 'info');
    } else {
      savedEntries = [jobToSavedEntry(job), ...savedEntries];
      persistSavedEntries(savedEntries);
      pushToast(t.addedToSaved, 'ok');
    }
  }

  function removeSavedById(id: string) {
    savedEntries = savedEntries.filter((e) => e.id !== id);
    persistSavedEntries(savedEntries);
    pushToast(t.removedFromSaved, 'info');
  }

  async function handleRemoveHistoryItem(id: string) {
    await api.deleteHistoryItem(id);
    recentHistory = recentHistory.filter((j) => j.id !== id);
    historyRefreshToken += 1;
    pushToast(t.removedFromHistory, 'info');
  }

  function handleDropLinks(e: DragEvent) {
    e.preventDefault();
    isDragging = false;
    const dropped = e.dataTransfer?.getData('text/uri-list') || e.dataTransfer?.getData('text/plain');
    if (dropped && dropped.trim()) {
      void onInputChanged(dropped.trim());
      void handleAnalyze();
    }
  }

  function handleGlobalKeydown(e: KeyboardEvent) {
    if (e.ctrlKey && e.key === ',') {
      e.preventDefault();
      activeTab = 'settings';
      return;
    }
    if (e.ctrlKey && e.key === 'Enter' && (activeTab === 'home' || activeTab === 'downloads')) {
      e.preventDefault();
      if (previewItems.length > 0) {
        void handleEnqueuePreview();
      } else {
        void handleAnalyze();
      }
      return;
    }
    const activeEl = document.activeElement;
    const inTextField =
      activeEl instanceof HTMLInputElement || activeEl instanceof HTMLTextAreaElement;
    if (e.ctrlKey && (e.key === 'v' || e.key === 'V') && !inTextField) {
      e.preventDefault();
      activeTab = 'home';
      void handlePasteAndAnalyze();
    }
  }

  async function acceptLegal() {
    settings = await api.acceptLegalNotice();
  }
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<div class="relative flex h-screen flex-col overflow-hidden">
  <!-- Multi-layer Organic Ambient Background -->
  <AmbientBackground isLight={resolvedIsLight} />

  <!-- Custom Windows 11 Integrated Title Bar -->
  <TitleBar
    {t}
    {activeCount}
    activeSpeedText={formatSpeed(totalSpeedBps)}
    onToggleSidebar={() => (mobileSidebarOpen = !mobileSidebarOpen)}
    onToggleQuickSettings={() => (mobileQuickSettingsOpen = !mobileQuickSettingsOpen)}
  />

  <!-- Main 3-Column Desktop Shell -->
  <div class="relative z-10 flex min-h-0 flex-1 overflow-hidden">
    <!-- Column 1: Left Navigation Sidebar -->
    <Sidebar
      {activeTab}
      {activeCount}
      savedCount={savedEntries.length}
      {t}
      locale={settings.locale}
      mobileOpen={mobileSidebarOpen}
      onSelectTab={(tab) => (activeTab = tab)}
      onCloseMobile={() => (mobileSidebarOpen = false)}
    />

    <!-- Column 2: Center Workspace -->
    <main class="sv-scroll relative z-10 min-w-0 flex-1 overflow-y-auto px-5 py-6 sm:px-7">
      <div class="mx-auto flex w-full max-w-[1020px] flex-col gap-5">
        {#if activeTab === 'home'}
          <!-- Hero Headline -->
          <header class="flex flex-col gap-1.5">
            <!-- unslop-anything-ignore tracked-caps-label -->
            <p class="text-[11px] font-semibold tracking-[0.16em] text-[var(--text-muted)] uppercase">
              {t.heroEyebrow}
            </p>
            <h1 class="font-display text-[28px] leading-[1.15] font-bold tracking-[-0.025em] text-[var(--text-primary)] sm:text-[32px]">
              {t.heroTitleLead}
              <span class="sv-hero-accent">{t.heroTitleAccent}</span>
            </h1>
            <p class="text-[14px] text-[var(--text-secondary)]">
              {t.heroSub}
            </p>
          </header>

          <!-- Centerpiece Glowing Link Capture Bar -->
          <LinkCapture
            value={urlInput}
            {isAnalyzing}
            {isDragging}
            {detectedRoutes}
            {duplicateCount}
            {clipboardCandidate}
            {t}
            locale={settings.locale}
            onInput={onInputChanged}
            onPasteClick={handlePasteClick}
            onAnalyze={handleAnalyze}
            onDropLinks={handleDropLinks}
            onDragChange={(d) => (isDragging = d)}
            onAcceptClipboard={() => {
              if (clipboardCandidate) {
                void onInputChanged(clipboardCandidate);
                clipboardCandidate = null;
                void handleAnalyze();
              }
            }}
            onDismissClipboard={() => {
              lastDismissedClip = clipboardCandidate ?? '';
              clipboardCandidate = null;
            }}
          />

          <!-- Supported Platforms Chips -->
          <PlatformChips {t} locale={settings.locale} />

          <!-- Actionable Error Banner -->
          {#if errorCard}
            <div
              role="alert"
              class="sv-card flex flex-wrap items-center justify-between gap-3 border-[var(--status-err)]/70 px-4 py-3"
            >
              <div class="flex items-start gap-2.5">
                <AlertCircle size={18} class="mt-0.5 shrink-0 text-[var(--status-err)]" aria-hidden="true" />
                <div class="text-xs">
                  <p class="font-semibold text-[var(--text-primary)]">{errorCard.message}</p>
                  {#if errorCard.actionable_hint}
                    <p class="mt-0.5 text-[var(--text-secondary)]">{errorCard.actionable_hint}</p>
                  {/if}
                </div>
              </div>
              <div class="flex items-center gap-2">
                {#if errorCard.code === 'auth_required' || errorCard.code === 'http_forbidden'}
                  <button
                    type="button"
                    class="sv-btn sv-btn-primary text-xs"
                    onclick={() => (activeTab = 'settings')}
                  >
                    {t.configureCookies}
                  </button>
                {:else if errorCard.code === 'sidecar_missing' || errorCard.code === 'sidecar_integrity_mismatch'}
                  <button
                    type="button"
                    class="sv-btn sv-btn-primary text-xs"
                    onclick={() => (activeTab = 'settings')}
                  >
                    {t.updateEnginesBtn}
                  </button>
                {/if}
                <button
                  type="button"
                  class="sv-icon-btn h-8 w-8"
                  aria-label={t.dismiss}
                  onclick={() => (errorCard = null)}
                >
                  <XIcon size={14} aria-hidden="true" />
                </button>
              </div>
            </div>
          {/if}

          <!-- Analyzed Media Preview Panel (appears on real extraction) -->
          {#if previewItems.length > 0}
            <section class="sv-panel flex flex-col gap-4 p-4 sm:p-5" aria-labelledby="preview-heading">
              <div class="flex flex-wrap items-center justify-between gap-2.5">
                <div class="flex items-center gap-2">
                  <Film size={17} strokeWidth={1.85} class="text-[var(--accent)]" aria-hidden="true" />
                  <h2 id="preview-heading" class="font-display text-[16px] font-semibold">
                    {t.previewTitle} ({previewItems.length})
                  </h2>
                </div>
                <div class="flex items-center gap-2">
                  <button
                    type="button"
                    class="sv-btn sv-btn-ghost min-h-[34px] text-xs"
                    onclick={() => (previewItems = [])}
                  >
                    {t.previewClear}
                  </button>
                  <button
                    type="button"
                    class="sv-btn sv-btn-primary min-h-[34px] text-xs"
                    onclick={handleEnqueuePreview}
                  >
                    <Download size={15} strokeWidth={2} aria-hidden="true" />
                    <span>{t.downloadAllBtn}</span>
                  </button>
                </div>
              </div>

              <ul class="grid gap-3.5 sm:grid-cols-2 lg:grid-cols-3" role="list">
                {#each previewItems as item (item.id)}
                  {@const thumb = resolveThumbnailSrc(item)}
                  {@const variant = item.variants[selectedVariantIdx[item.id] ?? 0] ?? item.variants[0]}
                  <li class="sv-card-elevated flex min-w-0 flex-col overflow-hidden p-2.5">
                    <MediaThumbnail
                      src={thumb}
                      alt={item.title}
                      format={variant?.format ?? 'mp4'}
                      postKind={item.post_kind}
                      durationSecs={item.duration_secs}
                      size="card"
                    />
                    <div class="mt-2.5 flex min-w-0 flex-1 flex-col gap-1.5">
                      <p class="line-clamp-2 text-[13px] leading-snug font-semibold text-[var(--text-primary)]">
                        {item.title}
                      </p>
                      <p class="sv-readout truncate text-[11px] text-[var(--text-muted)]">
                        @{item.author} · {platformLabel(item.platform)} · {postKindLabel(item.post_kind, settings.locale === 'es')}
                      </p>

                      <div class="mt-auto flex flex-wrap gap-1.5 pt-1">
                        <select
                          aria-label={t.qualityLabel}
                          class="sv-input h-[32px] max-w-full flex-1 px-2 text-[11.5px]"
                          value={selectedVariantIdx[item.id] ?? 0}
                          onchange={(e) =>
                            (selectedVariantIdx[item.id] = Number(e.currentTarget.value))}
                        >
                          {#each item.variants as v, idx}
                            <option value={idx}>
                              {v.label}{v.filesize_approx ? ` (${formatBytes(v.filesize_approx)})` : ''}
                            </option>
                          {/each}
                        </select>

                        {#if item.is_x_gif}
                          <select
                            aria-label={t.xGifLabel}
                            class="sv-input h-[32px] px-2 text-[11.5px]"
                            value={selectedGifConversion[item.id] ?? 'none'}
                            onchange={(e) =>
                              (selectedGifConversion[item.id] = e.currentTarget.value as OutputConversion)}
                          >
                            <option value="none">MP4 original</option>
                            <option value="animated_gif">GIF animado</option>
                            <option value="animated_webp">WebP animado</option>
                          </select>
                        {/if}
                      </div>
                    </div>
                  </li>
                {/each}
              </ul>
            </section>
          {/if}

          <!-- Active Downloads Section -->
          <DownloadQueue
            {jobs}
            {t}
            locale={settings.locale}
            onPause={(id) => void api.pauseDownload(id)}
            onResume={(id) => void api.resumeDownload(id)}
            onCancel={(id) => void api.cancelDownload(id)}
            onPauseAll={handlePauseAll}
            onCancelAll={handleCancelAll}
            onOpenFolder={(p) => void api.revealInFolder(p)}
          />

          <!-- Recent Media Gallery -->
          <RecentMediaGallery
            items={recentGalleryItems}
            {savedIds}
            {t}
            onViewHistory={() => (activeTab = 'history')}
            onOpenFile={handleOpenFile}
            onShowFolder={(p) => void api.revealInFolder(p)}
            onCopyUrl={handleCopyUrl}
            onRedownload={handleRedownload}
            onToggleSave={toggleSavedCard}
            onRemoveHistory={handleRemoveHistoryItem}
          />
        {:else if activeTab === 'downloads'}
          <div class="flex flex-col gap-5 pb-4">
            <div>
              <h2 class="font-display text-[22px] font-bold text-[var(--text-primary)]">{t.navDownloads}</h2>
              <p class="mt-0.5 text-[13px] text-[var(--text-secondary)]">
                {activeCount} {settings.locale === 'es' ? 'en curso' : 'active'} · {formatSpeed(totalSpeedBps)}
              </p>
            </div>

            <LinkCapture
              value={urlInput}
              {isAnalyzing}
              {isDragging}
              {detectedRoutes}
              {duplicateCount}
              {clipboardCandidate}
              {t}
              locale={settings.locale}
              onInput={onInputChanged}
              onPasteClick={handlePasteClick}
              onAnalyze={handleAnalyze}
              onDropLinks={handleDropLinks}
              onDragChange={(d) => (isDragging = d)}
              onAcceptClipboard={() => {
                if (clipboardCandidate) {
                  void onInputChanged(clipboardCandidate);
                  clipboardCandidate = null;
                  void handleAnalyze();
                }
              }}
              onDismissClipboard={() => {
                lastDismissedClip = clipboardCandidate ?? '';
                clipboardCandidate = null;
              }}
            />

            <DownloadQueue
              {jobs}
              {t}
              locale={settings.locale}
              onPause={(id) => void api.pauseDownload(id)}
              onResume={(id) => void api.resumeDownload(id)}
              onCancel={(id) => void api.cancelDownload(id)}
              onPauseAll={handlePauseAll}
              onCancelAll={handleCancelAll}
              onOpenFolder={(p) => void api.revealInFolder(p)}
            />
          </div>
        {:else if activeTab === 'history'}
          {#await import('./components/HistoryView.svelte') then { default: HistoryView }}
            <HistoryView
              {t}
              locale={settings.locale}
              {savedIds}
              refreshToken={historyRefreshToken}
              onOpenFile={handleOpenFile}
              onShowFolder={(p) => void api.revealInFolder(p)}
              onCopyUrl={handleCopyUrl}
              onRedownload={handleRedownload}
              onToggleSaveJob={toggleSavedJob}
              onHistoryMutated={() => void refreshRecents()}
            />
          {/await}
        {:else if activeTab === 'saved'}
          {#await import('./components/SavedView.svelte') then { default: SavedView }}
            <SavedView
              entries={savedEntries}
              {t}
              onOpenFile={handleOpenFile}
              onShowFolder={(p) => void api.revealInFolder(p)}
              onCopyUrl={handleCopyUrl}
              onRedownload={handleRedownload}
              onRemoveSaved={removeSavedById}
            />
          {/await}
        {:else}
          {#await import('./components/SettingsView.svelte') then { default: SettingsView }}
            <SettingsView
              {settings}
              {engines}
              {t}
              onSettingsChange={async (next) => {
                settings = next;
              }}
              onEnginesChange={(next) => {
                engines = next;
              }}
            />
          {/await}
        {/if}
      </div>
    </main>

    <!-- Column 3: Independent Right Quick Settings Panel (Responsive Drawer on < xl) -->
    {#if activeTab !== 'settings'}
      <QuickSettings
        {settings}
        {quickPrefs}
        {t}
        locale={settings.locale}
        drawerOpen={mobileQuickSettingsOpen}
        onCloseDrawer={() => (mobileQuickSettingsOpen = false)}
        onQuickPrefsChange={handleQuickPrefsChange}
        onSettingsPatch={handleSettingsPatch}
      />
    {/if}
  </div>

  <!-- Integrated Author Footer (Javier Andrés Valencia Moreno) -->
  <AuthorFooter {enginesReadyCount} enginesTotalCount={engines.length} />

  <!-- Discrete Non-blocking Toast Notifications -->
  <ToastStack {toasts} />

  <!-- Mandatory First-Run Responsible Use Notice Modal -->
  {#if !settings.legal_notice_accepted}
    <div
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      aria-labelledby="legal-modal-title"
    >
      <div class="sv-panel max-w-lg bg-[#0a1b22] p-6">
        <div class="flex items-center gap-2.5">
          <ShieldAlert size={22} class="text-[var(--accent)]" aria-hidden="true" />
          <h2 id="legal-modal-title" class="font-display text-lg font-bold">{t.legalTitle}</h2>
        </div>
        <p class="mt-3 text-sm leading-relaxed text-[var(--text-secondary)]">
          {t.legalBody}
        </p>
        <div class="mt-5 flex justify-end">
          <button type="button" class="sv-btn sv-btn-primary text-sm" onclick={acceptLegal}>
            {t.legalAccept}
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>
