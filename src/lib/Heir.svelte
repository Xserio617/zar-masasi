<script lang="ts">
  import WhoForm, { aboutOf, nobody } from './WhoForm.svelte'
  import { type Arrival, type Heir, type Kinship, type Lang, type PlayerView } from './api'
  import { label, t } from './i18n'

  interface Props {
    lang: Lang
    /** The hero in it is dead. */
    view: PlayerView
    busy: boolean
    onchoose: (heir: Heir) => void
    onback: () => void
    onerror: (e: unknown) => void
  }
  let { lang, view, busy, onchoose, onback, onerror }: Props = $props()

  const ARRIVALS: Arrival[] = ['captive', 'road', 'same_enemy', 'search']
  const KINSHIPS: Kinship[] = ['stranger', 'family', 'friend']
  const dead = $derived(view.character.name)
  const level = $derived(Math.max(1, view.character.level - 1))

  /** The name of a companion, or empty for somebody new. */
  let chosen = $state<string>()
  let who = $state(nobody())
  let arrival = $state<Arrival>('captive')
  let kinship = $state<Kinship>('stranger')

  function submit(e: SubmitEvent) {
    e.preventDefault()
    if (busy || chosen === undefined) return
    onchoose(
      chosen
        ? { type: 'companion', name: chosen }
        : { type: 'new', name: who.name, species: who.species, class: who.class, about: aboutOf(who), arrival, kinship },
    )
  }
</script>

{#snippet choices(title: string, name: string, values: string[], get: () => string, set: (v: string) => void)}
  <fieldset>
    <legend>{title}</legend>
    <div class="choices two">
      {#each values as v}
        <label class="choice">
          <input type="radio" {name} value={v} checked={get() === v} onchange={() => set(v)} />
          <b>{label(lang, name === 'arrival' ? 'arrival' : 'kinship', v)}</b>
          <span>{label(lang, name === 'arrival' ? 'arrivalNote' : 'kinshipNote', v).replace('{name}', dead)}</span>
        </label>
      {/each}
    </div>
  </fieldset>
{/snippet}

<form onsubmit={submit}>
  <h1>{t(lang, 'heir.title')}</h1>
  <p>{t(lang, 'heir.price', { level })}</p>
  <fieldset>
    <legend>{t(lang, 'heir.who')}</legend>
    <div class="choices two">
      {#each view.party as { character: c, manner } (c.name)}
        <label class="choice">
          <input type="radio" name="heir" value={c.name} bind:group={chosen} />
          <b>{c.name}</b>
          <span
            >{label(lang, 'species', c.species)}
            {label(lang, 'class', c.class)}. {manner[0]?.toLocaleUpperCase(lang)}{manner.slice(1)}.</span
          >
        </label>
      {/each}
      <label class="choice">
        <input type="radio" name="heir" value="" bind:group={chosen} />
        <b>{t(lang, 'heir.new')}</b>
        <span>{t(lang, 'heir.newNote')}</span>
      </label>
    </div>
  </fieldset>
  {#if chosen === ''}
    <WhoForm {lang} bind:who {level} {onerror} />
    {@render choices(t(lang, 'heir.arrival'), 'arrival', ARRIVALS, () => arrival, (v) => (arrival = v as Arrival))}
    {@render choices(t(lang, 'heir.kinship', { name: dead }), 'kinship', KINSHIPS, () => kinship, (v) => (kinship = v as Kinship))}
  {/if}
  <div class="row">
    <button class="btn" disabled={busy || chosen === undefined}>{t(lang, 'heir.go')}</button>
    <button class="btn quiet" type="button" onclick={onback}>{t(lang, 'heir.back')}</button>
  </div>
</form>

<style>
  form {
    display: grid;
    flex: 1;
    align-content: start;
    gap: 20px;
    min-height: 0;
    padding: 24px var(--side);
    overflow: auto;
  }
  h1 {
    font-size: 34px;
  }
  .two {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .row {
    display: flex;
    gap: 12px;
  }
</style>
