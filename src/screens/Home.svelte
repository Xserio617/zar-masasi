<script lang="ts">
  import Diorama from '../lib/Diorama.svelte'
  import Token from '../lib/Token.svelte'
  import { PLAYER } from '../lib/people'
  import Hero from '../lib/Hero.svelte'
  import Icon from '../lib/Icon.svelte'
  import {
    type AdventureInfo,
    type Character,
    type Class,
    type Gender,
    type Lang,
    type Species,
    codeOf,
    createAdventure,
    listAdventures,
    newCharacter,
    randomName,
  } from '../lib/api'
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
  const CLASSES: Class[] = ['Fighter', 'Rogue', 'Wizard', 'Cleric']
  const SPECIES: Species[] = ['Human', 'Elf', 'Dwarf', 'Halfling']
  let chosen = $state<Class>('Fighter')
  let species = $state<Species>('Human')
  /** What the chosen character starts as. */
  let start = $state<Character>()
  let personality = $state('')
  let past = $state('')
  let error = $state('')

  const fail = (e: unknown) => (error = codeOf(e))
  listAdventures().then((list) => (games = list), fail)

  $effect(() => {
    if (!creating) return
    let current = true
    newCharacter(species, chosen).then((c) => current && (start = c), fail)
    return () => (current = false)
  })
  const gold = $derived(start?.items.find((i) => i.kind === 'gold')?.count ?? 0)

  const day = (ms: number) => new Intl.DateTimeFormat(lang, { dateStyle: 'medium', timeStyle: 'short' }).format(ms)

  async function create(e: SubmitEvent) {
    e.preventDefault()
    if (busy) return
    busy = true
    error = ''
    const about = { gender, age: age ?? null, personality, past }
    await createAdventure({ title, premise, characterName: name, species, class: chosen, about }).then(onopen, fail)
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
      </div>
      <fieldset>
        <legend>{t(lang, 'home.class')}</legend>
        <div class="choices">
          {#each CLASSES as c}
            <label class="choice">
              <input type="radio" name="class" value={c} bind:group={chosen} />
              <b>{label(lang, 'class', c)}</b>
              <span>{label(lang, 'role', c)}</span>
            </label>
          {/each}
        </div>
      </fieldset>
      <fieldset>
        <legend>{t(lang, 'home.species')}</legend>
        <div class="choices">
          {#each SPECIES as s}
            <label class="choice">
              <input type="radio" name="species" value={s} bind:group={species} />
              <b>{label(lang, 'species', s)}</b>
              <span>{label(lang, 'trait', s)}</span>
            </label>
          {/each}
        </div>
      </fieldset>
      {#if start}
        <section class="start" aria-label={t(lang, 'home.start')}>
          <Hero character={start} />
          <div>
            <h2>{t(lang, 'home.start')}</h2>
            <p>{t(lang, 'home.stats', { hp: start.max_hp, ac: start.ac, gold })}</p>
            <ul class="gear">
              {#each start.items.filter((i) => i.kind !== 'gold') as item (item.kind)}
                <li>
                  <Icon name={item.kind} scale={1} />{label(lang, 'tile', item.kind)}{item.count > 1 ? ` ×${item.count}` : ''}
                </li>
              {/each}
            </ul>
            {#if label(lang, 'magic', chosen)}<p>{t(lang, 'sheet.magic')}: {label(lang, 'magic', chosen)}</p>{/if}
          </div>
        </section>
      {/if}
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
    <ul class="games">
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
  fieldset {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend {
    margin-bottom: 6px;
    padding: 0;
  }
  .choices {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .choice {
    display: grid;
    align-content: start;
    padding: 2px 8px 4px;
    border: 8px solid;
    border-image: url('../assets/ui/inset.png') 4 fill / 8px;
    image-rendering: pixelated;
    cursor: pointer;
  }
  .choice:hover,
  .choice:has(:checked) {
    border-image-source: url('../assets/ui/felt.png');
  }
  .choice:has(:checked) {
    outline: 2px solid var(--brass);
  }
  .choice:has(:focus-visible) {
    outline: 3px solid var(--bone);
    outline-offset: 2px;
  }
  .choice input {
    position: absolute;
    width: 1px;
    height: 1px;
    opacity: 0;
  }
  .choice b {
    font: 700 21px/1.3 var(--serif);
  }
  .choice span {
    font-size: 16px;
    line-height: 1.3;
    color: var(--soft);
  }
  .start {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 24px;
    align-items: center;
  }
  .start h2 {
    font: 700 23px/1.2 var(--serif);
  }
  .gear {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 16px;
    margin: 8px 0;
  }
  .gear li {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .games {
    display: grid;
    gap: 10px;
  }
  .games button {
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
  .games button > :global(:first-child) {
    grid-row: span 2;
  }
  .games button:hover {
    border-image-source: url('../assets/ui/felt.png');
  }
  .name {
    font: 700 25px/1.2 var(--serif);
  }
  .when {
    color: var(--soft);
  }
</style>
