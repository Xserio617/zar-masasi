<script lang="ts">
  import type { GameEvent, Lang } from './api'
  import { BRASS, WINE, held, paintDie, tumble } from './d20'
  import { label, t } from './i18n'
  import { still } from './motion'

  interface Props {
    lang: Lang
    event: Extract<GameEvent, { type: 'check' | 'death_save' }>
    /** The player has seen the result. */
    ondone: () => void
  }
  let { lang, event, ondone }: Props = $props()

  const W = 1100
  const H = 340
  const R = 118
  const THROW = 1700

  let stage = $state<'ready' | 'rolling' | 'done'>('ready')
  let canvas = $state<HTMLCanvasElement>()
  let button = $state<HTMLButtonElement>()
  let thrown = 0

  const rolls = $derived(event.type === 'check' ? event.result.rolls : [event.roll])
  const kept = $derived(event.type === 'check' ? event.result.kept : event.roll)
  const good = $derived(event.type === 'check' ? event.result.success : event.roll >= 10)
  const title = $derived(event.type === 'check' ? event.reason : t(lang, 'roll.saving'))
  const about = $derived.by(() => {
    if (event.type !== 'check') return t(lang, 'roll.savingNote')
    const { ability, skill, mode, dc } = event.request
    const what = skill ? label(lang, 'skill', skill) : label(lang, 'ability', ability)
    return [what, t(lang, 'roll.dc', { dc }), ...(mode === 'normal' ? [] : [t(lang, `roll.${mode}`)])].join(', ')
  })
  const sum = $derived.by(() => {
    if (event.type !== 'check') return `${event.roll}`
    const { modifier, total } = event.result
    return `${kept} ${modifier < 0 ? '−' : '+'} ${Math.abs(modifier)} = ${total}`
  })

  $effect(() => button?.focus())

  function press() {
    if (stage === 'done') ondone()
    else if (stage === 'ready') {
      thrown = performance.now()
      stage = still ? 'done' : 'rolling'
    }
  }

  function draw(c: CanvasRenderingContext2D, now: number) {
    const part = stage === 'ready' ? 0 : stage === 'done' ? 1 : Math.min(1, (now - thrown) / THROW)
    c.clearRect(0, 0, W, H)
    // Only the first of two equal dice counts.
    const counts = rolls.indexOf(kept)
    rolls.forEach((n, i) => {
      const home = W / 2 + (i - (rolls.length - 1) / 2) * 290
      const rest = 1 - part
      const fly = stage === 'ready' ? 0 : rest
      const x = home + fly ** 1.6 * 260 * (i ? 1 : -1)
      const lift = Math.abs(Math.cos(part * Math.PI * 3.5)) * fly ** 1.4 * 95
      const ground = H / 2 + R * 0.98
      c.fillStyle = `rgb(0 0 0 / ${0.42 - lift / 400})`
      c.beginPath()
      c.ellipse(x, ground, R * (0.8 - lift / 500), R * 0.16, 0, 0, 7)
      c.fill()
      const turn = stage === 'ready' ? held(still ? 0 : now / 1000 + i) : tumble(n, part)
      const dropped = stage === 'done' && i !== counts
      c.globalAlpha = dropped ? 0.35 : 1
      paintDie(c, turn, x, H / 2 - lift, R, stage === 'done' && !dropped && !good ? WINE : BRASS)
      c.globalAlpha = 1
    })
    if (stage === 'rolling' && part >= 1) stage = 'done'
  }
  $effect(() => {
    const c = canvas?.getContext('2d')
    if (!c) return
    const once = still || stage === 'done'
    let frame = requestAnimationFrame(function next(now) {
      draw(c, now)
      if (!once) frame = requestAnimationFrame(next)
    })
    return () => cancelAnimationFrame(frame)
  })
</script>

<div class="veil">
  <div class="roll" role="dialog" aria-modal="true" aria-labelledby="roll-title" aria-describedby="roll-about">
    {#if event.type === 'check' && event.lead}<p class="lead">{event.lead}</p>{/if}
    <h2 id="roll-title">{title}</h2>
    <p id="roll-about">{about}</p>
    <canvas bind:this={canvas} width={W} height={H} aria-hidden="true"></canvas>
    <div class={['result', good ? 'good' : 'bad']} aria-live="assertive">
      {#if stage === 'done'}<b>{sum}</b><span>{t(lang, good ? 'roll.success' : 'roll.failure')}</span>{/if}
    </div>
    <button class="btn" bind:this={button} disabled={stage === 'rolling'} onclick={press}
      >{t(lang, stage === 'done' ? 'roll.go' : 'roll.throw')}</button
    >
  </div>
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: grid;
    place-items: center;
    overflow: hidden auto;
    background: rgb(6 14 11 / 88%);
  }
  .roll {
    display: grid;
    justify-items: center;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    width: min(720px, 100%);
    padding: 24px;
    text-align: center;
    overflow-wrap: anywhere;
  }
  h2 {
    font: 800 34px/1.2 var(--serif);
  }
  p {
    color: var(--soft);
    font-size: 20px;
  }
  .lead {
    max-width: 34ch;
    margin-bottom: 14px;
    color: var(--bone);
    font: 500 26px/1.35 var(--serif);
    text-wrap: balance;
  }
  canvas {
    width: min(1100px, 100vw);
    max-width: none;
  }
  .result {
    display: grid;
    align-content: center;
    min-height: 92px;
    margin-bottom: 10px;
    font: 400 24px/1.2 var(--sans);
  }
  b {
    font: 800 44px/1.1 var(--serif);
    font-variant-numeric: lining-nums;
  }
  .good {
    color: #f2cd6e;
  }
  .bad {
    color: #f0907c;
  }
  .btn {
    min-width: 190px;
  }
</style>
