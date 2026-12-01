<script lang="ts">
  import Link2 from '@lucide/svelte/icons/link-2';
  import ClipboardPaste from '@lucide/svelte/icons/clipboard-paste';
  // unslop-anything-ignore sparkle-icon
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import Loader2 from '@lucide/svelte/icons/loader-2';
  import { platformBadgeStyle, platformLabel, postKindLabel } from '../lib/format';
  import type { Messages } from '../lib/i18n';
  import type { DetectedRoute, Locale } from '../lib/types';

  interface Props {
    value: string;
    isAnalyzing: boolean;
    isDragging: boolean;
    detectedRoutes: DetectedRoute[];
    duplicateCount: number;
    clipboardCandidate: string | null;
    t: Messages;
    locale: Locale;
    onInput: (val: string) => void;
    onPasteClick: () => void;
    onAnalyze: () => void;
    onDropLinks: (e: DragEvent) => void;
    onDragChange: (dragging: boolean) => void;
    onAcceptClipboard: () => void;
    onDismissClipboard: () => void;
  }

  let {
    value,
    isAnalyzing,
    isDragging,
    detectedRoutes,
    duplicateCount,
    clipboardCandidate,
    t,
    locale,
    onInput,
    onPasteClick,
    onAnalyze,
    onDropLinks,
    onDragChange,
    onAcceptClipboard,
    onDismissClipboard
  }: Props = $props();

  let textareaEl = $state<HTMLTextAreaElement | null>(null);

  const lineCount = $derived(
    Math.min(5, Math.max(1, value.split('\n').length))
  );

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey && !e.ctrlKey && value.trim() && !value.includes('\n')) {
      e.preventDefault();
      onAnalyze();
    }
  }
</script>

<div class="flex flex-col gap-2.5">
  <!-- Non-intrusive Clipboard Banner -->
  {#if clipboardCandidate}
    <div
      role="status"
      class="sv-card flex flex-wrap items-center justify-between gap-2.5 border-[var(--border-active)] px-3.5 py-2 text-xs"
    >
      <div class="min-w-0 flex-1 truncate">
        <span class="font-medium text-[var(--text-primary)]">{t.clipboardPrompt}: </span>
        <span class="sv-readout text-[var(--accent-mint)]">{clipboardCandidate}</span>
      </div>
      <div class="flex shrink-0 items-center gap-1.5">
        <button type="button" class="sv-btn sv-btn-primary min-h-[28px] px-3 py-1 text-xs" onclick={onAcceptClipboard}>
          {t.clipboardAction}
        </button>
        <button type="button" class="sv-btn sv-btn-ghost min-h-[28px] px-2.5 py-1 text-xs" onclick={onDismissClipboard}>
          {t.dismiss}
        </button>
      </div>
    </div>
  {/if}

  <!-- Luminous Gradient-Bordered Link Capture Bar -->
  <div
    class="sv-capture-shell"
    data-dragging={isDragging}
    ondragover={(e) => {
      e.preventDefault();
      onDragChange(true);
    }}
    ondragleave={() => onDragChange(false)}
    ondrop={onDropLinks}
    role="region"
    aria-label={t.inputPlaceholder}
  >
    <div class="sv-capture-inner flex min-h-[70px] items-center gap-3 px-4 py-2.5 sm:min-h-[74px] sm:px-5">
      <Link2
        size={20}
        strokeWidth={1.85}
        class="shrink-0 text-[var(--accent-cyan)]"
        aria-hidden="true"
      />

      <textarea
        bind:this={textareaEl}
        rows={lineCount}
        {value}
        oninput={(e) => onInput(e.currentTarget.value)}
        onkeydown={handleKeydown}
        onpaste={() => {
          setTimeout(() => {
            if (textareaEl && textareaEl.value.trim()) {
              onInput(textareaEl.value);
            }
          }, 20);
        }}
        placeholder={t.inputPlaceholder}
        aria-label={t.inputPlaceholder}
        spellcheck="false"
        class="sv-scroll sv-capture-textarea min-w-0 flex-1 resize-none bg-transparent py-1 text-[14.5px] leading-[1.45] text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
        style="max-height: 132px; user-select: text;"
      ></textarea>

      <div class="flex shrink-0 items-center gap-2.5">
        <button
          type="button"
          class="inline-flex h-[44px] w-[44px] cursor-pointer items-center justify-center rounded-[12px] border border-[var(--border-subtle)] bg-[var(--surface-elevated)] text-[var(--text-secondary)] transition-[background-color,border-color,color,transform] duration-150 hover:border-[var(--border-strong)] hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)] active:scale-95"
          title="{t.pasteBtn} (Ctrl+V)"
          aria-label={t.pasteBtn}
          onclick={onPasteClick}
        >
          <ClipboardPaste size={18} strokeWidth={1.75} aria-hidden="true" />
        </button>

        <button
          type="button"
          class="sv-btn sv-btn-primary h-[44px] min-w-[126px] rounded-[12px] px-5 text-[14px]"
          disabled={isAnalyzing}
          aria-busy={isAnalyzing}
          onclick={onAnalyze}
        >
          {#if isAnalyzing}
            <Loader2 size={16} strokeWidth={2.2} class="animate-spin" aria-hidden="true" />
            <span>{t.analyzingBtn}</span>
          {:else}
            <!-- unslop-anything-ignore sparkle-icon -->
            <Sparkles size={16} strokeWidth={2.1} aria-hidden="true" />
            <span>{t.analyzeBtn}</span>
          {/if}
        </button>
      </div>
    </div>
  </div>

  <!-- Live Detected Platform Routes & Duplicate Notice -->
  {#if detectedRoutes.length > 0 || duplicateCount > 0}
    <div class="flex flex-wrap items-center gap-1.5 px-1" aria-live="polite">
      {#each detectedRoutes as route}
        <span
          class="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-medium"
          style={platformBadgeStyle(route.platform)}
        >
          {platformLabel(route.platform)} · {postKindLabel(route.post_kind, locale === 'es')}
        </span>
      {/each}
      {#if duplicateCount > 0}
        <span class="sv-readout rounded-full border border-[var(--border-subtle)] bg-[var(--surface-secondary)] px-2.5 py-0.5 text-[11px] text-[var(--text-secondary)]">
          {duplicateCount} {locale === 'es' ? 'duplicado(s) detectado(s)' : 'duplicate(s) detected'}
        </span>
      {/if}
    </div>
  {/if}
</div>
