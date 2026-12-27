<script lang="ts">
  import picture from '../assets/hero.png'
  import type { Character } from './api'
  import { LAYER_COUNT, layersOf } from './gear'

  let { character }: { character: Character } = $props()
  const layers = $derived(layersOf(character.worn, character.story_items))
</script>

<div aria-hidden="true">
  {#each layers as at (at)}
    <i style:background-image="url('{picture}')" style:background-position-x="{(100 * at) / (LAYER_COUNT - 1)}%" style:--count={LAYER_COUNT}
    ></i>
  {/each}
</div>

<style>
  div {
    position: relative;
    width: 144px;
    height: 192px;
  }
  /* Ground to stand on. */
  div::before {
    content: '';
    position: absolute;
    bottom: 2px;
    left: 18px;
    right: 18px;
    height: 18px;
    border-radius: 50%;
    background: #0008;
  }
  i {
    position: absolute;
    inset: 0;
    background-size: calc(var(--count) * 100%) 100%;
    image-rendering: pixelated;
  }
</style>
