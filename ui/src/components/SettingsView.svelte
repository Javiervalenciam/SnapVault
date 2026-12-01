<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import KeyRound from '@lucide/svelte/icons/key-round';
  import Palette from '@lucide/svelte/icons/palette';
  import Cpu from '@lucide/svelte/icons/cpu';
  import Check from '@lucide/svelte/icons/check';
  import ToggleSwitch from './ToggleSwitch.svelte';
  import { api } from '../lib/api';
  import type { Messages } from '../lib/i18n';
  import type { AccentTheme, AppSettings, EngineStatus } from '../lib/types';

  interface Props {
    settings: AppSettings;
    engines: EngineStatus[];
    t: Messages;
    onSettingsChange: (next: AppSettings) => Promise<void>;
    onEnginesChange: (next: EngineStatus[]) => void;
  }

  let { settings, engines, t, onSettingsChange, onEnginesChange }: Props = $props();

  let updatingEngines = $state(false);
  let statusBanner = $state<string | null>(null);

  const palettes: { id: AccentTheme; name: string; swatch: string }[] = [
    { id: 'emerald-pulse', name: 'Emerald Pulse', swatch: 'linear-gradient(135deg,#39f5cf,#00e5a8,#008c82)' },
    { id: 'obsidian-cyan', name: 'Obsidian Cyan', swatch: 'linear-gradient(135deg,#22d3ee,#0284c7)' },
    { id: 'sunset-coral', name: 'Sunset Coral', swatch: 'linear-gradient(135deg,#fb7185,#f59e0b)' },
    /* unslop-anything-ignore slop-gradient */
    { id: 'cyber-indigo', name: 'Cyber Indigo', swatch: 'linear-gradient(135deg,#818cf8,#22d3ee)' }
  ];

  async function patch(partial: Partial<AppSettings>) {
    const updated = await api.saveSettings({ ...settings, ...partial });
    await onSettingsChange(updated);
    statusBanner = t.saveSaved;
    setTimeout(() => {
      statusBanner = null;
    }, 1800);
  }

  async function pickDownloadDir() {
    if (!api.isTauri()) return;
    const selected = await open({ directory: true, multiple: false, defaultPath: settings.download_dir });
    if (typeof selected === 'string' && selected.trim()) {
      await patch({ download_dir: selected });
    }
  }

  async function importCookiesTxt() {
    if (!api.isTauri()) return;
    const file = await open({
      multiple: false,
      filters: [{ name: 'Netscape Cookies', extensions: ['txt'] }]
    });
    if (typeof file === 'string' && file.trim()) {
      const next = await api.importCookiesFile(file);
      await onSettingsChange(next);
    }
  }

  async function clearCookiesVault() {
    const next = await api.clearStoredCookies();
    await onSettingsChange(next);
  }

  async function handleUpdateEngines() {
    updatingEngines = true;
    statusBanner = null;
    try {
      const next = await api.updateAllEngines();
      onEnginesChange(next);
      statusBanner = 'Motores verificados con SHA-256 correctamente.';
    } catch (err) {
      statusBanner = err instanceof Error ? err.message : String(err);
    } finally {
      updatingEngines = false;
    }
  }
</script>

<div class="flex flex-col gap-5 pb-8">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <h2 class="font-display text-[22px] font-bold text-[var(--text-primary)]">{t.settingsTitle}</h2>
    {#if statusBanner}
      <span
        role="status"
        class="inline-flex items-center gap-1.5 rounded-full border border-[var(--border-active)] bg-[var(--accent-soft)] px-3 py-1 text-xs font-medium text-[var(--accent-mint)]"
      >
        <Check size={14} strokeWidth={2.2} aria-hidden="true" />
        {statusBanner}
      </span>
    {/if}
  </div>

  <!-- 1. Appearance -->
  <section class="sv-panel flex flex-col gap-4 p-5" aria-labelledby="sec-appearance">
    <div class="flex items-center gap-2.5">
      <Palette size={18} strokeWidth={1.8} class="text-[var(--accent)]" aria-hidden="true" />
      <h3 id="sec-appearance" class="font-display text-[16px] font-semibold">{t.secAppearance}</h3>
    </div>

    <div>
      <span class="block text-xs font-medium text-[var(--text-secondary)]">{t.paletteLabel}</span>
      <div class="mt-2 grid grid-cols-2 gap-2.5 sm:grid-cols-4">
        {#each palettes as pal}
          <button
            type="button"
            class="sv-btn justify-start gap-2.5 px-3 py-2 text-xs {settings.accent_theme === pal.id
              ? 'border-[var(--accent)] bg-[var(--accent-soft)] text-[var(--accent-mint)]'
              : 'sv-btn-ghost'}"
            onclick={() => patch({ accent_theme: pal.id })}
          >
            <span class="h-4 w-4 shrink-0 rounded-full" style="background: {pal.swatch};"></span>
            <span class="truncate">{pal.name}</span>
          </button>
        {/each}
      </div>
    </div>

    <div class="grid gap-4 sm:grid-cols-2">
      <label class="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
        <span>{t.themeLabel}</span>
        <select
          class="sv-input h-[40px] px-3 text-sm"
          value={settings.theme_mode}
          onchange={(e) => patch({ theme_mode: e.currentTarget.value as AppSettings['theme_mode'] })}
        >
          <option value="dark">{t.themeDark}</option>
          <option value="system">{t.themeSystem}</option>
          <option value="light">{t.themeLight}</option>
        </select>
      </label>

      <label class="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
        <span>{t.langLabel}</span>
        <select
          class="sv-input h-[40px] px-3 text-sm"
          value={settings.locale}
          onchange={(e) => patch({ locale: e.currentTarget.value as AppSettings['locale'] })}
        >
          <option value="es">Español (España / Latinoamérica)</option>
          <option value="en">English</option>
        </select>
      </label>
    </div>
  </section>

  <!-- 2. Downloads & Queue -->
  <section class="sv-panel flex flex-col gap-4 p-5" aria-labelledby="sec-downloads">
    <div class="flex items-center gap-2.5">
      <FolderOpen size={18} strokeWidth={1.8} class="text-[var(--accent)]" aria-hidden="true" />
      <h3 id="sec-downloads" class="font-display text-[16px] font-semibold">{t.secDownloads}</h3>
    </div>

    <div class="flex flex-col gap-1.5">
      <span class="text-xs text-[var(--text-secondary)]">{t.folderLabel}</span>
      <div class="flex gap-2">
        <input
          type="text"
          readonly
          value={settings.download_dir}
          aria-label={t.folderLabel}
          class="sv-input sv-readout h-[40px] flex-1 px-3 text-xs"
        />
        <button type="button" class="sv-btn sv-btn-ghost text-xs" onclick={pickDownloadDir}>
          {t.chooseFolder}
        </button>
      </div>
    </div>

    <label class="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
      <span>{t.templateLabel}</span>
      <input
        type="text"
        value={settings.filename_template}
        onchange={(e) => patch({ filename_template: e.currentTarget.value })}
        class="sv-input sv-readout h-[40px] px-3 text-xs"
      />
      <span class="sv-readout text-[11px] text-[var(--text-muted)]">
        Tokens: {'{platform}'} {'{author}'} {'{date}'} {'{title}'} {'{id}'}
      </span>
    </label>

    <div class="grid gap-4 sm:grid-cols-2">
      <label class="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
        <span class="flex justify-between">
          <span>{t.concurrencyLabel}</span>
          <strong class="sv-readout text-[var(--text-primary)]">{settings.max_concurrent_downloads}</strong>
        </span>
        <input
          type="range"
          min="1"
          max="8"
          step="1"
          value={settings.max_concurrent_downloads}
          onchange={(e) => patch({ max_concurrent_downloads: Number(e.currentTarget.value) })}
          class="accent-[var(--accent)]"
        />
      </label>

      <label class="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
        <span>{t.delayLabel}</span>
        <input
          type="number"
          min="0"
          max="10000"
          step="100"
          value={settings.request_delay_ms}
          onchange={(e) => patch({ request_delay_ms: Number(e.currentTarget.value) })}
          class="sv-input sv-readout h-[40px] px-3 text-sm"
        />
      </label>
    </div>

    <div class="flex flex-col gap-3 border-t border-[var(--border-subtle)] pt-3 text-[13px]">
      <div class="flex items-center justify-between gap-3">
        <span class="text-[var(--text-primary)]">{t.clipboardToggle}</span>
        <ToggleSwitch
          checked={settings.clipboard_watcher_enabled}
          label={t.clipboardToggle}
          onChange={(v) => void patch({ clipboard_watcher_enabled: v })}
        />
      </div>
      <div class="flex items-center justify-between gap-3">
        <span class="text-[var(--text-primary)]">{t.trayToggle}</span>
        <ToggleSwitch
          checked={settings.minimize_to_tray}
          label={t.trayToggle}
          onChange={(v) => void patch({ minimize_to_tray: v })}
        />
      </div>
      <div class="flex items-center justify-between gap-3">
        <span class="text-[var(--text-primary)]">{t.autostartToggle}</span>
        <ToggleSwitch
          checked={settings.start_with_windows}
          label={t.autostartToggle}
          onChange={(v) => void patch({ start_with_windows: v })}
        />
      </div>
    </div>
  </section>

  <!-- 3. Cookies & DPAPI Vault -->
  <section id="cookies-vault" class="sv-panel flex flex-col gap-4 p-5" aria-labelledby="sec-cookies">
    <div class="flex items-center gap-2.5">
      <KeyRound size={18} strokeWidth={1.8} class="text-[var(--accent)]" aria-hidden="true" />
      <h3 id="sec-cookies" class="font-display text-[16px] font-semibold">{t.secCookies}</h3>
    </div>

    <label class="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
      <span>{t.cookieSourceLabel}</span>
      <select
        class="sv-input h-[40px] px-3 text-sm"
        value={settings.cookies.source}
        onchange={(e) =>
          patch({
            cookies: {
              ...settings.cookies,
              source: e.currentTarget.value as AppSettings['cookies']['source']
            }
          })}
      >
        <option value="none">{t.cookieNone}</option>
        <option value="edge">{t.cookieEdge}</option>
        <option value="chrome">{t.cookieChrome}</option>
        <option value="firefox">{t.cookieFirefox}</option>
        <option value="cookies_file">{t.cookieFile}</option>
      </select>
    </label>

    <div class="flex flex-wrap items-center gap-2.5">
      <button type="button" class="sv-btn sv-btn-ghost text-xs" onclick={importCookiesTxt}>
        {t.importCookiesBtn}
      </button>
      {#if settings.cookies.has_encrypted_cookies_txt}
        <button
          type="button"
          class="sv-btn sv-btn-ghost text-xs text-[var(--status-err)]"
          onclick={clearCookiesVault}
        >
          {t.clearCookiesBtn}
        </button>
        <span class="text-xs font-medium text-[var(--status-ok)]">Cifrado con Windows DPAPI activo</span>
      {/if}
    </div>
  </section>

  <!-- 4. Media Sidecars (SHA-256) -->
  <section class="sv-panel flex flex-col gap-4 p-5" aria-labelledby="sec-engines">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex items-center gap-2.5">
        <Cpu size={18} strokeWidth={1.8} class="text-[var(--accent)]" aria-hidden="true" />
        <h3 id="sec-engines" class="font-display text-[16px] font-semibold">{t.secEngines}</h3>
      </div>
      <button
        type="button"
        class="sv-btn sv-btn-primary text-xs"
        disabled={updatingEngines}
        onclick={handleUpdateEngines}
      >
        <RefreshCw size={14} class={updatingEngines ? 'animate-spin' : ''} aria-hidden="true" />
        <span>{updatingEngines ? t.updatingEngines : t.updateEnginesBtn}</span>
      </button>
    </div>

    <div class="grid gap-3 sm:grid-cols-3">
      {#each engines as eng}
        <div class="rounded-[12px] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] p-3.5">
          <div class="flex items-center justify-between gap-2">
            <strong class="sv-readout text-xs text-[var(--text-primary)]">
              {eng.kind.replace('_', '-')}.exe
            </strong>
            <span
              class="rounded-full px-2 py-0.5 text-[10.5px] font-semibold {eng.installed
                ? 'bg-[#22c55e]/15 text-[var(--status-ok)]'
                : 'bg-[#f5b942]/15 text-[var(--status-warn)]'}"
            >
              {eng.installed ? eng.version ?? 'OK' : 'Pendiente'}
            </span>
          </div>
          <p class="mt-1 text-[11px] text-[var(--text-muted)]">{eng.license}</p>
          {#if eng.sha256}
            <p class="sv-readout mt-1 truncate text-[10px] text-[var(--text-secondary)]" title={eng.sha256}>
              SHA-256: {eng.sha256.slice(0, 16)}…
            </p>
          {/if}
        </div>
      {/each}
    </div>
  </section>

  <!-- 5. About & Licenses -->
  <section class="sv-panel flex flex-col gap-2 p-5 text-xs text-[var(--text-secondary)]" aria-labelledby="sec-licenses">
    <div class="flex items-center gap-2.5 text-[var(--text-primary)]">
      <ShieldCheck size={18} strokeWidth={1.8} class="text-[var(--accent)]" aria-hidden="true" />
      <h3 id="sec-licenses" class="font-display text-[16px] font-semibold">{t.secLicenses}</h3>
    </div>
    <p class="leading-relaxed">
      <strong>SnapVault v0.1.0</strong> (MIT License) · Cero telemetría · Cero publicidad. Los motores auxiliares se distribuyen y ejecutan como procesos independientes aislados conforme a sus licencias oficiales:
      <code>yt-dlp</code> (The Unlicense), <code>gallery-dl</code> (GPL-2.0) y <code>FFmpeg</code> (LGPL-2.1+ / GPL).
    </p>
  </section>
</div>
