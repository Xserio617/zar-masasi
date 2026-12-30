<script lang="ts" module>
  import type { Class, Gender, Species } from './api'

  export interface Who {
    name: string
    species: Species
    class: Class
    gender: Gender
    age: number | null
    personality: string
    past: string
  }
  export const nobody = (): Who => ({
    name: '',
    species: 'Human',
    class: 'Fighter',
    gender: 'open',
    age: null,
    personality: '',
    past: '',
  })
  export const aboutOf = ({ gender, age, personality, past }: Who) => ({ gender, age: age ?? null, personality, past })
</script>

<script lang="ts">
  import Hero from './Hero.svelte'
  import Icon from './Icon.svelte'
  import { type Character, type Lang, CLASSES, SPECIES, newCharacter, randomName } from './api'
  import { label, t } from './i18n'

  interface Props {
    lang: Lang
    who: Who
    /** The level they start at. */
    level?: number
    onerror: (e: unknown) => void
  }
  let { lang, who = $bindable(), level = 1, onerror }: Props = $props()

  const GENDERS: Gender[] = ['open', 'woman', 'man', 'nonbinary']
  /** What the chosen character starts as. */
  let start = $state<Character>()
  const gold = $derived(start?.items.find((i) => i.kind === 'gold')?.count ?? 0)

  $effect(() => {
    let current = true
    newCharacter(who.species, who.class, level).then((c) => current && (start = c), onerror)
    return () => (current = false)
  })
</script>

<div class="field">
  <label for="name">{t(lang, 'home.character')}</label>
  <div class="named">
    <input id="name" bind:value={who.name} required maxlength="40" />
    <button class="btn quiet" type="button" onclick={() => randomName(who.gender).then((n) => (who.name = n), onerror)}
      >{t(lang, 'home.random')}</button
    >
  </div>
</div>
<fieldset>
  <legend>{t(lang, 'home.class')}</legend>
  <div class="choices">
    {#each CLASSES as c}
      <label class="choice">
        <input type="radio" name="class" value={c} bind:group={who.class} />
        <b>{label(lang, 'class', c)}</b>
        <span>{label(lang, 'role', c)}</span>
      </label>
    {/each}
  </div>
</fieldset>
<fieldset>
  <legend>{t(lang, 'home.species')}</legend>
  <div class="choices">
    {#each SPECIES as s}
      <label class="choice">
        <input type="radio" name="species" value={s} bind:group={who.species} />
        <b>{label(lang, 'species', s)}</b>
        <span>{label(lang, 'trait', s)}</span>
      </label>
    {/each}
  </div>
</fieldset>
{#if start}
  <section class="start" aria-label={t(lang, 'home.start')}>
    <Hero character={start} />
    <div>
      <h2>{t(lang, 'home.start')}</h2>
      <p>{t(lang, 'home.stats', { hp: start.max_hp, ac: start.ac, gold })}</p>
      <ul class="gear">
        {#each start.items.filter((i) => i.kind !== 'gold') as item (item.kind)}
          <li>
            <Icon name={item.kind} scale={1} />{label(lang, 'tile', item.kind)}{item.count > 1 ? ` ×${item.count}` : ''}
          </li>
        {/each}
      </ul>
      {#if label(lang, 'magic', who.class)}<p>{t(lang, 'sheet.magic')}: {label(lang, 'magic', who.class)}</p>{/if}
      <p>{t(lang, 'home.path')}: {label(lang, 'path', who.class)}. {label(lang, 'pathNote', who.class)}.</p>
    </div>
  </section>
{/if}
<div class="pair">
  <label class="field">
    {t(lang, 'who.gender')}
    <select bind:value={who.gender}>
      {#each GENDERS as g}<option value={g}>{label(lang, 'gender', g)}</option>{/each}
    </select>
  </label>
  <label class="field">{t(lang, 'who.age')}<input type="number" bind:value={who.age} min="1" max="9999" step="1" /></label>
</div>
<label class="field">
  {t(lang, 'who.personality')}
  <textarea bind:value={who.personality} rows="2" maxlength="4000" placeholder={t(lang, 'who.personalityHint')}></textarea>
</label>
<label class="field">
  {t(lang, 'who.past')}
  <textarea bind:value={who.past} rows="3" maxlength="4000" placeholder={t(lang, 'who.pastHint')}></textarea>
</label>

<style>
  .named {
    display: flex;
    gap: 10px;
  }
  .named .btn {
    flex: none;
  }
  .pair {
    display: grid;
    grid-template-columns: 2fr 1fr;
    gap: 20px;
  }
  .start {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 24px;
    align-items: center;
  }
  .start h2 {
    font: 700 23px/1.2 var(--serif);
  }
  .gear {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 16px;
    margin: 8px 0;
  }
  .gear li {
    display: flex;
    align-items: center;
    gap: 6px;
  }
</style>
