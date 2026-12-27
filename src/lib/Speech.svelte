<script lang="ts">
  import Portrait from './Portrait.svelte'
  import Prose from './Prose.svelte'
  import type { GameEvent, Lang } from './api'
  import { PLAYER, colourOf } from './people'

  interface Props {
    lang: Lang
    speaker: string
    text: string
    events?: GameEvent[]
    live?: boolean
    /** The player's own character stands on the other side. */
    you?: boolean
    src?: string
  }
  let { lang, speaker, text, events = [], live = false, you = false, src }: Props = $props()
  const colour = $derived(you ? PLAYER : colourOf(speaker))
</script>

<div class={['speech', { you }]} role="group" aria-label={speaker} style:--colour={colour}>
  <Portrait {lang} name={speaker} {colour} {src} />
  <div class="balloon">
    <b>{speaker}</b>
    <p><Prose {text} {events} {live} /></p>
  </div>
</div>

<style>
  .speech {
    --edge: color-mix(in srgb, var(--colour) 70%, white);
    --fill: color-mix(in srgb, var(--colour) 26%, var(--deep));
    display: flex;
    align-items: flex-start;
    gap: 20px;
    margin: 20px 0;
  }
  .you {
    flex-direction: row-reverse;
  }
  .balloon {
    position: relative;
    min-width: 0;
    padding: 8px 18px 12px;
    border: 2px solid var(--edge);
    border-radius: 16px;
    background: var(--fill);
  }
  /* The tail points at whoever speaks: a triangle in the edge colour with a smaller one over it. */
  .balloon::before,
  .balloon::after {
    content: '';
    position: absolute;
    top: 24px;
    left: -16px;
    width: 16px;
    height: 24px;
    background: var(--edge);
    clip-path: polygon(100% 0, 0 50%, 100% 100%);
  }
  .balloon::after {
    top: 27px;
    left: -12px;
    height: 18px;
    background: var(--fill);
  }
  .you .balloon::before,
  .you .balloon::after {
    right: -16px;
    left: auto;
    clip-path: polygon(0 0, 100% 50%, 0 100%);
  }
  .you .balloon::after {
    right: -12px;
  }
  b {
    color: color-mix(in srgb, var(--colour) 45%, white);
    font: 700 18px/1.3 var(--sans);
  }
  p {
    color: #ccd6cb;
    font-size: 18px;
    white-space: pre-line;
  }
  /* What is said stands out from what is done meanwhile. */
  p :global(.speech) {
    color: #fff6dc;
    font-size: 21px;
  }
</style>
