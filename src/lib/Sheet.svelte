<script lang="ts">
  import Bag from './Bag.svelte'
  import Bond from './Bond.svelte'
  import Token from './Token.svelte'
  import type { Ability, GameEvent, JournalEdit, Lang, PlayerView } from './api'
  import { label, t } from './i18n'
  import { DEAD, colourOf } from './people'

  interface Props {
    lang: Lang
    view: PlayerView
    /** What happened in the last turn. */
    events: GameEvent[]
    busy: boolean
    /** Resolves to whether the change was saved. */
    onedit: (edit: JournalEdit) => Promise<boolean>
    onwear: (item: string, on: boolean) => Promise<boolean>
  }
  type Entry = { target: 'fact'; id: number } | { target: 'chapter'; last_turn: number }
  let { lang, view, events, busy, onedit, onwear }: Props = $props()

  const TABS = ['bag', 'character', 'people', 'journal'] as const
  const ABILITIES: Ability[] = ['str', 'dex', 'con', 'int', 'wis', 'cha']
  let tab = $state<(typeof TABS)[number]>('bag')

  let editing = $state<Entry>()
  let draft = $state('')
  let saving = $state(false)

  const c = $derived(view.character)
  /** Everybody met who does not travel along. */
  const others = $derived(view.npcs.filter((n) => !view.party.some((p) => p.character.name === n.name)))
  const bondOf = (name: string) => view.npcs.find((n) => n.name === name)?.bond
  const who = $derived([
    ...(c.about.gender === 'open' ? [] : [label(lang, 'gender', c.about.gender).toLocaleLowerCase(lang)]),
    ...(c.about.age === null ? [] : [t(lang, 'sheet.age', { age: c.about.age })]),
  ])
  const modifier = (score: number) => {
    const m = Math.floor((score - 10) / 2)
    return m < 0 ? `−${-m}` : `+${m}`
  }
  const same = (a: Entry, b?: Entry) => JSON.stringify(a) === JSON.stringify(b)
  // Closed records sink below the ones that still matter.
  const facts = $derived([...view.facts].sort((a, b) => Number(b.open) - Number(a.open) || b.turn - a.turn))

  function edit(entry: Entry, text: string) {
    editing = entry
    draft = text
  }
  async function submit(entry: Entry, text: string | null) {
    if (saving || busy) return
    saving = true
    if (await onedit({ ...entry, text })) editing = undefined
    saving = false
  }
  function arrows(e: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key]
    if (!step) return
    tab = TABS[(TABS.indexOf(tab) + step + TABS.length) % TABS.length]
    document.getElementById(`tab-${tab}`)?.focus()
  }
</script>

{#snippet entry(at: Entry, text: string, note: string)}
  <li>
    {#if same(at, editing)}
      <textarea rows="4" maxlength="4000" aria-label={t(lang, 'journal.entry')} bind:value={draft}></textarea>
      <div class="actions">
        <button class="btn" disabled={busy || saving || !draft.trim()} onclick={() => submit(at, draft)}
          >{t(lang, 'journal.save')}</button
        >
        <button class="btn quiet" onclick={() => (editing = undefined)}>{t(lang, 'journal.cancel')}</button>
        <button class="btn quiet" disabled={busy || saving} onclick={() => submit(at, null)}
          >{t(lang, 'journal.delete')}</button
        >
      </div>
    {:else}
      <p>{text}</p>
      <div class="about">
        <span>{note}</span>
        <button disabled={busy} aria-label="{t(lang, 'journal.edit')}: {text}" onclick={() => edit(at, text)}
          >{t(lang, 'journal.edit')}</button
        >
      </div>
    {/if}
  </li>
{/snippet}

<div class="tabs" role="tablist">
  {#each TABS as name}
    <button
      role="tab"
      id="tab-{name}"
      aria-selected={tab === name}
      aria-controls="panel"
      tabindex={tab === name ? 0 : -1}
      onclick={() => (tab = name)}
      onkeydown={arrows}>{t(lang, `tab.${name}`)}</button
    >
  {/each}
</div>
<div class={['panel', { bare: tab === 'bag' }]} id="panel" role="tabpanel" aria-labelledby="tab-{tab}">
  {#if tab === 'bag'}
    <Bag {lang} character={c} {events} {busy} {onwear} />
  {:else if tab === 'character'}
    <h2>{c.name}</h2>
    <p>{[t(lang, 'sheet.class', { level: c.level, species: label(lang, 'species', c.species), name: label(lang, 'class', c.class) }), ...who].join(', ')}</p>
    {#if typeof c.life === 'object'}
      <p class="life">{t(lang, 'sheet.dying', c.life.dying)}</p>
    {:else if c.life === 'stable'}
      <p class="life">{t(lang, 'sheet.stable')}</p>
    {/if}
    <div class="scores">
      {#each ABILITIES as a}
        <div title={label(lang, 'ability', a)}>
          <b>{modifier(c.abilities[a])}</b>{label(lang, 'short', a)}<small>{c.abilities[a]}</small>
        </div>
      {/each}
    </div>
    <h3>{t(lang, 'sheet.skills')}</h3>
    <p>{c.skills.map((s) => label(lang, 'skill', s)).join(', ')}</p>
    {#if c.level > 2}
      <h3>{t(lang, 'sheet.path')}</h3>
      <p>{label(lang, 'path', c.class)}. {label(lang, 'pathNote', c.class)}.</p>
    {/if}
    {#if label(lang, 'magic', c.class)}
      <h3>{t(lang, 'sheet.magic')}</h3>
      <p>{label(lang, 'magic', c.class)}</p>
    {/if}
    {#each ['personality', 'past'] as const as part}
      {#if c.about[part]}
        <h3>{t(lang, `who.${part}`)}</h3>
        <p class="about-text">{c.about[part]}</p>
      {/if}
    {/each}
  {:else if tab === 'people'}
    <ul class="lines people">
      {#each view.party as p (p.character.name)}
        {const f = $derived(p.character)}
        {const bond = $derived(bondOf(f.name))}
        <li>
          <Token {lang} name={f.name} colour={colourOf(f.name)} friend />
          <div>
            <b>{f.name}</b>
            <p>{t(lang, 'party.class', { species: label(lang, 'species', f.species), name: label(lang, 'class', f.class), level: f.level, ac: f.ac })}</p>
            {#if bond}<Bond {lang} {bond} />{/if}
            <p class="manner">{p.manner[0]?.toLocaleUpperCase(lang)}{p.manner.slice(1)}.</p>
            {#each p.told as part}<p>{part}</p>{/each}
            {#if p.more}<p class="manner">{t(lang, p.told.length ? 'party.more' : 'party.silent')}</p>{/if}
          </div>
        </li>
      {/each}
      {#each others as n (n.name)}
        <li>
          <Token {lang} name={n.name} colour={n.alive ? colourOf(n.name) : DEAD} />
          <div>
          <b>{n.name}</b>{#if !n.alive}&nbsp;({t(lang, 'people.dead')}){/if}
          <p>{[n.place, n.attitude, n.note].filter((s) => s.trim()).map((s) => s.replace(/\.$/, '')).join('. ')}</p>
          {#if n.alive}<Bond {lang} bond={n.bond} />{/if}
          </div>
        </li>
      {:else}
        {#if !view.party.length}<li>{t(lang, 'people.empty')}</li>{/if}
      {/each}
    </ul>
  {:else}
    {#if view.scene.title}
      <h2>{view.scene.title}</h2>
      <p class="scene">{view.scene.description}</p>
    {/if}
    {#if facts.length}
      <h3>{t(lang, 'journal.facts')}</h3>
      <ul class="lines">
        {#each facts as f (f.id)}
          {@render entry(
            { target: 'fact', id: f.id },
            f.text,
            t(lang, f.open ? 'journal.open' : 'journal.closed', { kind: label(lang, 'fact', f.kind), turn: f.turn }),
          )}
        {/each}
      </ul>
    {/if}
    {#if view.revealed.length}
      <h3>{t(lang, 'journal.learned')}</h3>
      <ul class="lines">
        {#each view.revealed as fact}<li>{fact}</li>{/each}
      </ul>
    {/if}
    {#if view.chapters.length}
      <h3>{t(lang, 'journal.chapters')}</h3>
      <ul class="lines">
        {#each view.chapters as chapter (chapter.last_turn)}
          {@render entry(
            { target: 'chapter', last_turn: chapter.last_turn },
            chapter.text,
            t(lang, 'journal.until', { turn: chapter.last_turn }),
          )}
        {/each}
      </ul>
    {/if}
    {#if !facts.length && !view.revealed.length && !view.chapters.length}
      <p>{t(lang, 'journal.empty')}</p>
    {/if}
  {/if}
</div>

<style>
  .about-text {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  .tabs {
    display: flex;
    gap: 4px;
    padding: 0 14px;
    border-bottom: 2px solid var(--ink);
  }
  .tabs button {
    margin-bottom: -2px;
    padding: 7px 14px 8px;
    border: 2px solid transparent;
    border-bottom: 0;
    color: var(--soft);
  }
  .tabs button:hover {
    color: var(--bone);
  }
  .tabs button:focus-visible {
    outline-offset: -3px;
  }
  .tabs [aria-selected='true'] {
    border-color: var(--ink);
    background: var(--panel);
    box-shadow: inset 0 3px var(--brass);
    color: var(--bone);
    font-weight: 700;
  }
  .panel {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 16px 18px;
    background: var(--panel);
    overflow-wrap: anywhere;
  }
  h3 {
    margin: 20px 0 4px;
  }
  .bare {
    padding: 0;
    overflow: hidden;
  }
  .life {
    margin-top: 12px;
    font-weight: 700;
  }
  .scores {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: 6px;
    margin-top: 14px;
  }
  .scores div {
    display: grid;
    justify-items: center;
    border: 10px solid;
    border-image: url('../assets/ui/slot.png') 5 fill / 10px;
    image-rendering: pixelated;
    font-size: 16px;
    line-height: 1.15;
  }
  .scores b {
    font: 700 25px/1.1 var(--serif);
    font-variant-numeric: lining-nums;
  }
  small {
    color: var(--soft);
    font-size: 15px;
  }
  .manner {
    color: var(--soft);
  }
  .scene {
    margin-bottom: 16px;
  }
  .lines {
    display: grid;
    gap: 12px;
  }
  .people li {
    display: flex;
    gap: 12px;
  }
  .people li > div {
    flex: 1;
    min-width: 0;
  }
  .lines li + li {
    padding-top: 12px;
    border-top: 1px solid var(--line);
  }
  .panel h3 {
    margin-bottom: 8px;
  }
  .about,
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
  }
  .about {
    font-size: 16px;
    color: var(--soft);
  }
  .about button {
    padding: 0;
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .about button:disabled {
    text-decoration: none;
    cursor: default;
  }
  .actions {
    margin-top: 8px;
  }
</style>
