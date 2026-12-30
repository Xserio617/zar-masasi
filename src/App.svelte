<script lang="ts">
  import { type Lang, type Setup as SetupInfo, checkUpdate, codeOf, getSetup } from './lib/api'
  import { label, t } from './lib/i18n'
  import Home from './screens/Home.svelte'
  import Setup from './screens/Setup.svelte'
  import Table from './screens/Table.svelte'

  let setup = $state<SetupInfo>()
  let error = $state('')
  let lang = $state<Lang>(navigator.language.startsWith('en') ? 'en' : 'tr')
  let update = $state<string | null>(null)
  let screen = $state<'setup' | 'home' | number>('home')

  async function load() {
    try {
      setup = await getSetup()
      if (setup.settings) lang = setup.settings.lang
      screen = setup.settings ? 'home' : 'setup'
    } catch (e) {
      error = codeOf(e)
    }
  }
  load()
  // Playing goes on without an answer, so a failed check stays silent.
  checkUpdate().then((version) => (update = version), () => {})

  $effect(() => {
    document.documentElement.lang = lang
    document.title = t(lang, 'app.name')
  })
</script>

{#if error}
  <main><p class="error" role="alert">{label(lang, 'error', error)}</p></main>
{:else if setup && screen === 'setup'}
  <Setup {lang} {setup} onsaved={load} onlang={(l) => (lang = l)} onback={setup.settings ? load : undefined} />
{:else if setup && screen === 'home'}
  <Home {lang} {update} onopen={(id) => (screen = id)} onsettings={() => (screen = 'setup')} />
{:else if typeof screen === 'number'}
  <Table {lang} id={screen} onhome={() => (screen = 'home')} />
{/if}

<style>
  main {
    padding: 56px;
  }
</style>
