<script lang="ts">
  interface Props {
    checked: boolean;
    label: string;
    onChange: (checked: boolean) => void;
  }

  let { checked, label, onChange }: Props = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  onclick={() => onChange(!checked)}
  class="relative inline-flex h-[24px] w-[44px] shrink-0 cursor-pointer items-center rounded-full border p-[2px] transition-[background-color,border-color,box-shadow] duration-200 {checked
    ? 'border-[var(--accent-mint)]/55 bg-[var(--accent)]'
    : 'border-[var(--border-strong)] bg-[var(--surface-elevated)]'}"
>
  <span
    class="block h-[18px] w-[18px] rounded-full bg-white shadow-sm transition-transform duration-200 ease-out {checked
      ? 'translate-x-[20px]'
      : 'translate-x-0'}"
  ></span>
</button>
