<script lang="ts">
  import type { Ability, JournalEdit, Lang, PlayerView } from './api'
  import { label, t } from './i18n'
  import { sheet, tileAt } from './tiles'

  interface Props {
    lang: Lang
    view: PlayerView
    busy: boolean
    /** Resolves to whether the change was saved. */
    onedit: (edit: JournalEdit) => Promise<boolean>
  }
  type Entry = { target: 'fact'; id: number } | { target: 'chapter'; last_turn: number }
  let { lang, view, busy, onedit }: Props = $props()

  const TABS = ['bag', 'character', 'people', 'journal'] as const
  const ABILITIES: Ability[] = ['str', 'dex', 'con', 'int', 'wis', 'cha']
  let tab = $state<(typeof TABS)[number]>('bag')

  let editing = $state<Entry>()
  let draft = $state('')
  let saving = $state(false)

  const c = $derived(view.character)
  const number = $derived(new Intl.NumberFormat(lang))
  const modifier = (score: number) => {
    const m = Math.floor((score - 10) / 2)
    return m < 0 ? `−${-m}` : `+${m}`
  }
  const icon = (kind: string) => {
    const at = tileAt(kind)
    return at && `background-image:url("${sheet}");background-position:${-2 * at[0]}px ${-2 * at[1]}px`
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
<div class="panel" id="panel" role="tabpanel" aria-labelledby="tab-{tab}">
  {#if tab === 'bag'}
    <ul class="bag">
      {#each c.items as item}
        <li>
          <div class="slot">
            <i style={icon(item.kind)}></i>
            {#if item.count > 1}<b>{item.count}</b>{/if}
          </div>
          {label(lang, 'tile', item.kind)}
        </li>
      {/each}
    </ul>
    {#if c.story_items.length}
      <ul class="lines things">
        {#each c.story_items as item (item.name)}
          <li>
            <i class="icon" style={icon('story_item')}></i>
            <div><b>{item.name}</b><p>{item.note}</p></div>
          </li>
        {/each}
      </ul>
    {:else if !c.items.length}
      <p>{t(lang, 'bag.empty')}</p>
    {/if}
  {:else if tab === 'character'}
    <h2>{c.name}</h2>
    <p>{t(lang, 'sheet.class', { level: c.level })}</p>
    <div class="vitals">
      <div>
        <b>{c.hp}</b> / {c.max_hp}
        {t(lang, 'sheet.hp')}
        <div class="bar"><i style:width="{(100 * c.hp) / c.max_hp}%"></i></div>
      </div>
      <div><b>{c.ac}</b> {t(lang, 'sheet.ac')}</div>
    </div>
    {#if typeof c.life === 'object'}
      <p class="life">{t(lang, 'sheet.dying', c.life.dying)}</p>
    {:else if c.life === 'stable'}
      <p class="life">{t(lang, 'sheet.stable')}</p>
    {/if}
    <div class="scores">
      {#each ABILITIES as a}
        <span title={label(lang, 'ability', a)}><b>{modifier(c.abilities[a])}</b>{label(lang, 'short', a)}</span>
      {/each}
    </div>
    <h3>{t(lang, 'sheet.skills')}</h3>
    <p>{c.skills.map((s) => label(lang, 'skill', s)).join(', ')}</p>
    <p class="usage">
      {t(lang, 'sheet.usage', {
        input: number.format(view.usage.input_tokens),
        output: number.format(view.usage.output_tokens),
      })}
    </p>
  {:else if tab === 'people'}
    <ul class="lines">
      {#each view.npcs as n (n.name)}
        <li>
          <b>{n.name}</b>{#if !n.alive}&nbsp;({t(lang, 'people.dead')}){/if}
          <p>{[n.place, n.attitude, n.note].filter((s) => s.trim()).map((s) => s.replace(/\.$/, '')).join('. ')}</p>
        </li>
      {:else}
        <li>{t(lang, 'people.empty')}</li>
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
  .tabs {
    display: flex;
    padding: 0 10px;
    border-bottom: 1px solid var(--line);
  }
  .tabs button {
    padding: 11px 13px 9px;
    border-bottom: 3px solid transparent;
    color: var(--soft);
  }
  .tabs button:focus-visible {
    outline-offset: -3px;
  }
  .tabs [aria-selected='true'] {
    border-color: var(--brass);
    color: var(--bone);
    font-weight: 700;
  }
  .panel {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 18px 22px;
    overflow-wrap: anywhere;
  }
  h3 {
    margin: 20px 0 4px;
  }
  .bag {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(88px, 1fr));
    gap: 14px 10px;
  }
  .bag li {
    font-size: 16px;
    line-height: 1.2;
    text-align: center;
  }
  .slot {
    position: relative;
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    margin-bottom: 5px;
    border-radius: var(--radius);
    background: var(--walnut);
    box-shadow: inset 0 3px 8px #1b0d06;
  }
  .slot i,
  .icon {
    width: 64px;
    height: 64px;
    background-size: 512px 384px;
    image-rendering: pixelated;
  }
  .slot b {
    position: absolute;
    right: 7px;
    bottom: 3px;
  }
  .vitals {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: end;
    gap: 20px;
    margin: 12px 0 18px;
  }
  .vitals b {
    font-size: 32px;
    line-height: 1;
  }
  .bar {
    height: 10px;
    margin-top: 7px;
    border-radius: 5px;
    background: var(--felt);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--wine);
  }
  .life {
    margin-bottom: 16px;
    font-weight: 700;
  }
  .scores {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    text-align: center;
  }
  .scores b {
    display: block;
    font-size: 21px;
  }
  .usage {
    margin-top: 20px;
    color: var(--soft);
    font-size: 16px;
  }
  .scene {
    margin-bottom: 16px;
  }
  .lines {
    display: grid;
    gap: 12px;
  }
  .things {
    margin-top: 18px;
  }
  .things li {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .icon {
    flex: none;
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
