<script lang="ts">
  import Icon from './Icon.svelte'
  import Token from './Token.svelte'
  import type { Character, Lang } from './api'
  import { t } from './i18n'
  import { DEAD, PLAYER } from './people'

  let { lang, character: c }: { lang: Lang; character: Character } = $props()
  const gold = $derived(c.items.find((i) => i.kind === 'gold')?.count ?? 0)
</script>

<div class="status" role="group" aria-label={t(lang, 'status.label')}>
  <Token {lang} name={c.name} colour={c.life === 'dead' ? DEAD : PLAYER} you />
  <div class="health">
    <span class="name">{c.name}</span>
    <span class="count"><b>{c.hp}</b> / {c.max_hp} {t(lang, 'sheet.hp')}</span>
    <div class="bar"><i class={{ low: c.hp * 3 <= c.max_hp }} style:width="{(100 * c.hp) / c.max_hp}%"></i></div>
  </div>
  <div class="fact"><Icon name="thing_shield" scale={1} /><span><b>{c.ac}</b> {t(lang, 'sheet.ac')}</span></div>
  <div class="fact"><Icon name="gold" scale={1} /><span><b>{gold}</b> {t(lang, 'status.gold')}</span></div>
</div>

<style>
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
