<script lang="ts">
  interface Props {
    size?: number;
    uid?: string;
  }
  let { size = 40, uid = 'brand' }: Props = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 256 256"
  fill="none"
  aria-hidden="true"
  class="shrink-0"
>
  <defs>
    <linearGradient id="svBg-{uid}" x1="20" y1="14" x2="236" y2="242" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#0E3B2E" />
      <stop offset="55%" stop-color="#07221B" />
      <stop offset="100%" stop-color="#04130F" />
    </linearGradient>
    <radialGradient id="svGlow-{uid}" cx="128" cy="70" r="132" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#39F5CF" stop-opacity="0.34" />
      <stop offset="62%" stop-color="#00E5A8" stop-opacity="0.08" />
      <stop offset="100%" stop-color="#008C82" stop-opacity="0" />
    </radialGradient>
    <linearGradient id="svRim-{uid}" x1="24" y1="18" x2="232" y2="238" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#39F5CF" stop-opacity="0.72" />
      <stop offset="50%" stop-color="#00E5A8" stop-opacity="0.35" />
      <stop offset="100%" stop-color="#008C82" stop-opacity="0.22" />
    </linearGradient>
    <linearGradient id="svArr-{uid}" x1="128" y1="42" x2="128" y2="180" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#7DFCE1" />
      <stop offset="40%" stop-color="#39F5CF" />
      <stop offset="100%" stop-color="#00D9C5" />
    </linearGradient>
  </defs>

  <rect x="14" y="14" width="228" height="228" rx="58" fill="url(#svBg-{uid})" />
  <rect x="14" y="14" width="228" height="228" rx="58" fill="url(#svGlow-{uid})" />
  <rect x="16" y="16" width="224" height="224" rx="56" stroke="url(#svRim-{uid})" stroke-width="6" />

  <path
    d="M110 52C110 47.58 113.58 44 118 44H138C142.42 44 146 47.58 146 52V108H178C184.4 108 187.8 115.6 183.4 120.3L133.4 174.4C130.5 177.5 125.5 177.5 122.6 174.4L72.6 120.3C68.2 115.6 71.6 108 78 108H110V52Z"
    fill="url(#svArr-{uid})"
  />
  <path
    d="M66 184V194C66 201.73 72.27 208 80 208H176C183.73 208 190 201.73 190 194V184"
    stroke="#39F5CF"
    stroke-width="15"
    stroke-linecap="round"
    stroke-linejoin="round"
  />
</svg>
