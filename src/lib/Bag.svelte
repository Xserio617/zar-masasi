<script lang="ts">
  import Icon from './Icon.svelte'
  import type { Character, Lang } from './api'
  import { label, t } from './i18n'

  let { lang, character }: { lang: Lang; character: Character } = $props()

  interface Thing {
    id: string
    icon: string
    name: string
    count: number
    about: string
  }
  const kit = $derived<Thing[]>(
    character.items
      .filter((i) => i.kind !== 'gold')
      .map(({ kind, count }) => ({ id: kind, icon: kind, name: label(lang, 'tile', kind), count, about: label(lang, 'about', kind) })),
  )
  const story = $derived<Thing[]>(
    character.story_items.map(({ name, note, icon }) => ({
      id: `story ${name}`,
      icon: `thing_${icon}`,
      name,
      count: 1,
      about: note.trim() || t(lang, 'bag.noNote'),
    })),
  )
  let picked = $state('')
  const shown = $derived([...kit, ...story].find((i) => i.id === picked) ?? kit[0] ?? story[0])
</script>

{#snippet slots(title: string, things: Thing[])}
  {#if things.length}
    <section>
      <h3>{title}</h3>
      <ul>
        {#each things as thing (thing.id)}
          <li>
            <button
              aria-pressed={thing === shown}
              aria-label={thing.count > 1 ? t(lang, 'bag.count', { name: thing.name, count: thing.count }) : thing.name}
              title={thing.name}
              onclick={() => (picked = thing.id)}
            >
              <Icon name={thing.icon} />
              {#if thing.count > 1}<b aria-hidden="true">{thing.count}</b>{/if}
            </button>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
{/snippet}

{#if shown}
  <div class="bag">
    <div class="all">
      {@render slots(t(lang, 'bag.kit'), kit)}
      {@render slots(t(lang, 'bag.story'), story)}
    </div>
    <div class="shown" aria-live="polite">
      <h2>{shown.name}</h2>
      <p>{shown.about}</p>
    </div>
  </div>
{:else}
  <p class="empty">{t(lang, 'bag.empty')}</p>
{/if}

<style>
  .bag {
    display: flex;
    flex-direction: column;
    height: 100%;
  }
  .all {
    display: grid;
    flex: 1;
    align-content: start;
    gap: 12px;
    min-height: 88px;
    overflow: auto;
    padding: 12px 18px;
  }
  h3 {
    margin-bottom: 6px;
    color: var(--soft);
    font: 400 16px/1.2 var(--sans);
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  button {
    position: relative;
    display: grid;
    place-items: center;
    width: 72px;
    height: 72px;
    padding: 0;
    border: 10px solid;
    border-image: url('../assets/ui/slot.png') 5 fill / 10px;
    image-rendering: pixelated;
  }
  button > :global(i) {
    margin: -6px;
  }
  button:hover > :global(i) {
    filter: brightness(1.18);
  }
  [aria-pressed='true'] {
    border-image-source: url('../assets/ui/slot-on.png');
  }
  b {
    position: absolute;
    right: -3px;
    bottom: -5px;
    font-size: 19px;
    line-height: 1;
    text-shadow:
      2px 0 var(--ink),
      -2px 0 var(--ink),
      0 2px var(--ink),
      0 -2px var(--ink);
  }
  @media (max-width: 1000px) {
    ul {
      gap: 5px;
    }
    button {
      width: 64px;
      height: 64px;
    }
    button > :global(i) {
      margin: -10px;
    }
  }
  .shown {
    min-height: 92px;
    padding: 10px 18px 14px;
    border-top: 2px solid var(--ink);
    background: var(--night);
    overflow-wrap: anywhere;
  }
  h2 {
    font-size: 22px;
  }
  .empty {
    padding: 18px;
  }
</style>
