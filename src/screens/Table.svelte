<script lang="ts">
  import { onDestroy, tick } from 'svelte'
  import Arrival from '../lib/Arrival.svelte'
  import Fight from '../lib/Fight.svelte'
  import Events from '../lib/Events.svelte'
  import RollDialog from '../lib/RollDialog.svelte'
  import Feat, { type Deed, deedOf } from '../lib/Feat.svelte'
  import Prose from '../lib/Prose.svelte'
  import Tokens from '../lib/Tokens.svelte'
  import MapBoard from '../lib/MapBoard.svelte'
  import Speech from '../lib/Speech.svelte'
  import Status from '../lib/Status.svelte'
  import Sheet from '../lib/Sheet.svelte'
  import HeirChoice from '../lib/Heir.svelte'
  import {
    type FightEvent,
    type GameEvent,
    type Heir,
    type JournalEdit,
    type Lang,
    type PlayerView,
    type SavedTurn,
    codeOf,
    editJournal,
    openAdventure,
    succeed,
    takeTurn,
    wear,
  } from '../lib/api'
  import { type Key, label, t } from '../lib/i18n'
  import { passages } from '../lib/marks'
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
  /** The curtain over the map while the place changes. */
  let arrival = $state<{ title: string; back: boolean; open: boolean }>()
  let deed = $state.raw<Deed>()
  let log = $state<HTMLElement>()
  let box = $state<HTMLTextAreaElement>()

  /** Who walks where in a fight. */
  let steps = $state.raw<Extract<FightEvent, { type: 'moved' }>[]>([])
  /** The player has seen how the fight ended. */
  let settled = $state(true)
  /** The player has gone into the fight. */
  let drawn = $state(false)
  const fight = $derived(view?.fight)
  const fighting = $derived(!!fight && !live && (!!fight.round || drawn) && !(fight.result && settled))
  /** Drawn swords: the story has told how it came to this, and the dice decide who acts first. */
  const ready = $derived(fight && !fight.round && !live)
  const map = $derived(view?.map)

  const life = $derived(view?.character.life)
  const over = $derived(life === 'dead' && !live)
  /** Whether the player is picking who goes on. */
  let choosing = $state(false)
  let changing = $state(false)
  /** Whom the player played in a turn. */
  const heroOf = (no: number) => view?.fallen.find((f) => no <= f.last_turn)?.name ?? view?.character.name ?? ''
  const names = $derived([...(view?.npcs ?? []), ...(view?.map?.people ?? []), ...(view?.party ?? []).map((p) => p.character)].map((p) => p.name))
  /** The telling without a line that only repeats the name of the place above it. */
  function told(p: Live, now: boolean) {
    let text = p.narration.trimStart()
    // The DM is told not to repeat what was read during the events, but sometimes does.
    for (const e of p.events) {
      const read = (e.type === 'check' ? e.lead : e.type === 'scene_changed' ? e.way : '')?.trim()
      if (!read) continue
      if (text.startsWith(read)) text = text.slice(read.length).trimStart()
      else if (now && read.startsWith(text)) text = ''
    }
    const parts = passages(text, names, now)
    const title = p.events.findLast((e) => e.type === 'scene_changed')?.title
    return title && parts[0]?.text.replace(/[[\].]/g, '').trim() === title ? parts.slice(1) : parts
  }
  // A new map comes with everyone in place, so only steps on this one are shown.
  const moves = $derived(
    live && !live.events.some((e) => e.type === 'map_drawn' || (e.type === 'scene_changed' && e.back)) ? live.events.filter((e) => e.type === 'moved') : [],
  )
  const fresh = $derived(!turns.length && !live && !text && !failed)

  /** Loads the adventure. A turn left running is waited for, not offered again. */
  async function load() {
    try {
      const a = await openAdventure(id)
      if (gone) return
      view = a.view
      turns = a.turns
      settled = !!a.view.fight?.result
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
    /** The table changes while the story goes on. */
    let staged = Promise.resolve()
    const wait = (ms: number) => new Promise((r) => setTimeout(r, still ? 0 : ms))
    async function stage(next: PlayerView) {
      const place = now.events.findLast((e) => e.type === 'scene_changed')
      deed = deedOf(now.events)
      // The new map would cut a walk short.
      if (moves.length) await wait(walked - performance.now())
      if (place && !still && !failed) {
        arrival = { title: place.title, back: !!place.back, open: false }
        await wait(1100)
      }
      if (failed) return
      view = next
      if (!arrival) return
      await wait(1500)
      arrival.open = true
      await wait(700)
      arrival = undefined
    }
    try {
      const done = await takeTurn(id, input, (m) => {
        told = told.then(async () => {
          if (m.kind === 'game' && (m.event.type === 'check' || m.event.type === 'death_save')) await roll(m.event)
          if (failed) return
          if (m.kind === 'view') staged = stage(m.view)
          else if (m.kind === 'text') now.narration += m.text
          else now.events.push(m.event)
          if (m.kind === 'game' && m.event.type === 'moved')
            walked = Math.max(walked, performance.now()) + m.event.path.length * PACE
          follow()
        })
      })
      await told
      await staged
      view = done.view
      turns = [...turns, done.turn]
      text = ''
    } catch (e) {
      error = codeOf(e)
      failed = true
      rolling?.done()
      arrival = deed = undefined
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
  async function change(saved: Promise<PlayerView>) {
    error = ''
    try {
      view = await saved
      return true
    } catch (e) {
      error = codeOf(e)
      return false
    }
  }

  const edit = (entry: JournalEdit) => change(editJournal(id, entry))
  const dress = (item: string, on: boolean) => change(wear(id, item, on))

  async function goOn(heir: Heir) {
    changing = true
    const done = await change(succeed(id, heir))
    changing = false
    if (!done) return
    choosing = false
    settled = true
    drawn = false
    await play(t(lang, 'heir.begin'))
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

{#snippet passage(p: Live, hero: string, now = false)}
  {#if /["“«]/.test(p.player) && view}<Speech {lang} speaker={hero} text={p.player} you />
  {:else}<p class="you"><Prose text={p.player} /></p>{/if}
  <Events {lang} events={p.events} things={view?.character.story_items ?? []} />
  {#each told(p, now) as part}{#if part.speaker}<Speech
        {lang}
        speaker={part.speaker}
        text={part.text}
        events={p.events}
        live={now}
      />{:else}<p class="told"><Prose text={part.text} events={p.events} live={now} /></p>{/if}{/each}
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
      {#if deed}<Feat {lang} {deed} hero={view.character.class} ondone={() => (deed = undefined)} />{/if}
      {#if !over}<nav><button onclick={onhome}>{t(lang, 'table.home')}</button></nav>{/if}
      {#if fighting && fight}
        <Fight
          {lang}
          {id}
          {view}
          {fight}
          onview={(v) => {
            if (v.fight?.result) settled = false
            view = v
          }}
          onmoves={(m) => (steps = m)}
          onclose={() => {
            settled = true
            drawn = false
            follow(true)
          }}
        />
      {:else if over && choosing}
        {#if error}<p class="error lone" role="alert">{label(lang, 'error', error)}</p>{/if}
        <HeirChoice
          {lang}
          {view}
          busy={changing}
          onchoose={goOn}
          onback={() => {
            choosing = false
            error = ''
          }}
          onerror={(e) => (error = codeOf(e))}
        />
      {:else}
      <div class="story" role="log" aria-busy={!!live} bind:this={log}>
        {#each turns as turn, i (turn.no)}
          {const hero = $derived(heroOf(turn.no))}
          {#if i && heroOf(turns[i - 1].no) !== hero}<p class="heir">{t(lang, 'heir.from', { name: hero })}</p>{/if}
          {@render passage(turn, hero)}
        {/each}
        {#if live}
          {@render passage(live, view.character.name, true)}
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
            <p>{t(lang, view.party.length ? 'heir.dead' : 'table.dead', { name: view.character.name })}</p>
            <div class="ways">
              {#if view.party.length}
                <button class="btn" onclick={() => (choosing = true)}>{t(lang, 'heir.choose')}</button>
              {/if}
              <button class={['btn', { quiet: view.party.length }]} onclick={onhome}>{t(lang, 'table.home')}</button>
            </div>
          </div>
        {:else if ready && fight}
          <div class="end">
            <div>
              <h2>{t(lang, 'fight.begins')}</h2>
              <p>{t(lang, 'fight.beginsNote', { foes: fight.foes.map((f) => f.name).join(', ') })}</p>
            </div>
            <button class="btn" onclick={() => (drawn = true)}>{t(lang, 'fight.begin')}</button>
          </div>
        {:else}
          {#if fight?.result && !live}<p>{t(lang, 'fight.over')}</p>{/if}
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
      {/if}
    </main>
    <aside>
      <div class="place">
      {#if map}
        <MapBoard {lang} {map} player={view.character.name} moves={fighting ? steps : moves} {fight} />
      {:else}
        <p class="nomap">{t(lang, 'map.none')}</p>
      {/if}
      {#if arrival}<Arrival {lang} {...arrival} />{/if}
      </div>
      <Status {lang} {view} />
      <Sheet {lang} {view} events={(live ?? turns.at(-1))?.events ?? []} busy={!!live || !!(fight && !fight.result)} onedit={edit} onwear={dress} />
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
    position: relative;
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
    position: relative;
    margin: 10px 10px 8px;
    border: 14px solid;
    border-image: url('../assets/ui/rim.png') 7 / 14px;
    background: #06140c content-box;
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
  .ways {
    display: flex;
    gap: 12px;
  }
  .lone {
    padding: 16px var(--side) 0;
  }
  .heir {
    margin: 34px 0 18px;
    padding-top: 22px;
    border-top: 2px solid var(--line);
    color: var(--brass);
    font-weight: 700;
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
