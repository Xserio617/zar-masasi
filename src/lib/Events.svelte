<script lang="ts">
  import Icon from './Icon.svelte'
  import type { CheckEvent, GameEvent, Lang, StoryItem } from './api'
  import { iconOf } from './gear'
  import { label, t } from './i18n'

  interface Props {
    lang: Lang
    events: GameEvent[]
    /** What the bag holds now, for the pictures. */
    things: StoryItem[]
  }
  let { lang, events, things }: Props = $props()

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
  const note = (item: string) => things.find((s) => s.name === item)?.note
</script>

{#snippet tray(die: number, title: string, note: string, result: 'good' | 'bad')}
  <div class={['tray', result]}>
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
  {#if e.type === 'scene_changed'}
    {#if e.way}<p>{e.way}</p>{/if}
    <h2>{e.title}</h2>
  {:else if e.type === 'check'}
    {#if e.lead}<p>{e.lead}</p>{/if}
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
  {:else if e.type === 'item_gained'}
    <div class="gift">
      <span class="slot"><Icon name={iconOf(e.item, things)} /></span>
      <div>{t(lang, 'table.item_gained')} <strong>{thing(e)}</strong>{note(e.item) ?? ''}</div>
    </div>
  {:else if e.type === 'item_lost'}
    <p class="note"><Icon name={iconOf(e.item, things)} scale={1} /><span><b>{t(lang, 'table.item_lost')}</b> {thing(e)}</span></p>
  {:else if e.type === 'settled' && e.kind === 'quest'}
    <div class="gift done">
      <Icon name="ui:laurel" />
      <div>{t(lang, 'feat.quest')} <strong>{e.text}</strong></div>
    </div>
  {:else if e.type === 'settled'}
    <p class="note"><Icon name="ui:laurel" scale={1} /><span><b>{t(lang, 'table.settled')}</b> {e.text}</span></p>
  {:else if e.type === 'fight_begins'}
    <p class="note hurt"><Icon name="thing_blade" scale={1} /><span><b>{t(lang, 'table.fought')}</b> {e.foes.join(', ')}</span></p>
  {:else if e.type === 'joined'}
    <div class="gift done">
      <Icon name="ui:laurel" />
      <div>{t(lang, 'party.title')} <strong>{t(lang, 'party.joined', { name: e.name })}</strong>{t(lang, 'party.joinedNote')}</div>
    </div>
  {:else if e.type === 'left'}
    <p class="note"><Icon name="thing_cloth" scale={1} /><span>{t(lang, 'party.left', { name: e.name })}</span></p>
  {:else if e.type === 'bond' && e.change}
    <p class={['note', { hurt: e.change < 0 }]}>
      <Icon name="ui:heart" scale={1} />
      <span><b>{t(lang, e.change > 0 ? 'bond.closer' : 'bond.apart', { name: e.name, points: Math.abs(e.change) })}</b> {e.reason}</span>
    </p>
  {:else if e.type === 'romance'}
    <div class="gift done">
      <Icon name="ui:heart" />
      <div>{t(lang, 'bond.love')} <strong>{t(lang, e.begins ? 'bond.begins' : 'bond.ends', { name: e.name })}</strong></div>
    </div>
  {:else if e.type === 'story_told'}
    <p class="note"><Icon name="thing_book" scale={1} /><span><b>{t(lang, 'party.told', { name: e.name })}.</b> {e.text}</span></p>
  {:else if e.type === 'rested'}
    <p class="note"><Icon name="ui:heart" scale={1} /><span>{t(lang, 'table.rested', { healed: e.healed })}</span></p>
  {:else if e.type === 'experience'}
    <p class="xp">{t(lang, 'table.xp', { amount: e.amount })}</p>
  {:else if e.type === 'level_up'}
    <div class="gift done">
      <Icon name="ui:star" />
      <div>{t(lang, 'feat.level')} <strong>{t(lang, 'feat.reached', { level: e.level, max_hp: e.max_hp })}</strong></div>
    </div>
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
  h2 {
    margin: 30px 0 18px;
    padding-top: 22px;
    border-top: 2px solid var(--line);
    font-size: 34px;
    font-weight: 800;
  }
  .gift {
    display: flex;
    align-items: center;
    gap: 16px;
    margin: 16px 0;
    font: 18px/1.35 var(--sans);
    overflow-wrap: anywhere;
  }
  .slot {
    display: grid;
    flex: none;
    place-items: center;
    width: 72px;
    height: 72px;
    border: 10px solid;
    border-image: url('../assets/ui/slot-on.png') 5 fill / 10px;
    image-rendering: pixelated;
  }
  .slot > :global(i) {
    margin: -6px;
  }
  .done {
    color: var(--brass);
  }
  .done strong {
    color: var(--bone);
  }
  .xp {
    margin: 10px 0;
    color: var(--brass);
    font: 700 17px/1.3 var(--sans);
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
</style>
