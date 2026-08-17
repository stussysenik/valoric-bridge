<script lang="ts">
  let { onBack } = $props<{ onBack: () => void }>()

  type DriftItem = {
    token: string
    expected: string
    actual: string
    file: string
    severity: 'missing' | 'mismatch' | 'orphaned'
  }

  type Project = {
    name: string
    fidelity: number
    lastScan: string
    drift: DriftItem[]
  }

  const projects: Project[] = [
    {
      name: 'acme-design-system',
      fidelity: 87,
      lastScan: '2 hours ago',
      drift: [
        { token: '--color-primary', expected: '#9333ea', actual: '#8b1cf0', file: 'styles/tokens.css', severity: 'mismatch' },
        { token: '--spacing-lg', expected: '24px', actual: '20px', file: 'styles/tokens.css', severity: 'mismatch' },
        { token: '--radius-xl', expected: '16px', actual: '—', file: 'styles/tokens.css', severity: 'missing' },
        { token: '--color-deprecated-blue', expected: '—', actual: '#3b82f6', file: 'styles/legacy.css', severity: 'orphaned' },
      ],
    },
    {
      name: 'acme-marketing-site',
      fidelity: 94,
      lastScan: '6 hours ago',
      drift: [
        { token: '--font-heading', expected: 'Inter', actual: 'system-ui', file: 'app.css', severity: 'mismatch' },
      ],
    },
  ]

  let selectedProject = $state(projects[0])
  let scanRunning = $state(false)

  function runScan() {
    scanRunning = true
    setTimeout(() => { scanRunning = false }, 2000)
  }

  function severityColor(s: DriftItem['severity']) {
    switch (s) {
      case 'missing': return 'text-red-400'
      case 'mismatch': return 'text-amber-400'
      case 'orphaned': return 'text-blue-400'
    }
  }

  function fidelityColor(score: number) {
    if (score >= 90) return 'text-green-400'
    if (score >= 70) return 'text-amber-400'
    return 'text-red-400'
  }
</script>

<div class="min-h-screen bg-surface-0">
  <!-- Sidebar -->
  <aside class="fixed left-0 top-0 h-full w-64 border-r border-surface-200 bg-surface-50 p-6">
    <div class="mb-8 flex items-center gap-2">
      <div class="flex h-8 w-8 items-center justify-center rounded-lg bg-valoric-500">
        <span class="text-sm font-bold text-white">V</span>
      </div>
      <span class="text-lg font-semibold text-surface-900">Valoric</span>
    </div>

    <nav class="space-y-1">
      <button class="w-full rounded-lg bg-valoric-500/10 px-3 py-2 text-left text-sm font-medium text-valoric-400">
        Dashboard
      </button>
      <button class="w-full rounded-lg px-3 py-2 text-left text-sm text-surface-600 transition hover:bg-surface-100 hover:text-surface-900">
        Projects
      </button>
      <button class="w-full rounded-lg px-3 py-2 text-left text-sm text-surface-600 transition hover:bg-surface-100 hover:text-surface-900">
        Drift Reports
      </button>
      <button class="w-full rounded-lg px-3 py-2 text-left text-sm text-surface-600 transition hover:bg-surface-100 hover:text-surface-900">
        PR History
      </button>
      <button class="w-full rounded-lg px-3 py-2 text-left text-sm text-surface-600 transition hover:bg-surface-100 hover:text-surface-900">
        Settings
      </button>
    </nav>

    <div class="absolute bottom-6 left-6 right-6">
      <div class="rounded-lg border border-surface-200 bg-surface-0 p-3">
        <p class="text-xs font-medium text-surface-700">Team Plan</p>
        <p class="text-xs text-surface-500">$149/mo · 3 projects</p>
      </div>
    </div>
  </aside>

  <!-- Main content -->
  <div class="ml-64 p-8">
    <!-- Header -->
    <div class="mb-8 flex items-center justify-between">
      <div>
        <button onclick={() => onBack()} class="mb-2 text-sm text-surface-500 transition hover:text-surface-700">← Back</button>
        <h1 class="text-2xl font-bold text-surface-900">Dashboard</h1>
        <p class="text-sm text-surface-500">Monitor design-code fidelity across your projects.</p>
      </div>
      <div class="flex items-center gap-3">
        <button
          onclick={runScan}
          disabled={scanRunning}
          class="rounded-lg bg-valoric-500 px-4 py-2 text-sm font-medium text-white transition hover:bg-valoric-600 disabled:opacity-50"
        >
          {scanRunning ? 'Scanning...' : 'Run scan'}
        </button>
        <button class="rounded-lg border border-surface-300 px-4 py-2 text-sm font-medium text-surface-700 transition hover:border-surface-400">
          Connect project
        </button>
      </div>
    </div>

    <!-- Stats -->
    <div class="mb-8 grid grid-cols-4 gap-4">
      <div class="rounded-xl border border-surface-200 bg-surface-50 p-5">
        <p class="text-xs font-medium uppercase tracking-wider text-surface-500">Fidelity</p>
        <p class="mt-1 text-3xl font-bold {fidelityColor(selectedProject.fidelity)}">{selectedProject.fidelity}%</p>
      </div>
      <div class="rounded-xl border border-surface-200 bg-surface-50 p-5">
        <p class="text-xs font-medium uppercase tracking-wider text-surface-500">Drift Items</p>
        <p class="mt-1 text-3xl font-bold text-surface-900">{selectedProject.drift.length}</p>
      </div>
      <div class="rounded-xl border border-surface-200 bg-surface-50 p-5">
        <p class="text-xs font-medium uppercase tracking-wider text-surface-500">Last Scan</p>
        <p class="mt-1 text-lg font-semibold text-surface-900">{selectedProject.lastScan}</p>
      </div>
      <div class="rounded-xl border border-surface-200 bg-surface-50 p-5">
        <p class="text-xs font-medium uppercase tracking-wider text-surface-500">PRs Open</p>
        <p class="mt-1 text-3xl font-bold text-surface-900">2</p>
      </div>
    </div>

    <!-- Projects list -->
    <div class="mb-8 grid grid-cols-3 gap-4">
      {#each projects as project}
        <button
          onclick={() => selectedProject = project}
          class="rounded-xl border p-4 text-left transition {selectedProject.name === project.name
            ? 'border-valoric-500 bg-valoric-500/5'
            : 'border-surface-200 bg-surface-50 hover:border-surface-300'}"
        >
          <p class="font-medium text-surface-900">{project.name}</p>
          <div class="mt-2 flex items-center justify-between">
            <span class="text-sm {fidelityColor(project.fidelity)}">{project.fidelity}% fidelity</span>
            <span class="text-xs text-surface-500">{project.drift.length} issues</span>
          </div>
        </button>
      {/each}
      <button class="flex items-center justify-center rounded-xl border border-dashed border-surface-300 bg-transparent p-4 text-sm text-surface-500 transition hover:border-surface-400 hover:text-surface-700">
        + Add project
      </button>
    </div>

    <!-- Drift table -->
    <div class="rounded-xl border border-surface-200 bg-surface-50">
      <div class="border-b border-surface-200 px-6 py-4">
        <h2 class="font-semibold text-surface-900">Drift Report — {selectedProject.name}</h2>
      </div>
      <table class="w-full">
        <thead>
          <tr class="border-b border-surface-200 text-left text-xs uppercase tracking-wider text-surface-500">
            <th class="px-6 py-3 font-medium">Severity</th>
            <th class="px-6 py-3 font-medium">Token</th>
            <th class="px-6 py-3 font-medium">Expected</th>
            <th class="px-6 py-3 font-medium">Actual</th>
            <th class="px-6 py-3 font-medium">File</th>
            <th class="px-6 py-3 font-medium">Action</th>
          </tr>
        </thead>
        <tbody>
          {#each selectedProject.drift as item}
            <tr class="border-b border-surface-100 text-sm">
              <td class="px-6 py-3">
                <span class="inline-flex items-center gap-1.5 {severityColor(item.severity)}">
                  <span class="h-1.5 w-1.5 rounded-full bg-current"></span>
                  {item.severity}
                </span>
              </td>
              <td class="px-6 py-3 font-mono text-xs text-surface-700">{item.token}</td>
              <td class="px-6 py-3 font-mono text-xs text-surface-500">{item.expected}</td>
              <td class="px-6 py-3 font-mono text-xs text-surface-500">{item.actual}</td>
              <td class="px-6 py-3 text-xs text-surface-500">{item.file}</td>
              <td class="px-6 py-3">
                <button class="text-xs font-medium text-valoric-400 hover:text-valoric-500">Fix →</button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </div>
</div>
