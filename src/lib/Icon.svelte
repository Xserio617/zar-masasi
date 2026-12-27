<script lang="ts">
  import { ITEM_COLUMNS, TILE, itemOf, itemSheet, placeOf, sheet } from './tiles'

  let { name, scale = 2 }: { name: string; scale?: 1 | 2 } = $props()
  const size = $derived(TILE * scale)
  const sign = $derived(placeOf(name))
  const item = $derived(itemOf(name) ?? itemOf('thing_bundle'))
</script>

{#if sign}
  <i
    style:--size="{size}px"
    style:background-image="url('{sheet}')"
    style:background-size="{size * 16}px auto"
    style:background-position="{-sign[0] * scale}px {-sign[1] * scale}px"
  ></i>
{:else}
  <i
    class="item"
    style:--size="{size}px"
    style:background-image="url('{itemSheet}')"
    style:background-size="{size * ITEM_COLUMNS}px auto"
    style:background-position="{-item[0] * size}px {-item[1] * size}px"
  ></i>
{/if}

<style>
  i {
    display: block;
    flex: none;
    width: var(--size);
    height: var(--size);
    image-rendering: pixelated;
  }
  .item {
    image-rendering: auto;
  }
</style>
