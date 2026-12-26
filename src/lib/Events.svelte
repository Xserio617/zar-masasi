<script lang="ts">
  import type { CheckEvent, GameEvent, Lang } from './api'
  import { label, t } from './i18n'

  let { lang, events }: { lang: Lang; events: GameEvent[] } = $props()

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
</script>

{#snippet tray(die: number, title: string, note: string)}
  <div class="tray">
    <svg width="52" viewBox="0 0 60 60" aria-hidden="true">
      <polygon points="30,3 54,16.5 54,43.5 30,57 6,43.5 6,16.5" />
      <polygon points="30,14 46,41 14,41" />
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
    )}
  {:else if e.type === 'death_save'}
    {@render tray(e.roll, t(lang, 'roll.death', { roll: e.roll }), '')}
  {:else if e.type === 'damage' || e.type === 'heal'}
    <p class={['note', { hurt: e.type === 'damage' }]}>
      <b>{t(lang, `roll.${e.type}`, { total: e.total })}</b> ({e.rolls.join(' + ')}). {e.reason}
    </p>
  {:else if e.type === 'item_gained' || e.type === 'item_lost'}
    <p class="note"><b>{t(lang, `table.${e.type}`)}</b> {thing(e)}</p>
  {:else if e.type === 'secret_revealed'}
    <p class="note"><b>{t(lang, 'table.learned')}</b> {e.text}</p>
  {/if}
{/each}

<style>
  .tray {
    display: flex;
    align-items: center;
    gap: 16px;
    margin: 18px 0;
    padding: 8px 18px;
    border-radius: 6px;
    background: var(--walnut);
    box-shadow: inset 0 5px 14px #1b0d06;
    font: 18px/1.3 var(--sans);
    overflow-wrap: anywhere;
  }
  strong {
    display: block;
    font: 700 22px/1.2 var(--serif);
    font-variant-numeric: lining-nums;
  }
  svg {
    flex: none;
  }
  polygon {
    fill: var(--bone);
    stroke: #b7a987;
    stroke-width: 1.4;
    stroke-linejoin: round;
  }
  text {
    fill: var(--ink);
    font: 700 16px var(--serif);
    font-variant-numeric: lining-nums;
    text-anchor: middle;
  }
  .note {
    margin: 14px 0;
    padding: 8px 18px;
    border-radius: 6px;
    background: var(--felt);
    font: 18px/1.4 var(--sans);
  }
  .hurt {
    background: #4a2023;
  }
</style>
