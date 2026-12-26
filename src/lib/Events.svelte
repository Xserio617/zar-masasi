<script lang="ts">
  import Icon from './Icon.svelte'
  import type { CheckEvent, GameEvent, Lang, StoryItem } from './api'
  import { label, t } from './i18n'

  interface Props {
    lang: Lang
    events: GameEvent[]
    /** What the bag holds now, for the pictures. */
    things: StoryItem[]
    /** The dice are falling right now. */
    live?: boolean
  }
  let { lang, events, things, live = false }: Props = $props()

  function roll({ request, result }: CheckEvent) {
    const what = request.skill ? label(lang, 'skill', request.skill) : label(lang, 'ability', request.ability)
    const sign = result.modifier < 0 ? '−' : '+'
    const sum = `${result.kept} ${sign} ${Math.abs(result.modifier)} = ${result.total}`
    if (request.mode === 'normal') return `${what}: d20 ${sum}`
    return `${what}: d20 ${result.rolls.join(' | ')} (${t(lang, `roll.${request.mode}`)}), ${sum}`
  }

  function thing(e: { item: string; count: number }) {
    const name = label(lang, 'tile', e.item)
    return e.count > 1 ? `${e.count} ${name}` : name
  }
  function picture(item: string) {
    const own = things.find((s) => s.name === item)
    return own ? `thing_${own.icon}` : item
  }
</script>

{#snippet tray(die: number, title: string, note: string, result: 'good' | 'bad')}
  <div class={['tray', result, { live }]}>
    <svg width="62" viewBox="0 0 60 60" aria-hidden="true">
      <path class="rim" d="M30 2 54.5 16v28L30 58 5.5 44V16Z" />
      <path class="lit" d="M30 2 13 40 5.5 16ZM30 2 47 40 54.5 16Z" />
      <path class="dim" d="M13 40 5.5 44 30 58ZM47 40 54.5 44 30 58Z" />
      <path class="dark" d="M13 40h34L30 58Z" />
      <path class="face" d="M30 11 47 40H13Z" />
      <text x="30" y="36.5">{die}</text>
    </svg>
    <div><strong>{title}</strong>{note}</div>
  </div>
{/snippet}

{#each events as e}
  {#if e.type === 'check'}
    {@render tray(
      e.result.kept,
      roll(e),
      `${t(lang, 'roll.dc', { dc: e.result.dc })}, ${t(lang, e.result.success ? 'roll.success' : 'roll.failure')}. ${e.reason}`,
      e.result.success ? 'good' : 'bad',
    )}
  {:else if e.type === 'death_save'}
    {@render tray(e.roll, t(lang, 'roll.death', { roll: e.roll }), '', e.roll >= 10 ? 'good' : 'bad')}
  {:else if e.type === 'damage' || e.type === 'heal'}
    <p class={['note', { hurt: e.type === 'damage' }]}>
      <Icon name={e.type === 'heal' ? 'thing_herb' : 'ui:heart'} scale={1} />
      <span><b>{t(lang, `roll.${e.type}`, { total: e.total })}</b> ({e.rolls.join(' + ')}). {e.reason}</span>
    </p>
  {:else if e.type === 'item_gained' || e.type === 'item_lost'}
    <p class="note"><Icon name={picture(e.item)} scale={1} /><span><b>{t(lang, `table.${e.type}`)}</b> {thing(e)}</span></p>
  {:else if e.type === 'secret_revealed'}
    <p class="note"><Icon name="thing_scroll" scale={1} /><span><b>{t(lang, 'table.learned')}</b> {e.text}</span></p>
  {/if}
{/each}

<style>
  .tray {
    display: flex;
    align-items: center;
    gap: 14px;
    margin: 20px 0;
    padding: 0 4px 0 0;
    border: 14px solid;
    border-image: url('../assets/ui/tray.png') 7 fill / 14px;
    image-rendering: pixelated;
    font: 18px/1.35 var(--sans);
    overflow-wrap: anywhere;
  }
  strong {
    display: block;
    font: 700 22px/1.2 var(--serif);
    font-variant-numeric: lining-nums;
  }
  svg {
    flex: none;
    stroke: var(--ink);
    stroke-linejoin: round;
    stroke-width: 1.2;
  }
  .good {
    --lit: #ffe9ae;
    --face: #f2cd6e;
    --dim: #c08d38;
    --dark: #8a5c24;
  }
  .bad {
    --lit: #dfb0a0;
    --face: #c96a5c;
    --dim: #95323a;
    --dark: #641f2d;
  }
  .rim {
    fill: var(--dim);
    stroke-width: 3;
  }
  .lit {
    fill: var(--lit);
  }
  .dim {
    fill: var(--dim);
  }
  .dark {
    fill: var(--dark);
  }
  .face {
    fill: var(--face);
  }
  text {
    fill: var(--ink);
    stroke: none;
    font: 800 17px var(--serif);
    font-variant-numeric: lining-nums;
    text-anchor: middle;
  }
  .note {
    display: flex;
    align-items: center;
    gap: 12px;
    margin: 14px 0;
    font: 18px/1.4 var(--sans);
  }
  .hurt b {
    color: #f0907c;
  }
  @media (prefers-reduced-motion: no-preference) {
    .live svg {
      animation: fall 0.7s cubic-bezier(0.2, 0.7, 0.3, 1);
    }
  }
  @keyframes fall {
    from {
      transform: translate(150px, -26px) rotate(500deg);
    }
    60% {
      transform: translate(18px, 0) rotate(70deg);
    }
  }
</style>
