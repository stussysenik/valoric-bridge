<script lang="ts">
  let { ongetStarted } = $props<{ ongetStarted: () => void }>()

  type Tier = {
    name: string
    price: string
    scope: string
    features: string[]
    cta: string
    highlight?: boolean
  }

  const tiers: Tier[] = [
    {
      name: 'Starter',
      price: '$49',
      scope: '/mo — 1 project',
      features: [
        'Weekly drift scans',
        'Token mismatch reports',
        'Up to 50 components',
        'Email notifications',
      ],
      cta: 'Start free trial',
    },
    {
      name: 'Team',
      price: '$149',
      scope: '/mo — 3 projects',
      features: [
        'Daily drift scans',
        'Auto-PR generation',
        'Unlimited components',
        'Slack integration',
        'Fidelity scoring',
      ],
      cta: 'Start free trial',
      highlight: true,
    },
    {
      name: 'Studio',
      price: '$499',
      scope: '/mo — unlimited',
      features: [
        'Real-time webhooks',
        'Custom agent workflows',
        'Multi-framework support',
        'Priority support',
        'SSO + audit logs',
      ],
      cta: 'Contact sales',
    },
  ]
</script>

<div class="min-h-screen bg-surface-0">
  <!-- Header -->
  <header class="border-b border-surface-200 px-6 py-4">
    <div class="mx-auto flex max-w-6xl items-center justify-between">
      <div class="flex items-center gap-2">
        <div class="flex h-8 w-8 items-center justify-center rounded-lg bg-valoric-500">
          <span class="text-sm font-bold text-white">V</span>
        </div>
        <span class="text-lg font-semibold text-surface-900">Valoric</span>
      </div>
      <nav class="flex items-center gap-6">
        <a href="#features" class="text-sm text-surface-600 transition hover:text-surface-900">Features</a>
        <a href="#pricing" class="text-sm text-surface-600 transition hover:text-surface-900">Pricing</a>
        <button
          onclick={() => ongetStarted()}
          class="rounded-lg bg-valoric-500 px-4 py-2 text-sm font-medium text-white transition hover:bg-valoric-600"
        >
          Get started
        </button>
      </nav>
    </div>
  </header>

  <!-- Hero -->
  <section class="px-6 pb-24 pt-32">
    <div class="mx-auto max-w-4xl text-center">
      <div class="mb-6 inline-flex items-center gap-2 rounded-full border border-valoric-500/30 bg-valoric-500/10 px-4 py-1.5">
        <span class="h-2 w-2 rounded-full bg-valoric-400"></span>
        <span class="text-xs font-medium text-valoric-300">Bridge v0.1 — Now shipping</span>
      </div>
      <h1 class="mb-6 text-5xl font-bold leading-tight tracking-tight text-surface-900 md:text-7xl">
        Your designs drift.<br />
        <span class="bg-gradient-to-r from-valoric-400 to-valoric-600 bg-clip-text text-transparent">
          We fix them.
        </span>
      </h1>
      <p class="mx-auto mb-10 max-w-2xl text-lg leading-relaxed text-surface-600">
        Valoric watches your Penpot designs, detects drift from your codebase, and auto-opens PRs with pixel-perfect fixes. The always-on design-to-code agent for product teams.
      </p>
      <div class="flex items-center justify-center gap-4">
        <button onclick={() => ongetStarted()} class="rounded-xl bg-valoric-500 px-8 py-3.5 font-semibold text-white shadow-lg shadow-valoric-500/25 transition hover:bg-valoric-600">
          Start free trial
        </button>
        <button class="rounded-xl border border-surface-300 px-8 py-3.5 font-semibold text-surface-700 transition hover:border-surface-400 hover:text-surface-900">
          View demo
        </button>
      </div>
      <p class="mt-4 text-sm text-surface-500">No credit card required · 14-day free trial</p>
    </div>
  </section>

  <!-- How it works -->
  <section id="features" class="border-t border-surface-200 bg-surface-50 px-6 py-24">
    <div class="mx-auto max-w-6xl">
      <h2 class="mb-4 text-center text-3xl font-bold text-surface-900">How it works</h2>
      <p class="mb-16 text-center text-surface-600">Three steps from drift to fixed.</p>
      <div class="grid gap-8 md:grid-cols-3">
        <div class="rounded-2xl border border-surface-200 bg-surface-0 p-8">
          <div class="mb-4 flex h-10 w-10 items-center justify-center rounded-lg bg-valoric-500/10 text-valoric-500">
            <span class="text-lg font-bold">1</span>
          </div>
          <h3 class="mb-2 text-lg font-semibold text-surface-900">Connect</h3>
          <p class="text-sm leading-relaxed text-surface-600">
            Link your Penpot workspace and GitHub repo. One command: <code class="rounded bg-surface-100 px-1.5 py-0.5 font-mono text-xs text-valoric-400">valoric connect</code>
          </p>
        </div>
        <div class="rounded-2xl border border-surface-200 bg-surface-0 p-8">
          <div class="mb-4 flex h-10 w-10 items-center justify-center rounded-lg bg-valoric-500/10 text-valoric-500">
            <span class="text-lg font-bold">2</span>
          </div>
          <h3 class="mb-2 text-lg font-semibold text-surface-900">Detect</h3>
          <p class="text-sm leading-relaxed text-surface-600">
            We scan your codebase against design tokens and components. Drift is classified: missing, mismatched, or orphaned.
          </p>
        </div>
        <div class="rounded-2xl border border-surface-200 bg-surface-0 p-8">
          <div class="mb-4 flex h-10 w-10 items-center justify-center rounded-lg bg-valoric-500/10 text-valoric-500">
            <span class="text-lg font-bold">3</span>
          </div>
          <h3 class="mb-2 text-lg font-semibold text-surface-900">Fix</h3>
          <p class="text-sm leading-relaxed text-surface-600">
            Auto-generated PRs with pixel-perfect fixes. Review, merge, done. Fidelity score improves.
          </p>
        </div>
      </div>
    </div>
  </section>

  <!-- Value prop -->
  <section class="px-6 py-24">
    <div class="mx-auto max-w-4xl">
      <div class="rounded-2xl border border-surface-200 bg-surface-50 p-12">
        <h2 class="mb-8 text-2xl font-bold text-surface-900">Why teams pay for Valoric</h2>
        <div class="grid gap-6 md:grid-cols-2">
          <div class="flex gap-3">
            <span class="mt-1 text-valoric-400">→</span>
            <div>
              <p class="font-medium text-surface-900">10-20 hrs/week saved</p>
              <p class="text-sm text-surface-600">No more manual design-code reconciliation.</p>
            </div>
          </div>
          <div class="flex gap-3">
            <span class="mt-1 text-valoric-400">→</span>
            <div>
              <p class="font-medium text-surface-900">Agency margin</p>
              <p class="text-sm text-surface-600">Automate handoff — bill for it, keep the margin.</p>
            </div>
          </div>
          <div class="flex gap-3">
            <span class="mt-1 text-valoric-400">→</span>
            <div>
              <p class="font-medium text-surface-900">Ship faster</p>
              <p class="text-sm text-surface-600">Design and code never diverge. PRs open themselves.</p>
            </div>
          </div>
          <div class="flex gap-3">
            <span class="mt-1 text-valoric-400">→</span>
            <div>
              <p class="font-medium text-surface-900">Compliance</p>
              <p class="text-sm text-surface-600">Prove your UI matches the approved design. Audit-ready.</p>
            </div>
          </div>
        </div>
      </div>
    </div>
  </section>

  <!-- Pricing -->
  <section id="pricing" class="border-t border-surface-200 bg-surface-50 px-6 py-24">
    <div class="mx-auto max-w-5xl">
      <h2 class="mb-4 text-center text-3xl font-bold text-surface-900">Simple pricing</h2>
      <p class="mb-16 text-center text-surface-600">Chargeable from commit #1. No hidden fees.</p>
      <div class="grid gap-6 md:grid-cols-3">
        {#each tiers as tier}
          <div
            class="rounded-2xl border p-8 {tier.highlight
              ? 'border-valoric-500 bg-valoric-500/5 ring-1 ring-valoric-500/20'
              : 'border-surface-200 bg-surface-0'}"
          >
            {#if tier.highlight}
              <span class="mb-4 inline-block rounded-full bg-valoric-500 px-3 py-1 text-xs font-medium text-white">
                Popular
              </span>
            {/if}
            <h3 class="mb-1 text-xl font-semibold text-surface-900">{tier.name}</h3>
            <div class="mb-1 flex items-baseline gap-1">
              <span class="text-4xl font-bold text-surface-900">{tier.price}</span>
            </div>
            <p class="mb-6 text-sm text-surface-500">{tier.scope}</p>
            <ul class="mb-8 space-y-3">
              {#each tier.features as feature}
                <li class="flex items-start gap-2 text-sm text-surface-700">
                  <span class="mt-0.5 text-valoric-400">✓</span>
                  {feature}
                </li>
              {/each}
            </ul>
            <button
              class="w-full rounded-lg py-2.5 text-sm font-semibold transition {tier.highlight
                ? 'bg-valoric-500 text-white hover:bg-valoric-600'
                : 'border border-surface-300 text-surface-700 hover:border-surface-400 hover:text-surface-900'}"
            >
              {tier.cta}
            </button>
          </div>
        {/each}
      </div>
    </div>
  </section>

  <!-- CTA -->
  <section class="px-6 py-24">
    <div class="mx-auto max-w-3xl text-center">
      <h2 class="mb-4 text-3xl font-bold text-surface-900">Stop reconciling designs by hand.</h2>
      <p class="mb-8 text-surface-600">Install the CLI. Connect Penpot. Get your first drift report in 60 seconds.</p>
      <div class="mx-auto mb-6 max-w-md rounded-xl border border-surface-200 bg-surface-100 p-4 font-mono text-sm text-surface-700">
        <span class="text-surface-500">$</span> curl -fsSL install.valoric.dev | sh
      </div>
      <button onclick={() => ongetStarted()} class="rounded-xl bg-valoric-500 px-8 py-3.5 font-semibold text-white shadow-lg shadow-valoric-500/25 transition hover:bg-valoric-600">
        Start free trial
      </button>
    </div>
  </section>

  <!-- Footer -->
  <footer class="border-t border-surface-200 px-6 py-8">
    <div class="mx-auto flex max-w-6xl items-center justify-between">
      <div class="flex items-center gap-2">
        <div class="flex h-6 w-6 items-center justify-center rounded bg-valoric-500">
          <span class="text-xs font-bold text-white">V</span>
        </div>
        <span class="text-sm text-surface-600">Valoric Bridge</span>
      </div>
      <p class="text-sm text-surface-500">© 2026 Valoric. Design-code fidelity, automated.</p>
    </div>
  </footer>
</div>
