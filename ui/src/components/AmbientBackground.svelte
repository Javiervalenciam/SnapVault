<script lang="ts">
  interface Props {
    isLight?: boolean;
  }
  let { isLight = false }: Props = $props();
</script>

<div class="pointer-events-none fixed inset-0 z-0 overflow-hidden" aria-hidden="true">
  <!-- Base dark petrol-obsidian gradient -->
  <div
    class="absolute inset-0"
    style={isLight
      ? 'background: radial-gradient(120% 90% at 85% 8%, rgba(0, 184, 138, 0.14) 0%, transparent 55%), radial-gradient(90% 80% at 6% 92%, rgba(0, 158, 117, 0.14) 0%, transparent 54%), linear-gradient(180deg, var(--bg-base) 0%, var(--bg-deep) 100%);'
      : 'background: radial-gradient(50% 42% at 74% 8%, rgba(0, 229, 168, 0.22) 0%, rgba(0, 140, 130, 0.10) 46%, transparent 74%), radial-gradient(40% 44% at 4% 76%, rgba(0, 217, 197, 0.26) 0%, rgba(0, 140, 130, 0.11) 46%, transparent 72%), radial-gradient(40% 38% at 95% 94%, rgba(0, 229, 168, 0.24) 0%, rgba(0, 140, 130, 0.09) 46%, transparent 72%), linear-gradient(160deg, #040d12 0%, #061218 52%, #040d12 100%);'}
  ></div>

  <!-- Organic luminous sweeping SVG ribbons matching reference mockup -->
  <svg
    class="sv-ambient-wave absolute inset-0 h-full w-full"
    viewBox="0 0 1648 928"
    preserveAspectRatio="xMidYMid slice"
    fill="none"
    style={isLight ? 'opacity: 0.28;' : 'opacity: 0.98;'}
  >
    <defs>
      <linearGradient id="svWaveTRFill" x1="1060" y1="0" x2="1460" y2="320" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#39F5CF" stop-opacity="0.42" />
        <stop offset="38%" stop-color="#00E5A8" stop-opacity="0.24" />
        <stop offset="76%" stop-color="#008C82" stop-opacity="0.09" />
        <stop offset="100%" stop-color="#040D12" stop-opacity="0" />
      </linearGradient>
      <linearGradient id="svWaveTRRim" x1="1120" y1="-10" x2="1480" y2="210" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#39F5CF" stop-opacity="0.92" />
        <stop offset="48%" stop-color="#00E5A8" stop-opacity="0.52" />
        <stop offset="100%" stop-color="#00D9C5" stop-opacity="0" />
      </linearGradient>
      <linearGradient id="svWaveBLFill" x1="-10" y1="520" x2="360" y2="900" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#39F5CF" stop-opacity="0.46" />
        <stop offset="42%" stop-color="#00D9C5" stop-opacity="0.24" />
        <stop offset="82%" stop-color="#008C82" stop-opacity="0.09" />
        <stop offset="100%" stop-color="#040D12" stop-opacity="0" />
      </linearGradient>
      <linearGradient id="svWaveBLRim" x1="-20" y1="628" x2="310" y2="490" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#7DFCE1" stop-opacity="0.96" />
        <stop offset="46%" stop-color="#00E5A8" stop-opacity="0.55" />
        <stop offset="100%" stop-color="#00D9C5" stop-opacity="0" />
      </linearGradient>
      <linearGradient id="svWaveBRFill" x1="1648" y1="635" x2="1285" y2="928" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#39F5CF" stop-opacity="0.46" />
        <stop offset="44%" stop-color="#00E5A8" stop-opacity="0.24" />
        <stop offset="100%" stop-color="#040D12" stop-opacity="0" />
      </linearGradient>
      <linearGradient id="svWaveBRRim" x1="1655" y1="680" x2="1370" y2="935" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#7DFCE1" stop-opacity="0.92" />
        <stop offset="52%" stop-color="#00E5A8" stop-opacity="0.45" />
        <stop offset="100%" stop-color="#008C82" stop-opacity="0" />
      </linearGradient>
      <filter id="svSoftBlur" x="-20%" y="-20%" width="140%" height="140%">
        <feGaussianBlur stdDeviation="24" />
      </filter>
      <filter id="svRimGlow" x="-20%" y="-20%" width="140%" height="140%">
        <feGaussianBlur stdDeviation="7" />
      </filter>
    </defs>

    <!-- 1. Top-Right Sculptural Sweeping Emerald Wave -->
    <path
      d="M1140 -26 C1118 82, 1054 196, 948 310 C1106 238, 1252 168, 1384 74 C1468 14, 1554 -4, 1660 12 L1660 -38 Z"
      fill="url(#svWaveTRFill)"
      filter="url(#svSoftBlur)"
    />
    <path
      d="M1268 -20 C1232 62, 1170 132, 1072 204 C1196 158, 1320 96, 1446 20 C1510 -18, 1580 -22, 1658 -14 L1658 -36 Z"
      fill="url(#svWaveTRFill)"
      opacity="0.78"
    />
    <path
      d="M1162 -10 C1132 76, 1084 156, 1018 228"
      stroke="url(#svWaveTRRim)"
      stroke-width="3.5"
      stroke-linecap="round"
      filter="url(#svRimGlow)"
    />
    <path
      d="M1350 -8 C1292 78, 1218 140, 1126 196"
      stroke="url(#svWaveTRRim)"
      stroke-width="2.2"
      stroke-linecap="round"
      opacity="0.76"
    />

    <!-- 2. Bottom-Left Ascending Luminous Curve behind Sidebar Promo Card -->
    <path
      d="M-36 622 C58 532, 178 482, 336 468 C222 560, 142 710, 114 948 L-36 948 Z"
      fill="url(#svWaveBLFill)"
      filter="url(#svSoftBlur)"
    />
    <path
      d="M-24 618 C58 538, 168 492, 304 476"
      stroke="url(#svWaveBLRim)"
      stroke-width="4.8"
      stroke-linecap="round"
      filter="url(#svRimGlow)"
    />
    <path
      d="M-20 620 C60 540, 168 494, 294 478"
      stroke="url(#svWaveBLRim)"
      stroke-width="1.8"
      stroke-linecap="round"
      opacity="0.95"
    />

    <!-- 3. Bottom-Right Sweeping Secondary Wave -->
    <path
      d="M1672 644 C1562 722, 1456 814, 1368 952 L1672 952 Z"
      fill="url(#svWaveBRFill)"
      filter="url(#svSoftBlur)"
    />
    <path
      d="M1664 676 C1556 756, 1474 832, 1410 946"
      stroke="url(#svWaveBRRim)"
      stroke-width="4.2"
      stroke-linecap="round"
      filter="url(#svRimGlow)"
    />
    <path
      d="M1664 678 C1558 758, 1478 834, 1418 944"
      stroke="url(#svWaveBRRim)"
      stroke-width="1.6"
      stroke-linecap="round"
      opacity="0.92"
    />
  </svg>
</div>
