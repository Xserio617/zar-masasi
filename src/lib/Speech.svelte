<script lang="ts">
  import Prose from './Prose.svelte'
  import Token from './Token.svelte'
  import type { GameEvent, Lang } from './api'
  import { colourOf } from './people'

  interface Props {
    lang: Lang
    speaker: string
    text: string
    events: GameEvent[]
    live?: boolean
  }
  let { lang, speaker, text, events, live = false }: Props = $props()
  const colour = $derived(colourOf(speaker))
</script>

<div class="speech" role="group" aria-label={speaker} style:--colour={colour}>
  <Token {lang} name={speaker} {colour} size={56} />
  <div class="words">
    <b>{speaker}</b>
    <p><Prose {text} {events} {live} /></p>
  </div>
</div>

<style>
  .speech {
    display: flex;
    align-items: flex-start;
    margin: 18px 0;
  }
  .speech > :global(span) {
    position: relative;
    z-index: 1;
    margin: 4px -16px 0 0;
  }
  .words {
    flex: 1;
    min-width: 0;
    padding: 8px 18px 12px 30px;
    border: 2px solid var(--ink);
    background: color-mix(in srgb, var(--colour) 24%, var(--deep));
    box-shadow: inset 0 2px color-mix(in srgb, var(--colour) 60%, var(--deep));
  }
  b {
    color: color-mix(in srgb, var(--colour) 45%, white);
    font: 700 18px/1.3 var(--sans);
  }
  p {
    white-space: pre-line;
  }
</style>
