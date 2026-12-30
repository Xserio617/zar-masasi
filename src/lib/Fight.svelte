<script lang="ts">
  import { onDestroy, tick, untrack } from 'svelte'
  import Icon from './Icon.svelte'
  import Token from './Token.svelte'
  import { type Choice, type FightAction, type FightEvent, type FightView, type Friend, type Lang, type PlayerView, codeOf, fight as send } from './api'
  import { THROW, after, lasts, line, nameOf } from './battle'
  import { BRASS, WINE, held, paintDie, tumble } from './d20'
  import { type Key, label, t } from './i18n'
  import { still } from './motion'
  import { FOE, PLAYER, colourOf, low } from './people'
  import { itemOf } from './tiles'

  interface Props {
    lang: Lang
    id: number
    view: PlayerView
    fight: FightView
    /** Shows a new state of the table. */
    onview: (view: PlayerView) => void
    /** Who walks where while the events are told. */
    onmoves: (moves: Extract<FightEvent, { type: 'moved' }>[]) => void
    onclose: () => void
  }
  let { lang, id, view, fight, onview, onmoves, onclose }: Props = $props()

  const OTHERS = ['smite', 'rage', 'reckless', 'mark', 'evil_eye', 'aim', 'rune_edge', 'rune_ward', 'brace', 'sacred_weapon', 'sorcery', 'second_wind', 'surge', 'patient_defense', 'rush', 'dodge',
    'dash', 'approach', 'retreat', 'flee', 'end']

  /** Choices of this session, on top of the saved log. */
  let told = $state.raw<FightEvent[]>([])
  let now = $state.raw<FightEvent>()
  let busy = $state(false)
  let error = $state('')
  let chosen = $state('')
  /** Whom the player wants to help. */
  let helped = $state('')
  let canvas = $state<HTMLCanvasElement>()
  let list = $state<HTMLElement>()
  let shown = $state(performance.now())
  let gone = false
  onDestroy(() => (gone = true))
  $effect(() => {
    if (list) list.scrollTop = list.scrollHeight
  })

  const hero = $derived(view.character.name)
  const standing = $derived(fight.foes.filter((f) => f.fate === 'standing'))
  /** The foe the next blow is meant for. */
  const target = $derived(
    standing.find((f) => f.name === chosen) ?? standing.toSorted((a, b) => (a.away ?? 99) - (b.away ?? 99))[0],
  )
  const log = $derived(busy ? told : fight.log)
  const over = $derived(fight.log.findLast((e) => e.type === 'over'))
  const others = $derived(OTHERS.filter((o) => fight.others.includes(o) && !(o === 'approach' && target?.away === 1)))
  const alone = $derived(fight.team.length < 2)
  const many = $derived(fight.team.length > 3)
  /** Whom a kind of help is for: who was picked, or else who needs it most. */
  const patient = $derived((targets: string[]) =>
    targets.includes(helped)
      ? helped
      : fight.team.filter((f) => targets.includes(f.name)).toSorted((a, b) => a.hp / a.max_hp - b.hp / b.max_hp)[0]?.name)
  const left = $derived(new Map(fight.left))
  const often = $derived((what: string) => (left.has(what) ? ` (${left.get(what)})` : ''))
  const states = $derived((f: Friend) => [
    ...(typeof f.life === 'object' ? [t(lang, 'state.dying')] : f.life === 'awake' ? [] : [t(lang, `state.${f.life}`)]),
    ...f.states.map((s) => label(lang, 'state', s)),
    ...(f.spare ? [t(lang, 'state.spare', { spare: f.spare })] : []),
  ])
  const at = $derived((a: Choice) => a.targets.find((s) => s.name === target?.name))
  const wait = (ms: number) => new Promise((r) => setTimeout(r, still ? 0 : ms))

  async function act(action: FightAction) {
    if (busy) return
    busy = true
    error = ''
    told = fight.log
    const moves: Extract<FightEvent, { type: 'moved' }>[] = []
    try {
      const done = await send(id, action)
      let table = view
      for (const e of done.events) {
        if (gone) return
        now = e
        shown = performance.now()
        if (e.type === 'moved') onmoves([...moves, e])
        if (e.type === 'moved') moves.push(e)
        // The result is known once the die has stopped.
        if (e.type === 'attack' || e.type === 'escape') await wait(THROW)
        told = [...told, e]
        table = after(table, e)
        onview(table)
        await tick()
        if (list) list.scrollTop = list.scrollHeight
        await wait(lasts(e) - (e.type === 'attack' || e.type === 'escape' ? THROW : 0))
      }
      if (gone) return
      onmoves([])
      onview(done.view)
    } catch (e) {
      error = codeOf(e)
    }
    now = undefined
    busy = false
    await tick()
    if (list) list.scrollTop = list.scrollHeight
  }

  // The die on the table: whoever acts rolls it, and it rests in between.
  const cast = $derived.by(() => {
    if (now?.type === 'attack' && now.strike.rolls.length)
      return { number: now.strike.kept, good: now.strike.hit !== now.strike.dodge, mine: (now.name === hero) !== now.strike.dodge }
    if (now?.type === 'escape') return { number: now.roll, good: now.success, mine: true }
  })
  $effect(() => {
    const c = canvas?.getContext('2d')
    if (!c) return
    const [die, since] = [cast, shown]
    let frame = requestAnimationFrame(function next(time) {
      const part = !die ? 1 : still ? 1 : Math.min(1, (time - since) / THROW)
      c.clearRect(0, 0, 260, 240)
      const lift = die ? Math.abs(Math.cos(part * Math.PI * 2.5)) * (1 - part) * 50 : 0
      c.fillStyle = `rgb(0 0 0 / ${0.4 - lift / 200})`
      c.beginPath()
      c.ellipse(130, 212, 74, 14, 0, 0, 7)
      c.fill()
      c.globalAlpha = die ? 1 : 0.55
      paintDie(c, die ? tumble(die.number, part) : held(still ? 0 : time / 1000), 130, 122 - lift, 92, part < 1 || !die || die.good ? BRASS : WINE)
      c.globalAlpha = 1
      if (!still && (part < 1 || !die)) frame = requestAnimationFrame(next)
    })
    return () => cancelAnimationFrame(frame)
  })
  // The first roll is asked for with the button that opens this.
  if (!untrack(() => fight.round)) act({ type: 'begin' })
  const last = $derived(now ? (told.at(-1) === now ? now : undefined) : busy ? undefined : fight.log.findLast((e) => line(lang, e)))
  const headline = $derived(last && line(lang, last))
  const dice = (a: Choice) =>
    a.dice.map(([n, sides]) => `${n}d${sides}`).join(' + ') + (a.plus ? ` ${a.plus < 0 ? '−' : '+'} ${Math.abs(a.plus)}` : '')
</script>

<section class="fight" aria-label={t(lang, 'fight.round', { round: Math.max(1, fight.round) })}>
  <header>
    <h2>{t(lang, 'fight.round', { round: Math.max(1, fight.round) })}</h2>
    <ol aria-label={t(lang, 'fight.order')}>
      {#each fight.order as [name, initiative]}
        {const foe = $derived(fight.foes.find((f) => f.name === name))}
        {const friend = $derived(fight.team.slice(1).find((f) => f.name === name))}
        <li class={{ out: foe ? foe.fate !== 'standing' : friend && friend.life !== 'awake', acts: now && 'name' in now && now.name === name }} title={name}>
          <Token {lang} {name} colour={foe ? FOE : name === hero ? PLAYER : colourOf(name)} you={name === hero} friend={!foe} size={34} /><span>{initiative}</span>
        </li>
      {/each}
    </ol>
  </header>

  {#if !alone}
    <div class={['foes', 'team', { many }]} role="radiogroup" aria-label={t(lang, 'fight.team')}>
      {#each fight.team as f, i (f.name)}
        <button
          role="radio"
          class={['foe', { out: f.life === 'dead' }]}
          aria-checked={helped === f.name}
          disabled={busy || !fight.aid.some((a) => a.targets.includes(f.name))}
          onclick={() => (helped = helped === f.name ? '' : f.name)}
        >
          <Token {lang} name={f.name} colour={i ? colourOf(f.name) : PLAYER} you={!i} friend size={many ? 30 : 42} />
          <span class="who"><b>{f.name}</b>{#if !many}&nbsp;<small>{f.hp} / {f.max_hp}</small>{/if}</span>
          <span class="bar"><i class={{ low: low(f) }} style:width="{(100 * f.hp) / f.max_hp}%"></i></span>
          <span class="state">{[...(many ? [`${f.hp} / ${f.max_hp}`] : []), ...states(f)].join(', ')}</span>
        </button>
      {/each}
    </div>
  {/if}
  <div class="foes" role="radiogroup" aria-label={t(lang, 'fight.foes')}>
    {#each fight.foes as f (f.name)}
      {const up = $derived(f.fate === 'standing')}
      <button
        role="radio"
        class={['foe', { out: !up }]}
        aria-checked={up && f === target}
        disabled={!up || busy}
        onclick={() => (chosen = f.name)}
      >
        <Token {lang} name={f.name} colour={FOE} size={42} />
        <span class="who">
          <b>{f.name}</b>
          {#if f.name.toLocaleLowerCase(lang) !== label(lang, 'monster', f.kind)}<small>{label(lang, 'monster', f.kind)}</small>{/if}
        </span>
        <span class="bar" role="meter" aria-label={f.name} aria-valuenow={f.health}><i style:width="{f.health}%"></i></span>
        <span class="state">
          {#if up}
            {[
              f.away === 1 ? t(lang, 'fight.beside') : t(lang, 'fight.away', { away: f.away ?? '?' }),
              ...(f.open ? [t(lang, 'fight.open')] : []),
              ...(f.shaken ? [t(lang, 'fight.shaken')] : []),
              ...(f.slowed ? [t(lang, 'fight.slowed')] : []),
              ...(f.marked ? [t(lang, 'fight.marked')] : []),
            ].join(', ')}
          {:else}{t(lang, `fight.${f.fate as 'down' | 'fled'}`)}{/if}
        </span>
      </button>
    {/each}
  </div>

  <div class="stage">
    <canvas bind:this={canvas} width="260" height="240" aria-hidden="true"></canvas>
    <div aria-live="polite">
      {#if headline}
        <strong class={{ bad: last?.type === 'attack' && last.strike.hit && fight.team.some((f) => f.name === last.target) }}>{headline.text}</strong>
        {#if headline.numbers}<span>{headline.numbers}</span>{/if}
      {/if}
    </div>
  </div>

  <div class="log" role="log" aria-label={t(lang, 'fight.log')} bind:this={list}>
    {#each log as e}
      {#if e.type === 'round'}<h3>{t(lang, 'log.round', { round: e.round })}</h3>
      {:else}
        {const l = $derived(line(lang, e))}
        {#if l}
          <p class={{ mine: 'name' in e && e.name === hero, strong: e.type === 'down' || (e.type === 'attack' && e.strike.crit) }}>
            {l.text}{#if l.numbers}<small>{l.numbers}</small>{/if}
          </p>
        {/if}
      {/if}
    {/each}
  </div>

  {#if error}<p class="error" role="alert">{label(lang, 'error', error)}</p>{/if}

  {#if fight.result && over && !busy}
    <div class="over">
      <div>
        <h2>{t(lang, `fight.${fight.result}`)}</h2>
        <p>{t(lang, `fight.${fight.result}Note`, { xp: over.xp })}</p>
      </div>
      <button class="btn" onclick={onclose}>{t(lang, 'fight.back')}</button>
    </div>
  {:else if !fight.round && !busy}
    <button class="btn first" onclick={() => act({ type: 'begin' })}>{t(lang, 'fight.begin')}</button>
  {:else if busy}
    <p class="waiting">{t(lang, 'fight.waiting')}</p>
  {:else}
    <div class="moves" role="group" aria-label={t(lang, 'fight.actions')}>
      <p class="left">
        {t(lang, 'fight.left')}:
        {[
          ...(fight.action ? [t(lang, 'fight.action')] : []),
          ...(fight.bonus ? [t(lang, 'fight.bonus')] : []),
          t(lang, 'fight.moves', { moves: fight.moves }),
          ...(fight.slots ? [t(lang, 'fight.slots', { slots: fight.slots })] : []),
          ...(alone ? states(fight.team[0]) : []),
        ].join(', ')}
      </p>
      <div class="attacks">
        {#each fight.attacks as a (a.with)}
          {const aim = $derived(at(a))}
          {#if aim}
            <button class="attack" onclick={() => act({ type: 'attack', with: a.with, target: aim.name })}>
              <Icon name={itemOf(a.with) ? a.with : `with:${a.with}`} />
              <span>
                <b>{nameOf(lang, a.with)}</b>
                <span>{aim.chance === 100 ? t(lang, 'fight.sure') : t(lang, 'fight.chance', { chance: aim.chance })}, {dice(a)}</span>
                <small>{[...(aim.walks ? [t(lang, 'fight.walks')] : []), ...(a.off_hand ? [t(lang, 'fight.offHand')] : []), ...(a.slot ? [t(lang, 'fight.slots', { slots: 1 })] : [])].join(', ')}</small>
              </span>
            </button>
          {/if}
        {:else}{#if fight.action}<p class="left">{t(lang, 'fight.none')}</p>{/if}
        {/each}
      </div>
      <div class="others">
        {#each fight.aid as { what, targets } (what)}
          {const whom = $derived(patient(targets))}
          <button class="btn quiet" title={label(lang, 'actNote', what)} onclick={() => act({ type: what, target: whom })}
            >{t(lang, `act.${what}`)}{often(what)}{alone ? '' : `: ${whom}`}</button
          >
        {/each}
        {#each others as o}
          <button
            class={['btn', { quiet: o !== 'end' }]}
            title={label(lang, 'actNote', o)}
            onclick={() => act(o === 'approach' || o === 'mark' || o === 'evil_eye' ? { type: o, target: target.name } : ({ type: o } as FightAction))}
            >{t(lang, `act.${o}` as Key)}{often(o)}</button
          >
        {/each}
      </div>
    </div>
  {/if}
</section>

<style>
  .fight {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    padding: 16px max(28px, (100% - 860px) / 2);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 20px;
  }
  h2 {
    font-size: 30px;
    font-weight: 800;
  }
  ol {
    display: flex;
    gap: 10px;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    justify-items: center;
    font: 700 16px/1.2 var(--serif);
    font-variant-numeric: lining-nums;
    transition: transform 0.2s;
  }
  .acts {
    transform: translateY(4px) scale(1.15);
  }
  .out {
    opacity: 0.45;
  }
  .foes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 10px;
  }
  .team {
    grid-template-columns: none;
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
  }
  .many {
    gap: 6px;
  }
  .many .foe {
    column-gap: 6px;
    padding: 0;
    border-width: 6px;
  }
  .many .who b {
    font-size: 17px;
  }
  .many small,
  .many .state {
    font-size: 15px;
  }
  .foe {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 3px 12px;
    align-items: center;
    padding: 2px 4px;
    border: 10px solid;
    border-image: url('../assets/ui/slot.png') 5 fill / 10px;
    image-rendering: pixelated;
    text-align: left;
  }
  .foe[aria-checked='true'] {
    border-image-source: url('../assets/ui/slot-on.png');
  }
  .foe:disabled {
    cursor: default;
  }
  .foe > :global(:first-child) {
    grid-row: span 3;
  }
  .who {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    line-height: 1.15;
  }
  .who b {
    font: 700 20px/1.15 var(--serif);
  }
  small {
    color: var(--soft);
    font-size: 16px;
  }
  .bar {
    height: 12px;
    border: 2px solid var(--ink);
    background: #3a1a1e;
  }
  .bar i {
    display: block;
    height: 100%;
    background: linear-gradient(#e0705a 0 2px, #bd4c45 2px 6px, #95323a 6px);
    transition: width 0.4s;
  }
  .bar .low {
    background: linear-gradient(#f5a45a 0 2px, #d9622f 2px 6px, #9c3a22 6px);
  }
  .state {
    color: var(--soft);
    font-size: 16px;
    line-height: 1.2;
  }
  .stage {
    display: grid;
    grid-template-columns: 130px minmax(0, 1fr);
    gap: 16px;
    align-items: center;
    min-height: 120px;
  }
  canvas {
    width: 130px;
  }
  .stage strong {
    display: block;
    font: 800 27px/1.2 var(--serif);
    font-variant-numeric: lining-nums;
    text-wrap: balance;
  }
  .stage .bad {
    color: #f0a08c;
  }
  .stage span {
    color: var(--soft);
    font-size: 19px;
  }
  .log {
    flex: 1;
    min-height: 60px;
    overflow: auto;
    padding: 4px 2px;
    border-top: 1px solid var(--line);
    font-size: 17px;
    overflow-wrap: anywhere;
  }
  .log h3 {
    margin: 10px 0 2px;
    color: var(--soft);
    font-size: 17px;
  }
  .log p {
    padding: 2px 0;
  }
  .log small {
    margin-left: 10px;
  }
  .mine {
    color: #f3dfae;
  }
  .strong {
    font-weight: 700;
  }
  .moves {
    display: grid;
    gap: 10px;
  }
  .first {
    justify-self: start;
    align-self: start;
  }
  .left,
  .waiting {
    color: var(--soft);
  }
  .attacks {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 8px;
  }
  .attack {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 6px 0 0;
    border: 8px solid;
    border-image: url('../assets/ui/felt.png') 4 fill / 8px;
    image-rendering: pixelated;
    text-align: left;
    line-height: 1.2;
  }
  .attack:hover {
    filter: brightness(1.2);
  }
  .attack:active {
    transform: translateY(2px);
  }
  .attack > span {
    display: grid;
  }
  .attack b {
    font: 700 20px/1.2 var(--serif);
  }
  .others {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .over {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px 20px;
  }
  /* On a low window the log makes room for the moves. */
  @media (height < 900px) {
    .fight {
      gap: 6px;
      overflow: auto;
      padding-block: 6px;
    }
    h2 {
      font-size: 24px;
    }
    .foe {
      padding: 0 2px;
      border-width: 6px;
    }
    .foes {
      gap: 6px;
    }
    .stage {
      grid-template-columns: 74px minmax(0, 1fr);
      min-height: 70px;
    }
    canvas {
      width: 74px;
    }
    .stage strong {
      font-size: 22px;
    }
    .log {
      min-height: 0;
    }
    .moves,
    .attacks,
    .others {
      flex: none;
      gap: 6px;
    }
    .attack {
      padding: 0;
      border-width: 4px;
    }
    .others .btn {
      padding: 4px 12px;
      font-size: 16px;
    }
  }
</style>
