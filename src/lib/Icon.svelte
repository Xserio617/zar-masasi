<script lang="ts">
  import { TILE, placeOf, sheet } from './tiles'

  let { name, scale = 2 }: { name: string; scale?: 1 | 2 } = $props()
  const at = $derived(placeOf(name) ?? placeOf('thing_bundle'))
</script>

<i
  style:--size="{TILE * scale}px"
  style:background-image="url('{sheet}')"
  style:background-size="{TILE * 16 * scale}px auto"
  style:background-position="{-at[0] * scale}px {-at[1] * scale}px"
></i>

<style>
  i {
    display: block;
    flex: none;
    width: var(--size);
    height: var(--size);
    image-rendering: pixelated;
  }
</style>
