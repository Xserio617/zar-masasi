<script module lang="ts">
  import type { GameEvent } from './api'

  export interface Deed {
    /** What was achieved, if a quest is done. */
    quest?: string
    xp: number
    level?: { level: number; max_hp: number }
  }
  /** What of a turn deserves a celebration. */
  export function deedOf(events: GameEvent[]): Deed | undefined {
    const deed: Deed = { xp: 0 }
    for (const e of events) {
      if (e.type === 'settled' && e.kind === 'quest') deed.quest = e.text
      if (e.type === 'experience') deed.xp += e.amount
      if (e.type === 'level_up') deed.level = e
    }
    return deed.quest || deed.level ? deed : undefined
  }
</script>

<script lang="ts">
  import Icon from './Icon.svelte'
  import type { Class, Lang } from './api'
  import { label, t } from './i18n'
  import { still } from './motion'

  let { lang, deed, hero, ondone }: { lang: Lang; deed: Deed; hero: Class; ondone: () => void } = $props()

  const title = $derived(t(lang, deed.quest ? 'feat.quest' : 'feat.level'))
  $effect(() => {
    const timer = setTimeout(ondone, 5000)
    return () => clearTimeout(timer)
  })
  const SPARKS = still
    ? []
    : Array.from({ length: 34 }, (_, i) => {
        const [turn, far] = [(i / 34) * 2 * Math.PI + Math.random() * 0.2, 0.55 + Math.random() * 0.45]
        return { x: Math.cos(turn) * far * 340, y: Math.sin(turn) * far * 170, size: 4 + 4 * (i % 3), wait: Math.random() * 0.12 }
      })
</script>

<div class="feat" role="status" aria-label={title}>
  {#each SPARKS as s}<i
      aria-hidden="true"
      style:--x="{s.x}px"
      style:--y="{s.y}px"
      style:width="{s.size}px"
      style:height="{s.size}px"
      style:animation-delay="{0.25 + s.wait}s"
    ></i>{/each}
  <div class="card">
    <Icon name={deed.quest ? 'ui:laurel' : 'ui:star'} />
    <div>
      <b>{title}</b>
      {#if deed.quest}<h2>{deed.quest}</h2>{/if}
      {#if deed.level}<p>{t(lang, 'feat.reached', deed.level)}</p>{/if}
      {#if deed.level?.level === 3}<p>{t(lang, 'feat.path', { path: label(lang, 'path', hero), note: label(lang, 'pathNote', hero) })}</p>{/if}
      {#if deed.xp}<p class="xp">{t(lang, 'table.xp', { amount: deed.xp })}</p>{/if}
    </div>
  </div>
</div>

<style>
  .feat {
    position: absolute;
    top: 22px;
    left: 50%;
    z-index: 4;
    width: min(560px, 90%);
    translate: -50% 0;
    pointer-events: none;
    animation: drop 0.5s cubic-bezier(0.2, 1.5, 0.5, 1) backwards;
  }
  .card {
    position: relative;
    display: flex;
    align-items: center;
    gap: 18px;
    padding: 6px 14px 10px;
    border: 14px solid;
    border-image: url('../assets/ui/tray.png') 7 fill / 14px;
    image-rendering: pixelated;
    box-shadow: 0 10px 30px #000a;
    overflow-wrap: anywhere;
  }
  b {
    color: var(--brass);
    font-size: 19px;
  }
  h2 {
    font-size: 27px;
  }
  .xp {
    color: #f2cd6e;
    font-weight: 700;
  }
  i {
    position: absolute;
    top: 50%;
    left: 50%;
    background: var(--brass);
    opacity: 0;
    animation: fly 1.1s cubic-bezier(0.1, 0.7, 0.4, 1);
  }
  i:nth-child(3n) {
    background: #fff6cf;
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-60px);
    }
  }
  @keyframes fly {
    from {
      opacity: 1;
      transform: none;
    }
    70% {
      opacity: 1;
    }
    to {
      opacity: 0;
      transform: translate(var(--x), var(--y)) rotate(90deg);
    }
  }
</style>
