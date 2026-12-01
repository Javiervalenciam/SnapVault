<script lang="ts">
  import CheckCircle2 from '@lucide/svelte/icons/check-circle-2';
  import AlertCircle from '@lucide/svelte/icons/alert-circle';
  import Info from '@lucide/svelte/icons/info';
  import type { ToastMessage } from '../lib/types';

  interface Props {
    toasts: ToastMessage[];
  }

  let { toasts }: Props = $props();
</script>

{#if toasts.length > 0}
  <div
    class="pointer-events-none fixed right-5 bottom-14 z-50 flex flex-col gap-2"
    aria-live="polite"
    aria-atomic="false"
  >
    {#each toasts as toast (toast.id)}
      <div
        role="status"
        class="sv-card pointer-events-auto flex items-center gap-2.5 border-[var(--border-strong)] bg-[#0b1f27]/95 px-3.5 py-2.5 text-xs font-medium text-[var(--text-primary)] shadow-2xl backdrop-blur-xl"
      >
        {#if toast.tone === 'ok'}
          <CheckCircle2 size={15} class="shrink-0 text-[var(--accent)]" aria-hidden="true" />
        {:else if toast.tone === 'err'}
          <AlertCircle size={15} class="shrink-0 text-[var(--status-err)]" aria-hidden="true" />
        {:else}
          <Info size={15} class="shrink-0 text-[var(--accent-cyan)]" aria-hidden="true" />
        {/if}
        <span>{toast.text}</span>
      </div>
    {/each}
  </div>
{/if}
