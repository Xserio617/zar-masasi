<script lang="ts">
  // A small place to look at before the adventure starts, made of the same blocks as every map.
  import type { Cell, MapView } from './api'
  import { arrange } from './blocks'
  import { animate } from './live'
  import { S, paintMap } from './paint'
  import { TILE, loaded } from './tiles'

  const ROWS = [
    'TTTTTgTTTTgTT',
    'TgTTgggTgggTT',
    'TgWWWWWWWggTT',
    'gTWkfppBWgwgT',
    'ggWpppppWgggg',
    'TgWpcccpWgggT',
    'ggWpcccpWggbg',
    'TgWttpppWgggT',
    'ggWWWDWWWgrgg',
    'gggggdggggggT',
    'bgegCddLggggg',
    'gggggsdddgggT',
    'Tgsssss~sddgg',
    'sss~~~~~~ssdg',
    '~~~~~~~~~~sss',
    '~~~~~~~~~~~~~',
    '~~~~~~~~~~~~~',
  ]
  const KEY: Record<string, [string, string?]> = {
    g: ['grass'], T: ['grass', 'tree'], b: ['grass', 'bush'], r: ['grass', 'rock'], w: ['grass', 'well'],
    e: ['grass', 'tent'], C: ['grass', 'campfire'], d: ['dirt'], L: ['dirt', 'lantern'], s: ['sand'], '~': ['water'],
    W: ['wood_wall'], D: ['wood_wall', 'door'], p: ['wood_floor'], c: ['carpet'], t: ['wood_floor', 'table'],
    f: ['wood_floor', 'fireplace'], k: ['wood_floor', 'bookshelf'], B: ['wood_floor', 'bed'],
  }
  const cells = [...ROWS.join('')].map((k): Cell => ({ ground: KEY[k][0], object: KEY[k][1] ?? null }))
  const map: MapView = { name: '', width: ROWS[0].length, height: ROWS.length, cells, player: { x: 0, y: 0 }, people: [] }

  let canvas = $state<HTMLCanvasElement>()
  let moving = $state<HTMLCanvasElement>()
  const arranged = arrange(map)
  loaded.then((image) => {
    const c = canvas?.getContext('2d')
    if (c) paintMap(c, image, map, arranged)
  })
  $effect(() => {
    if (moving) return animate(moving, map, arranged.lights)
  })
</script>

<canvas bind:this={canvas} width={map.width * S} height={map.height * S} aria-hidden="true"></canvas>
<canvas class="moving" bind:this={moving} width={map.width * TILE} height={map.height * TILE} aria-hidden="true"></canvas>

<style>
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 60%;
  }
  .moving {
    image-rendering: pixelated;
  }
</style>
