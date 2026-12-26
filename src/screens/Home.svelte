<script lang="ts">
  import { type AdventureInfo, type Lang, codeOf, createAdventure, listAdventures } from '../lib/api'
  import { label, t } from '../lib/i18n'

  interface Props {
    lang: Lang
    onopen: (id: number) => void
    onsettings: () => void
  }
  let { lang, onopen, onsettings }: Props = $props()

  let games = $state<AdventureInfo[]>()
  let creating = $state(false)
  let busy = $state(false)
  let title = $state('')
  let name = $state('')
  let premise = $state('')
  let error = $state('')

  const fail = (e: unknown) => (error = codeOf(e))
  listAdventures().then((list) => (games = list), fail)

  const day = (ms: number) => new Intl.DateTimeFormat(lang, { dateStyle: 'medium', timeStyle: 'short' }).format(ms)

  async function create(e: SubmitEvent) {
    e.preventDefault()
    if (busy) return
    busy = true
    error = ''
    await createAdventure(title, premise, name).then(onopen, fail)
    busy = false
  }
</script>

<main>
  <header>
    <h1>{t(lang, 'home.title')}</h1>
    <div class="row">
      <button class="btn quiet" onclick={onsettings}>{t(lang, 'home.settings')}</button>
      {#if !creating}
        <button class="btn" onclick={() => (creating = true)}>{t(lang, 'home.new')}</button>
      {/if}
    </div>
  </header>
  {#if error}<p class="error" role="alert">{label(lang, 'error', error)}</p>{/if}
  {#if creating}
    <form onsubmit={create}>
      <label class="field">{t(lang, 'home.name')}<input bind:value={title} required maxlength="80" /></label>
      <div class="field">
        <label for="name">{t(lang, 'home.character')}</label>
        <input id="name" bind:value={name} required maxlength="40" />
        <small>{t(lang, 'home.characterHint')}</small>
      </div>
      <label class="field">
        {t(lang, 'home.premise')}
        <textarea bind:value={premise} rows="4" maxlength="4000" placeholder={t(lang, 'home.premiseHint')}></textarea>
      </label>
      <div class="row">
        <button class="btn" disabled={busy}>{t(lang, 'home.create')}</button>
        <button class="btn quiet" type="button" onclick={() => (creating = false)}>{t(lang, 'home.cancel')}</button>
      </div>
    </form>
  {/if}
  {#if games?.length}
    <ul>
      {#each games as g (g.id)}
        <li>
          <button onclick={() => onopen(g.id)}>
            <span class="name">{g.title}</span>
            <span class="when">{day(g.updated_at)}</span>
            <span>{t(lang, 'home.turns', { name: g.character, count: g.turns })}</span>
          </button>
        </li>
      {/each}
    </ul>
  {:else if games && !creating}
    <p>{t(lang, 'home.empty')}</p>
  {/if}
</main>

<style>
  main {
    display: grid;
    align-content: start;
    gap: 32px;
    max-width: 1000px;
    padding: 40px 56px;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
  }
  .row {
    display: flex;
    gap: 12px;
  }
  form {
    display: grid;
    gap: 20px;
    max-width: 640px;
  }
  small {
    font-size: 16px;
    color: var(--soft);
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  li button {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 2px 24px;
    width: 100%;
    padding: 18px 16px;
    text-align: left;
    overflow-wrap: anywhere;
  }
  li button:hover {
    background: var(--deep);
  }
  .name {
    font: 700 25px/1.2 var(--serif);
  }
  .when {
    grid-row: span 2;
    align-self: center;
    color: var(--soft);
  }
</style>
