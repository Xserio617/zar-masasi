<script lang="ts">
  import type { Ability, Lang, PlayerView } from './api'
  import { label, t } from './i18n'
  import { sheet, tileAt } from './tiles'

  let { lang, view }: { lang: Lang; view: PlayerView } = $props()

  const TABS = ['bag', 'character', 'people', 'journal'] as const
  const ABILITIES: Ability[] = ['str', 'dex', 'con', 'int', 'wis', 'cha']
  let tab = $state<(typeof TABS)[number]>('bag')

  const c = $derived(view.character)
  const number = $derived(new Intl.NumberFormat(lang))
  const modifier = (score: number) => {
    const m = Math.floor((score - 10) / 2)
    return m < 0 ? `−${-m}` : `+${m}`
  }
  const icon = (kind: string) => {
    const at = tileAt(kind)
    return at && `background-image:url("${sheet}");background-position:${-2 * at[0]}px ${-2 * at[1]}px`
  }
  function arrows(e: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key]
    if (!step) return
    tab = TABS[(TABS.indexOf(tab) + step + TABS.length) % TABS.length]
    document.getElementById(`tab-${tab}`)?.focus()
  }
</script>

<div class="tabs" role="tablist">
  {#each TABS as name}
    <button
      role="tab"
      id="tab-{name}"
      aria-selected={tab === name}
      aria-controls="panel"
      tabindex={tab === name ? 0 : -1}
      onclick={() => (tab = name)}
      onkeydown={arrows}>{t(lang, `tab.${name}`)}</button
    >
  {/each}
</div>
<div class="panel" id="panel" role="tabpanel" aria-labelledby="tab-{tab}">
  {#if tab === 'bag'}
    <ul class="bag">
      {#each c.items as item}
        <li>
          <div class="slot">
            <i style={icon(item.kind)}></i>
            {#if item.count > 1}<b>{item.count}</b>{/if}
          </div>
          {label(lang, 'tile', item.kind)}
        </li>
      {:else}
        <li class="none">{t(lang, 'bag.empty')}</li>
      {/each}
    </ul>
  {:else if tab === 'character'}
    <h2>{c.name}</h2>
    <p>{t(lang, 'sheet.class', { level: c.level })}</p>
    <div class="vitals">
      <div>
        <b>{c.hp}</b> / {c.max_hp}
        {t(lang, 'sheet.hp')}
        <div class="bar"><i style:width="{(100 * c.hp) / c.max_hp}%"></i></div>
      </div>
      <div><b>{c.ac}</b> {t(lang, 'sheet.ac')}</div>
    </div>
    {#if typeof c.life === 'object'}
      <p class="life">{t(lang, 'sheet.dying', c.life.dying)}</p>
    {:else if c.life === 'stable'}
      <p class="life">{t(lang, 'sheet.stable')}</p>
    {/if}
    <div class="scores">
      {#each ABILITIES as a}
        <span title={label(lang, 'ability', a)}><b>{modifier(c.abilities[a])}</b>{label(lang, 'short', a)}</span>
      {/each}
    </div>
    <h3>{t(lang, 'sheet.skills')}</h3>
    <p>{c.skills.map((s) => label(lang, 'skill', s)).join(', ')}</p>
    <p class="usage">
      {t(lang, 'sheet.usage', {
        input: number.format(view.usage.input_tokens),
        output: number.format(view.usage.output_tokens),
      })}
    </p>
  {:else if tab === 'people'}
    <ul class="lines">
      {#each view.npcs as n (n.name)}
        <li>
          <b>{n.name}</b>{#if !n.alive}&nbsp;({t(lang, 'people.dead')}){/if}
          <p>{[n.place, n.attitude, n.note].filter((s) => s.trim()).map((s) => s.replace(/\.$/, '')).join('. ')}</p>
        </li>
      {:else}
        <li>{t(lang, 'people.empty')}</li>
      {/each}
    </ul>
  {:else}
    {#if view.scene.title}
      <h2>{view.scene.title}</h2>
      <p class="scene">{view.scene.description}</p>
    {/if}
    <ul class="lines">
      {#each view.revealed as fact}
        <li>{fact}</li>
      {:else}
        <li>{t(lang, 'journal.empty')}</li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .tabs {
    display: flex;
    padding: 0 10px;
    border-bottom: 1px solid var(--line);
  }
  .tabs button {
    padding: 11px 13px 9px;
    border-bottom: 3px solid transparent;
    color: var(--soft);
  }
  .tabs button:focus-visible {
    outline-offset: -3px;
  }
  .tabs [aria-selected='true'] {
    border-color: var(--brass);
    color: var(--bone);
    font-weight: 700;
  }
  .panel {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 18px 22px;
    overflow-wrap: anywhere;
  }
  h3 {
    margin: 20px 0 4px;
  }
  .bag {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(88px, 1fr));
    gap: 14px 10px;
  }
  .bag li {
    font-size: 16px;
    line-height: 1.2;
    text-align: center;
  }
  .bag .none {
    grid-column: 1 / -1;
    text-align: left;
  }
  .slot {
    position: relative;
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    margin-bottom: 5px;
    border-radius: var(--radius);
    background: var(--walnut);
    box-shadow: inset 0 3px 8px #1b0d06;
  }
  .slot i {
    width: 64px;
    height: 64px;
    background-size: 512px 384px;
    image-rendering: pixelated;
  }
  .slot b {
    position: absolute;
    right: 7px;
    bottom: 3px;
  }
  .vitals {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: end;
    gap: 20px;
    margin: 12px 0 18px;
  }
  .vitals b {
    font-size: 32px;
    line-height: 1;
  }
  .bar {
    height: 10px;
    margin-top: 7px;
    border-radius: 5px;
    background: var(--felt);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--wine);
  }
  .life {
    margin-bottom: 16px;
    font-weight: 700;
  }
  .scores {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    text-align: center;
  }
  .scores b {
    display: block;
    font-size: 21px;
  }
  .usage {
    margin-top: 20px;
    color: var(--soft);
    font-size: 16px;
  }
  .scene {
    margin-bottom: 16px;
  }
  .lines {
    display: grid;
    gap: 12px;
  }
</style>
