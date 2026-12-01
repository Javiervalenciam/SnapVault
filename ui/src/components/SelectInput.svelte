<script lang="ts">
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Check from '@lucide/svelte/icons/check';
  import Video from '@lucide/svelte/icons/video';

  export interface SelectOption {
    value: string;
    label: string;
  }

  interface Props {
    id: string;
    label: string;
    value: string;
    options: SelectOption[];
    leadingIcon?: 'hd' | 'video' | 'none';
    compact?: boolean;
    onChange: (value: string) => void;
  }

  let {
    id,
    label,
    value,
    options,
    leadingIcon = 'none',
    compact = false,
    onChange
  }: Props = $props();

  let open = $state(false);
  let wrapEl = $state<HTMLDivElement | null>(null);

  const selectedOption = $derived(
    options.find((opt) => opt.value === value) ?? options[0]
  );

  function handleWindowClick(e: MouseEvent) {
    if (!open || !wrapEl) return;
    if (!wrapEl.contains(e.target as Node)) {
      open = false;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && open) {
      e.preventDefault();
      open = false;
      return;
    }
    if (!open && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
      e.preventDefault();
      open = true;
      return;
    }
    if (open && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
      e.preventDefault();
      const idx = options.findIndex((o) => o.value === value);
      const nextIdx =
        e.key === 'ArrowDown'
          ? (idx + 1) % options.length
          : (idx - 1 + options.length) % options.length;
      const next = options[nextIdx];
      if (next) onChange(next.value);
    }
  }
</script>

<svelte:window onclick={handleWindowClick} />

<div bind:this={wrapEl} class="relative {compact ? 'w-[76px]' : 'w-full'}">
  <button
    {id}
    type="button"
    role="combobox"
    aria-label={label}
    aria-expanded={open}
    aria-haspopup="listbox"
    aria-controls="{id}-listbox"
    onkeydown={handleKeydown}
    onclick={() => (open = !open)}
    class="sv-input flex w-full cursor-pointer items-center justify-between gap-2 text-left {compact
      ? 'h-[36px] px-2.5 text-[13px]'
      : 'h-[42px] px-3 text-[13px]'}"
  >
    <span class="flex min-w-0 items-center gap-2.5">
      {#if leadingIcon === 'hd'}
        <span
          class="inline-flex h-[18px] shrink-0 items-center justify-center rounded-[4px] border border-[var(--accent)]/40 bg-[var(--accent-soft)] px-1 text-[9px] font-bold tracking-tight text-[var(--accent-mint)]"
          aria-hidden="true"
        >
          HD
        </span>
      {:else if leadingIcon === 'video'}
        <Video size={15} strokeWidth={1.75} class="shrink-0 text-[var(--text-secondary)]" aria-hidden="true" />
      {/if}
      <span class="truncate font-medium text-[var(--text-primary)]">
        {selectedOption?.label ?? value}
      </span>
    </span>

    <ChevronDown
      size={15}
      strokeWidth={1.85}
      class="shrink-0 text-[var(--text-muted)] transition-transform duration-150 {open ? 'rotate-180 text-[var(--accent-mint)]' : ''}"
      aria-hidden="true"
    />
  </button>

  {#if open}
    <ul
      id="{id}-listbox"
      role="listbox"
      aria-label={label}
      class="absolute right-0 left-0 z-50 mt-1.5 max-h-56 overflow-y-auto rounded-[12px] border border-[var(--border-strong)] bg-[#0c1d25]/98 p-1 shadow-2xl backdrop-blur-xl"
      style="transform-origin: top center;"
    >
      {#each options as opt}
        {@const active = opt.value === value}
        <li role="option" aria-selected={active}>
          <button
            type="button"
            class="flex w-full cursor-pointer items-center justify-between gap-2 rounded-[8px] px-2.5 py-2 text-left text-[12.5px] transition-colors duration-100 {active
              ? 'bg-[var(--accent-soft)] font-semibold text-[var(--accent-mint)]'
              : 'text-[var(--text-primary)] hover:bg-white/7'}"
            onclick={() => {
              onChange(opt.value);
              open = false;
            }}
          >
            <span class="truncate">{opt.label}</span>
            {#if active}
              <Check size={14} strokeWidth={2.2} class="shrink-0 text-[var(--accent)]" aria-hidden="true" />
            {/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>
