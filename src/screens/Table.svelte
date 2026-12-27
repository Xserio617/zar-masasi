<script lang="ts">
  import { onDestroy, tick } from 'svelte'
  import Events from '../lib/Events.svelte'
  import RollDialog from '../lib/RollDialog.svelte'
  import Prose from '../lib/Prose.svelte'
  import Tokens from '../lib/Tokens.svelte'
  import MapBoard from '../lib/MapBoard.svelte'
  import Status from '../lib/Status.svelte'
  import Sheet from '../lib/Sheet.svelte'
  import {
    type GameEvent,
    type JournalEdit,
    type Lang,
    type PlayerView,
    type SavedTurn,
    codeOf,
    editJournal,
    openAdventure,
    takeTurn,
  } from '../lib/api'
  import { type Key, label, t } from '../lib/i18n'
  import { PACE, still } from '../lib/motion'

  let { lang, id, onhome }: { lang: Lang; id: number; onhome: () => void } = $props()

  interface Live {
    player: string
    narration: string
    events: GameEvent[]
  }
  const HINTS: [Key, Key][] = [
    ['table.look', 'table.lookText'],
    ['table.sense', 'table.senseText'],
    ['table.ask', 'table.askText'],
  ]

  let view = $state.raw<PlayerView>()
  let turns = $state.raw<SavedTurn[]>([])
  let live = $state<Live>()
  let text = $state('')
  let error = $state('')
  let failed = $state(false)
  /** The die waits for the player; everything after it waits as well. */
  let rolling = $state.raw<{ event: Extract<GameEvent, { type: 'check' | 'death_save' }>; done: () => void }>()
  let log = $state<HTMLElement>()
  let box = $state<HTMLTextAreaElement>()

  const life = $derived(view?.character.life)
  const over = $derived(life === 'dead' && !live)
  // A new map comes with everyone in place, so only steps on this one are shown.
  const moves = $derived(
    live && !live.events.some((e) => e.type === 'map_drawn') ? live.events.filter((e) => e.type === 'moved') : [],
  )
  const fresh = $derived(!turns.length && !live && !text && !failed)

  /** Loads the adventure. A turn left running is waited for, not offered again. */
  async function load() {
    try {
      const a = await openAdventure(id)
      if (gone) return
      view = a.view
      turns = a.turns
      live = a.running ? { player: a.pendingText ?? '', narration: '', events: [] } : undefined
      text = a.running ? '' : (a.pendingText ?? '')
      if (a.running) timer = setTimeout(load, 1000)
      follow(true)
    } catch (e) {
      error = codeOf(e)
      live = undefined
    }
  }
  let gone = false
  let timer: ReturnType<typeof setTimeout> | undefined
  onDestroy(() => {
    gone = true
    clearTimeout(timer)
  })
  load()

  /** Keeps the newest text in view, unless the player has scrolled up. */
  async function follow(always = false) {
    const near = !log || log.scrollHeight - log.scrollTop - log.clientHeight < 60
    await tick()
    if (log && (near || always)) log.scrollTop = log.scrollHeight
  }

  async function play(input: string) {
    if (live || !input.trim()) return
    const now: Live = $state({ player: input.trim(), narration: '', events: [] })
    live = now
    error = ''
    failed = false
    follow(true)
    let told = Promise.resolve()
    /** When everyone will have arrived. */
    let walked = 0
    try {
      const done = await takeTurn(id, input, (m) => {
        told = told.then(async () => {
          if (m.kind === 'game' && (m.event.type === 'check' || m.event.type === 'death_save')) await roll(m.event)
          if (failed) return
          if (m.kind === 'text') now.narration += m.text
          else now.events.push(m.event)
          if (m.kind === 'game' && m.event.type === 'moved')
            walked = Math.max(walked, performance.now()) + m.event.path.length * PACE
          follow()
        })
      })
      await told
      // The new map would cut a walk short.
      await new Promise((r) => setTimeout(r, still || !moves.length ? 0 : walked - performance.now()))
      view = done.view
      turns = [...turns, done.turn]
      text = ''
    } catch (e) {
      error = codeOf(e)
      failed = true
      rolling?.done()
      text = input
      // What the failed turn took is counted as well.
      live = undefined
      openAdventure(id).then(
        (a) => {
          if (!live) view = a.view
        },
        () => {},
      )
    }
    live = undefined
    await follow()
    box?.focus()
  }

  /** Resolves once the player has rolled and seen the result. */
  function roll(event: Extract<GameEvent, { type: 'check' | 'death_save' }>) {
    return new Promise<void>((resolve) => {
      if (failed) return resolve()
      rolling = {
        event,
        done: () => {
          rolling = undefined
          resolve()
        },
      }
    })
  }

  /** Resolves to whether the change was saved. */
  async function edit(change: JournalEdit) {
    error = ''
    try {
      view = await editJournal(id, change)
      return true
    } catch (e) {
      error = codeOf(e)
      return false
    }
  }

  function key(e: KeyboardEvent) {
    if (e.key !== 'Enter' || e.shiftKey || e.isComposing) return
    e.preventDefault()
    play(text)
  }
  function hint(start: Key) {
    text = t(lang, start)
    box?.focus()
  }
</script>

{#snippet passage(p: Live, now = false)}
  {#each p.events as e}
    {#if e.type === 'scene_changed'}<h2>{e.title}</h2>{/if}
  {/each}
  <p class="you"><Prose text={p.player} /></p>
  <Events {lang} events={p.events} things={view?.character.story_items ?? []} />
  {#each p.narration.split(/\n\s*\n/).filter((s) => s.trim()) as part}<p class="told"><Prose
        text={part}
        events={p.events}
        live={now}
      /></p>{/each}
{/snippet}

{#if !view}
  {#if error}
    <main class="lost">
      <p class="error" role="alert">{label(lang, 'error', error)}</p>
      <button class="btn" onclick={onhome}>{t(lang, 'table.home')}</button>
    </main>
  {/if}
{:else}
  {#if rolling}<RollDialog {lang} event={rolling.event} ondone={rolling.done} />{/if}
  <div class="table" inert={!!rolling}>
    <main>
      {#if !over}<nav><button onclick={onhome}>{t(lang, 'table.home')}</button></nav>{/if}
      <div class="story" role="log" aria-busy={!!live} bind:this={log}>
        {#each turns as turn (turn.no)}{@render passage(turn)}{/each}
        {#if live}
          {@render passage(live, true)}
          {#if !live.narration}<p class="waiting">{t(lang, 'table.waiting')}</p>{/if}
        {/if}
        {#if fresh}
          <div class="begin">
            <p>{t(lang, 'table.beginNote')}</p>
            <button class="btn" onclick={() => play(t(lang, 'table.beginText'))}>{t(lang, 'table.begin')}</button>
          </div>
        {/if}
      </div>
      <div class="say">
        {#if error}
          <div class="error" role="alert">
            {label(lang, 'error', error)}
            {#if failed}
              <button class="btn quiet" onclick={() => play(text)}>{t(lang, 'table.retry')}</button>
            {/if}
          </div>
        {/if}
        {#if over}
          <div class="end">
            <p>{t(lang, 'table.dead', { name: view.character.name })}</p>
            <button class="btn" onclick={onhome}>{t(lang, 'table.home')}</button>
          </div>
        {:else}
          {#if life !== 'awake' && !live}<p>{t(lang, 'table.down')}</p>{/if}
          <div class="box">
            <textarea
              bind:this={box}
              bind:value={text}
              rows="2"
              maxlength="4000"
              readonly={!!live}
              aria-label={t(lang, 'table.input')}
              placeholder={t(lang, 'table.input')}
              onkeydown={key}
            ></textarea>
            <button class="btn" disabled={!!live} onclick={() => play(text)}>{t(lang, 'table.send')}</button>
          </div>
          <div class="hints">
            {#each HINTS as [name, start]}
              <button disabled={!!live} onclick={() => hint(start)}>{t(lang, name)}</button>
            {/each}
            <Tokens {lang} last={turns.at(-1)?.usage ?? null} total={view.usage} />
          </div>
        {/if}
      </div>
    </main>
    <aside>
      <div class="place">
      {#if view.map}
        <MapBoard {lang} map={view.map} player={view.character.name} {moves} />
      {:else}
        <p class="nomap">{t(lang, 'map.none')}</p>
      {/if}
      </div>
      <Status {lang} character={view.character} />
      <Sheet {lang} {view} busy={!!live} onedit={edit} />
    </aside>
  </div>
{/if}

<style>
  .lost {
    display: grid;
    justify-items: start;
    gap: 20px;
    padding: 56px;
  }
  .table {
    display: grid;
    grid-template-columns: minmax(0, 1fr) clamp(380px, 41vw, 760px);
    height: 100%;
  }
  main {
    /* On a wide screen the text stays readable and in the middle. */
    --side: max(40px, (100% - 760px) / 2);
  }
  main,
  aside {
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  aside {
    border-left: 2px solid var(--ink);
    background: var(--deep);
  }
  .place {
    margin: 10px 10px 8px;
    border: 14px solid;
    border-image: url('../assets/ui/rim.png') 7 / 14px;
    background: #0a1612 content-box;
    image-rendering: pixelated;
  }
  nav {
    padding: 12px var(--side) 0;
  }
  nav button,
  .hints button {
    padding: 4px 0;
    color: var(--soft);
    text-decoration: underline;
    text-decoration-thickness: 1px;
    text-underline-offset: 3px;
  }
  nav button:hover,
  .hints button:hover:enabled {
    color: var(--bone);
  }
  .story {
    flex: 1;
    overflow: auto;
    padding: 20px var(--side);
    font: 20px/1.55 var(--serif);
    overflow-wrap: anywhere;
  }
  .story > :global(*) {
    max-width: 64ch;
  }
  h2 {
    margin: 28px 0 14px;
    font-size: 34px;
    font-weight: 800;
  }
  .told {
    white-space: pre-line;
  }
  .told + .told {
    margin-top: 0.8em;
  }
  .you {
    margin: 22px 0;
    padding: 2px 0 2px 16px;
    border-left: 4px solid var(--brass);
    color: #f3dfae;
    font-family: var(--sans);
    white-space: pre-line;
  }
  .waiting {
    color: var(--soft);
  }
  .begin {
    display: grid;
    justify-items: start;
    gap: 16px;
    padding-top: 12vh;
  }
  .say {
    display: grid;
    gap: 8px;
    padding: 12px var(--side) 16px;
  }
  .error,
  .end {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 20px;
  }
  .box {
    display: flex;
    align-items: stretch;
    gap: 12px;
  }
  textarea {
    resize: none;
  }
  .hints {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
  }
  .hints button:disabled {
    color: var(--soft);
    cursor: default;
  }
  .nomap {
    display: grid;
    place-items: center;
    aspect-ratio: 20 / 14;
    padding: 24px;
    text-align: center;
  }
</style>
