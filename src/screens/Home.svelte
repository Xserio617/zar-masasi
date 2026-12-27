<script lang="ts">
  import Diorama from '../lib/Diorama.svelte'
  import Token from '../lib/Token.svelte'
  import { PLAYER } from '../lib/people'
  import { type AdventureInfo, type Gender, type Lang, codeOf, createAdventure, listAdventures, randomName } from '../lib/api'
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
  const GENDERS: Gender[] = ['open', 'woman', 'man', 'nonbinary']
  let gender = $state<Gender>('open')
  let age = $state<number | null>(null)
  let personality = $state('')
  let past = $state('')
  let error = $state('')

  const fail = (e: unknown) => (error = codeOf(e))
  listAdventures().then((list) => (games = list), fail)

  const day = (ms: number) => new Intl.DateTimeFormat(lang, { dateStyle: 'medium', timeStyle: 'short' }).format(ms)

  async function create(e: SubmitEvent) {
    e.preventDefault()
    if (busy) return
    busy = true
    error = ''
    const about = { gender, age: age ?? null, personality, past }
    await createAdventure(title, premise, name, about).then(onopen, fail)
    busy = false
  }
</script>

<div class="home">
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
        <div class="named">
          <input id="name" bind:value={name} required maxlength="40" />
          <button class="btn quiet" type="button" onclick={() => randomName(gender).then((n) => (name = n), fail)}
            >{t(lang, 'home.random')}</button
          >
        </div>
        <small>{t(lang, 'home.characterHint')}</small>
      </div>
      <div class="pair">
        <label class="field">
          {t(lang, 'who.gender')}
          <select bind:value={gender}>
            {#each GENDERS as g}<option value={g}>{label(lang, 'gender', g)}</option>{/each}
          </select>
        </label>
        <label class="field">{t(lang, 'who.age')}<input type="number" bind:value={age} min="1" max="9999" step="1" /></label>
      </div>
      <label class="field">
        {t(lang, 'who.personality')}
        <textarea bind:value={personality} rows="2" maxlength="4000" placeholder={t(lang, 'who.personalityHint')}></textarea>
      </label>
      <label class="field">
        {t(lang, 'who.past')}
        <textarea bind:value={past} rows="3" maxlength="4000" placeholder={t(lang, 'who.pastHint')}></textarea>
      </label>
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
            <Token {lang} name={g.character} colour={PLAYER} you />
            <span class="name">{g.title}</span>
            <span class="when">{t(lang, 'home.turns', { name: g.character, count: g.turns })}, {day(g.updated_at)}</span>
          </button>
        </li>
      {/each}
    </ul>
  {:else if games && !creating}
    <p>{t(lang, 'home.empty')}</p>
  {/if}
</main>
<aside><Diorama /></aside>
</div>

<style>
  .home {
    display: grid;
    grid-template-columns: minmax(0, 1fr) clamp(300px, 41vw, 760px);
    height: 100%;
  }
  .named {
    display: flex;
    gap: 10px;
  }
  .named .btn {
    flex: none;
  }
  aside {
    position: relative;
    border-left: 2px solid var(--ink);
  }
  main {
    display: grid;
    align-content: start;
    gap: 28px;
    padding: 40px;
    overflow: auto;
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
  .pair {
    display: grid;
    grid-template-columns: 2fr 1fr;
    gap: 20px;
  }
  small {
    font-size: 16px;
    color: var(--soft);
  }
  ul {
    display: grid;
    gap: 10px;
  }
  li button {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 1px 16px;
    align-items: center;
    width: 100%;
    padding: 4px 8px;
    border: 8px solid;
    border-image: url('../assets/ui/inset.png') 4 fill / 8px;
    image-rendering: pixelated;
    text-align: left;
    overflow-wrap: anywhere;
  }
  li button > :global(:first-child) {
    grid-row: span 2;
  }
  li button:hover {
    border-image-source: url('../assets/ui/felt.png');
  }
  .name {
    font: 700 25px/1.2 var(--serif);
  }
  .when {
    color: var(--soft);
  }
</style>
