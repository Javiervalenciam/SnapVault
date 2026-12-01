<script lang="ts">
  import { api } from '../lib/api';

  interface Props {
    enginesReadyCount?: number;
    enginesTotalCount?: number;
  }

  let { enginesReadyCount = 0, enginesTotalCount = 0 }: Props = $props();

  const socialLinks = [
    {
      label: 'Sitio web de Javier Valencia',
      title: 'javiervalencia.pro',
      href: 'https://javiervalencia.pro/',
      kind: 'web' as const
    },
    {
      label: 'GitHub de Javier Valencia',
      title: 'GitHub · Javiervalenciam',
      href: 'https://github.com/Javiervalenciam',
      kind: 'github' as const
    },
    {
      label: 'X de Javier Valencia',
      title: 'X · @Javiervamo',
      href: 'https://x.com/Javiervamo',
      kind: 'x' as const
    },
    {
      label: 'LinkedIn de Javier Valencia',
      title: 'LinkedIn · Javier Andrés Valencia Moreno',
      href: 'https://www.linkedin.com/in/javier-andres-valencia-moreno',
      kind: 'linkedin' as const
    }
  ];

  function handleOpenLink(e: MouseEvent, url: string) {
    if (api.isTauri()) {
      e.preventDefault();
      void api.openExternalUrl(url);
    }
  }
</script>

<footer
  class="relative z-20 flex shrink-0 flex-wrap items-center justify-between gap-x-4 gap-y-2 border-t border-[var(--border-subtle)] bg-[var(--bg-footer)] px-4 py-2 backdrop-blur-md"
>
  <!-- Author Signature -->
  <div class="flex min-w-0 items-center gap-2.5">
    <span
      class="relative h-[30px] w-[30px] shrink-0 overflow-hidden rounded-full border border-[var(--accent)]/45 bg-[var(--surface-elevated)] shadow-[0_0_0_2px_rgba(0,229,168,0.12)]"
    >
      <img
        src="/img/javier.png"
        alt="Retrato de Javier Andrés Valencia Moreno"
        width="30"
        height="30"
        decoding="async"
        class="h-full w-full object-cover"
      />
    </span>

    <div class="min-w-0 leading-tight">
      <p class="truncate text-[12.5px] font-semibold tracking-tight text-[var(--text-primary)]">
        Javier Andrés Valencia Moreno
      </p>
      <p class="mt-0.5 flex flex-wrap items-center gap-x-2 text-[10.5px] text-[var(--text-muted)]">
        <span>Administrador ambiental · Data analyst</span>
        <span class="inline-flex items-center gap-1 text-[var(--accent-mint)]/90">
          <span aria-hidden="true">·</span>
          <span>Colombia</span>
        </span>
      </p>
    </div>
  </div>

  <!-- Right: App runtime tag + Contact Links -->
  <div class="flex items-center gap-3.5">
    <p class="sv-readout hidden text-[11px] text-[var(--text-muted)] md:block">
      SnapVault v0.1.0{#if enginesTotalCount > 0} · Motores {enginesReadyCount}/{enginesTotalCount}{/if} · Windows 11
    </p>

    <nav class="flex items-center gap-1.5" aria-label="Redes y contacto de Javier Andrés Valencia Moreno">
      {#each socialLinks as link}
        <a
          href={link.href}
          target="_blank"
          rel="noopener noreferrer"
          title={link.title}
          aria-label={link.label}
          onclick={(e) => handleOpenLink(e, link.href)}
          class="inline-flex h-7 w-7 items-center justify-center rounded-lg border border-[var(--border-subtle)] bg-[var(--surface-secondary)] text-[var(--text-secondary)] transition-[background-color,border-color,color,transform] duration-150 hover:border-[var(--accent)]/55 hover:bg-[var(--accent-soft)] hover:text-[var(--accent-mint)] active:scale-95"
        >
          {#if link.kind === 'web'}
            <svg viewBox="0 0 24 24" width="13.5" height="13.5" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
              <circle cx="12" cy="12" r="9" />
              <path d="M3 12h18M12 3c2.5 2.5 3.8 5.5 3.8 9s-1.3 6.5-3.8 9c-2.5-2.5-3.8-5.5-3.8-9S9.5 5.5 12 3Z" stroke-linejoin="round" />
            </svg>
          {:else if link.kind === 'github'}
            <svg viewBox="0 0 24 24" width="13.5" height="13.5" fill="currentColor" aria-hidden="true">
              <path d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12" />
            </svg>
          {:else if link.kind === 'x'}
            <svg viewBox="0 0 24 24" width="12.5" height="12.5" fill="currentColor" aria-hidden="true">
              <path d="M18.901 1.153h3.68l-8.04 9.19L24 22.846h-7.406l-5.8-7.584-6.638 7.584H.474l8.6-9.83L0 1.154h7.594l5.243 6.932ZM17.61 20.644h2.039L6.486 3.24H4.298Z" />
            </svg>
          {:else}
            <svg viewBox="0 0 24 24" width="13" height="13" fill="currentColor" aria-hidden="true">
              <path d="M20.447 20.452h-3.554v-5.569c0-1.328-.027-3.037-1.852-3.037-1.853 0-2.136 1.445-2.136 2.939v5.667H9.351V9h3.414v1.561h.046c.477-.9 1.637-1.85 3.37-1.85 3.601 0 4.267 2.37 4.267 5.455v6.286zM5.337 7.433a2.062 2.062 0 0 1-2.063-2.065 2.064 2.064 0 1 1 2.063 2.065zm1.782 13.019H3.555V9h3.564v11.452zM22.225 0H1.771C.792 0 0 .774 0 1.729v20.542C0 23.227.792 24 1.771 24h20.451C23.2 24 24 23.227 24 22.271V1.729C24 .774 23.2 0 22.222 0h.003z" />
            </svg>
          {/if}
        </a>
      {/each}
    </nav>
  </div>
</footer>
