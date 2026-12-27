<script lang="ts">
  import Hero from './Hero.svelte'
  import Icon from './Icon.svelte'
  import type { Character, GameEvent, Lang } from './api'
  import { SLOTS, TWO_HANDED, type Slot, slotOf } from './gear'
  import { label, t } from './i18n'

  interface Props {
    lang: Lang
    character: Character
    /** What happened last, to point out what is new. */
    events?: GameEvent[]
    busy?: boolean
    onwear: (item: string, on: boolean) => Promise<boolean>
  }
  let { lang, character, events = [], busy = false, onwear }: Props = $props()

  interface Thing {
    /** The name on record. */
    id: string
    icon: string
    name: string
    count: number
    sort: string
    about: string
    slot?: Slot
  }
  const CELL = 60
  const GAP = 5
  const ROWS = 4
  const LEFT: Slot[] = ['head', 'neck', 'body', 'main_hand']
  const RIGHT: Slot[] = ['back', 'ring', 'belt', 'off_hand']

  const all = $derived<Thing[]>([
    ...character.items
      .filter((i) => i.kind !== 'gold')
      .map(({ kind, count }) => ({
        id: kind,
        icon: kind,
        name: label(lang, 'tile', kind),
        count,
        sort: label(lang, 'sort', kind),
        about: label(lang, 'about', kind),
        slot: slotOf(kind),
      })),
    ...character.story_items.map(({ name, note, icon }) => ({
      id: name,
      icon: `thing_${icon}`,
      name,
      count: 1,
      sort: label(lang, 'tile', `thing_${icon}`),
      about: note.trim() || t(lang, 'bag.noNote'),
      slot: slotOf(`thing_${icon}`),
    })),
  ])
  const inSlot = (slot: Slot) => {
    const item = character.worn.find((w) => w.slot === slot)?.item
    return all.find((i) => i.id === item)
  }
  /** What the other hand holds as well. */
  const both = $derived(character.worn.find((w) => TWO_HANDED.includes(w.item))?.item)
  const worn = (thing: Thing) => character.worn.some((w) => w.item === thing.id)
  const stowed = $derived(all.filter((i) => !worn(i)))
  const fresh = $derived(new Set(events.flatMap((e) => (e.type === 'item_gained' ? [e.item] : []))))

  let width = $state(0)
  const columns = $derived(Math.max(1, Math.floor((width + GAP) / (CELL + GAP))))
  const blank = $derived(Math.max(ROWS, Math.ceil(stowed.length / columns)) * columns - stowed.length)

  /** The card of what was picked stays; the one of what is pointed at goes with the pointer. */
  let picked = $state('')
  let over = $state('')
  let spot = $state('')
  let home = $state<HTMLElement>()
  const shown = $derived(over || picked)
  const aim = $derived(all.find((i) => i.id === shown)?.slot)

  const CARD = 290
  function place(e: Event) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect()
    const left = Math.min(Math.max(8, r.left + r.width / 2 - CARD / 2), innerWidth - CARD - 8)
    spot = `left:${left}px;` + (r.top > 250 ? `bottom:${innerHeight - r.top + 6}px` : `top:${r.bottom + 6}px`)
  }
  function point(e: Event, thing: Thing) {
    if (picked) return
    over = thing.id
    place(e)
  }
  function pick(e: Event, thing: Thing) {
    over = ''
    picked = picked === thing.id ? '' : thing.id
    place(e)
  }
  async function wear(thing: Thing) {
    if (busy || !thing.slot) return
    picked = over = ''
    await onwear(thing.id, !worn(thing))
  }
  function away(e: PointerEvent) {
    if (picked && !home?.contains((e.target as Element).closest('li'))) picked = ''
  }
</script>

<svelte:window
  onpointerdown={away}
  onresize={() => (picked = over = '')}
  onkeydown={(e) => e.key === 'Escape' && (picked = over = '')}
/>

{#snippet item(thing: Thing)}
  <button
    class={['cell', { fresh: fresh.has(thing.id) }]}
    aria-expanded={picked === thing.id}
    aria-label={thing.count > 1 ? t(lang, 'bag.count', { name: thing.name, count: thing.count }) : thing.name}
    onpointerenter={(e) => point(e, thing)}
    onpointerleave={() => (over = '')}
    onclick={(e) => pick(e, thing)}
    ondblclick={() => wear(thing)}
  >
    <Icon name={thing.icon} />
    {#if thing.count > 1}<b aria-hidden="true">{thing.count}</b>{/if}
  </button>
  {#if shown === thing.id}
    <div class={['card', { held: picked === thing.id }]} role="group" aria-label={thing.name} style={spot}>
      <h2>{thing.name}</h2>
      <p class="sort">{thing.sort}{#if thing.count > 1}, {t(lang, 'bag.pile', { count: thing.count })}{/if}</p>
      <p>{thing.about}</p>
      {#if picked === thing.id && thing.slot}
        <button class="btn" disabled={busy} onclick={() => wear(thing)}
          >{t(lang, worn(thing) ? 'bag.takeOff' : 'bag.putOn')}</button
        >
      {/if}
    </div>
  {/if}
{/snippet}

{#snippet column(slots: Slot[])}
  {#each slots.map((slot) => ({ slot, thing: inSlot(slot) })) as { slot, thing } (slot)}
    <li class={{ aim: aim === slot }}>
      {#if thing}
        {@render item(thing)}
      {:else}
        <div class="cell" title={t(lang, `slot.${slot}`)}>
          {#if slot === 'off_hand' && both}
            <span class="both"><Icon name={both} /></span>
          {:else}
            <span class="none"><Icon name={SLOTS[slot]} /></span>
          {/if}
        </div>
      {/if}
    </li>
  {/each}
{/snippet}

<div class="bag" bind:this={home}>
  <ul class="worn" aria-label={t(lang, 'bag.worn')}>
    {@render column(LEFT)}
    {@render column(RIGHT)}
    <li class="hero" role="presentation"><Hero {character} /></li>
  </ul>
  <div class="stowed" bind:clientWidth={width}>
    <ul style:grid-template-columns="repeat({columns}, {CELL}px)" aria-label={t(lang, 'tab.bag')}>
      {#each stowed as thing (thing.id)}<li>{@render item(thing)}</li>{/each}
      {#each { length: blank } as _}<li class="cell blank" aria-hidden="true"></li>{/each}
    </ul>
    {#if !all.length}<p>{t(lang, 'bag.empty')}</p>{/if}
  </div>
</div>

<style>
  .bag {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 18px;
    height: 100%;
    overflow: auto;
    padding: 14px 18px;
  }
  .worn {
    display: grid;
    grid-auto-flow: column;
    grid-template-rows: repeat(4, 60px);
    grid-template-columns: 60px 144px 60px;
    gap: 5px;
    align-content: start;
  }
  .worn li:nth-child(-n + 4) {
    grid-column: 1;
  }
  .worn li {
    grid-column: 3;
  }
  .worn .hero {
    grid-row: 1 / 5;
    grid-column: 2;
    align-self: end;
  }
  .stowed ul {
    display: grid;
    gap: 5px;
    grid-auto-rows: 60px;
  }
  .stowed p {
    padding-top: 14px;
  }
  li {
    min-width: 0;
  }
  .cell {
    position: relative;
    display: grid;
    place-items: center;
    width: 60px;
    height: 60px;
    padding: 0;
    border: 10px solid;
    border-image: url('../assets/ui/slot.png') 5 fill / 10px;
    image-rendering: pixelated;
  }
  .blank {
    opacity: 0.45;
  }
  .cell > :global(i),
  .cell > span {
    margin: -12px;
  }
  .none {
    filter: brightness(0) invert(0.75);
    opacity: 0.16;
  }
  .both {
    opacity: 0.35;
  }
  button.cell:hover > :global(i) {
    filter: brightness(1.18);
  }
  .worn button.cell,
  .aim .cell,
  [aria-expanded='true'] {
    border-image-source: url('../assets/ui/slot-on.png');
  }
  /* Came in during the last turn. */
  .fresh::after {
    content: '';
    position: absolute;
    top: -5px;
    right: -5px;
    width: 10px;
    height: 10px;
    border: 2px solid var(--ink);
    background: var(--brass);
  }
  b {
    position: absolute;
    right: -4px;
    bottom: -6px;
    font-size: 19px;
    line-height: 1;
    text-shadow:
      2px 0 var(--ink),
      -2px 0 var(--ink),
      0 2px var(--ink),
      0 -2px var(--ink);
  }
  .card {
    position: fixed;
    z-index: 5;
    display: grid;
    gap: 4px;
    width: 290px;
    padding: 4px 8px 6px;
    border: 14px solid;
    border-image: url('../assets/ui/tray.png') 7 fill / 14px;
    image-rendering: pixelated;
    overflow-wrap: anywhere;
    pointer-events: none;
  }
  .held {
    pointer-events: auto;
  }
  .card h2 {
    font-size: 23px;
  }
  .sort {
    color: var(--brass);
  }
  .card .btn {
    justify-self: start;
    margin-top: 6px;
  }
</style>
