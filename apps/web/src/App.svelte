<script lang="ts">
  import Landing from './pages/Landing.svelte'
  import Dashboard from './pages/Dashboard.svelte'

  let view = $state<'landing' | 'dashboard'>('landing')
</script>

<main class="min-h-screen">
  {#if view === 'landing'}
    <Landing ongetStarted={() => view = 'dashboard'} />
  {:else}
    <Dashboard onBack={() => view = 'landing'} />
  {/if}
</main>
