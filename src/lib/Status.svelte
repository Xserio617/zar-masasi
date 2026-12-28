<script lang="ts">
  import Icon from './Icon.svelte'
  import Token from './Token.svelte'
  import type { Lang, PlayerView } from './api'
  import { t } from './i18n'
  import { DEAD, PLAYER, colourOf, low } from './people'

  let { lang, view }: { lang: Lang; view: PlayerView } = $props()
  const c = $derived(view.character)
  const way = $derived(view.progress)
  const text = $derived(t(lang, 'status.xp', { have: way.have, need: way.need }))
  const gold = $derived(c.items.find((i) => i.kind === 'gold')?.count ?? 0)
</script>

<div class="status" role="group" aria-label={t(lang, 'status.label')}>
  <Token {lang} name={c.name} colour={c.life === 'dead' ? DEAD : PLAYER} you />
  <div class="health">
    <span class="name">{c.name} <small>{t(lang, 'status.level', { level: c.level })}</small></span>
    <span class="count"><b>{c.hp}</b> / {c.max_hp} {t(lang, 'sheet.hp')}</span>
    <div class="bar"><i class={{ low: low(c) }} style:width="{(100 * c.hp) / c.max_hp}%"></i></div>
    {#if way.need}
      <div class="bar xp" role="progressbar" aria-label={text} aria-valuenow={way.part} title={text}>
        <i style:width="{way.part}%"></i>
      </div>
    {/if}
  </div>
  <div class="fact"><Icon name="thing_shield" scale={1} /><span><b>{c.ac}</b> {t(lang, 'sheet.ac')}</span></div>
  <div class="fact"><Icon name="gold" scale={1} /><span><b>{gold}</b> {t(lang, 'status.gold')}</span></div>
</div>
{#if view.party.length}
  <div class={['party', { many: view.party.length > 3 }]} role="group" aria-label={t(lang, 'party.title')}>
    {#each view.party as { character: p } (p.name)}
      {const hp = $derived((view.fight?.result ? undefined : view.fight?.team.find((f) => f.name === p.name)?.hp) ?? p.hp)}
      <div class="friend">
        <Token {lang} name={p.name} colour={colourOf(p.name)} friend size={30} />
        <span class="name">{p.name}</span>
        <span class="count">{hp} / {p.max_hp}</span>
        <div class="bar"><i class={{ low: low({ ...p, hp }) }} style:width="{(100 * hp) / p.max_hp}%"></i></div>
      </div>
    {/each}
  </div>
{/if}

<style>
  .party {
    display: grid;
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    gap: 16px;
    padding: 0 18px 10px;
  }
  .many {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-auto-flow: row;
    gap: 6px 16px;
  }
  .friend {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    gap: 2px 8px;
    align-items: center;
    font-size: 16px;
    line-height: 1.1;
  }
  .friend > :global(:first-child) {
    grid-row: span 2;
  }
  .friend .name {
    font-size: 18px;
  }
  .friend .bar {
    height: 9px;
  }
  .status {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 4px 18px 10px;
  }
  .health {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 4px 12px;
    align-items: baseline;
    line-height: 1.1;
  }
  .name {
    overflow: hidden;
    font: 700 21px/1.15 var(--serif);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .bar {
    grid-column: span 2;
    height: 12px;
    border: 2px solid var(--ink);
    background: #3a1a1e;
  }
  .bar i {
    display: block;
    height: 100%;
    background: linear-gradient(#e0705a 0 2px, #bd4c45 2px 6px, #95323a 6px);
    transition: width 0.5s;
  }
  .bar .low {
    background: linear-gradient(#f5a45a 0 2px, #d9622f 2px 6px, #9c3a22 6px);
  }
  .xp {
    height: 8px;
    margin-top: -6px;
    background: #2b1d10;
  }
  .bar.xp i {
    background: linear-gradient(#ffe08a 0 1px, #d9ab4a 1px);
    transition-duration: 1.2s;
  }
  @media (width < 1300px) {
    small {
      display: none;
    }
  }
  small {
    color: var(--soft);
    font: 400 16px/1 var(--sans);
  }
  .fact {
    display: flex;
    align-items: center;
    gap: 5px;
    white-space: nowrap;
  }
  b {
    font-size: 21px;
  }
</style>
