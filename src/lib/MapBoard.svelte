<script lang="ts">
  import type { FightView, Lang, MapView, Spot } from './api'
  import { arrange } from './blocks'
  import { label, t } from './i18n'
  import { animate } from './live'
  import { PACE, along, still } from './motion'
  import { S, paintMap } from './paint'
  import { DEAD, FOE, FRIEND_RIM, PLAYER, colourOf, letterOf } from './people'
  import { TILE, loaded } from './tiles'

  interface Props {
    lang: Lang
    map: MapView
    player: string
    /** Who walked where in the turn being told, on this map. */
    moves?: { name: string; path: Spot[] }[]
    /** The fight going on here. */
    fight?: FightView | null
  }
  let { lang, map, player, moves = [], fight }: Props = $props()

  let canvas = $state<HTMLCanvasElement>()
  let moving = $state<HTMLCanvasElement>()
  let sheet = $state.raw<HTMLImageElement>()
  let under = $state<Spot>()
  loaded.then((image) => (sheet = image))

  const caption = $derived.by(() => {
    if (!under) return map.name
    const { x, y } = under
    const person = map.people.find((p) => p.x === x && p.y === y)
    if (person) return person.name
    if (map.player.x === x && map.player.y === y) return player
    const cell = map.cells[y * map.width + x]
    return cell ? label(lang, 'tile', cell.object ?? cell.ground) : map.name
  })

  /** Where tokens are while the story moves them, by name. */
  let walked = $state.raw<Record<string, Spot>>({})
  let begun = 0
  let queue: Promise<void> = Promise.resolve()
  let round = 0

  function step(name: string, path: Spot[], mine: number) {
    return new Promise<void>((done) => {
      const start = performance.now()
      const frame = (now: number) => {
        if (mine !== round) return done()
        const tiles = still ? path.length : Math.max(0, now - start) / PACE
        walked = { ...walked, [name]: along(path, tiles) }
        if (tiles >= path.length - 1) return done()
        requestAnimationFrame(frame)
      }
      requestAnimationFrame(frame)
    })
  }
  // One after the other, as they were told.
  $effect(() => {
    for (const { name, path } of moves.slice(begun)) {
      const mine = round
      queue = queue.then(() => step(name, path, mine))
    }
    begun = moves.length
  })
  // A new map from the engine already has everyone in their place.
  $effect(() => {
    void map
    return () => {
      round++
      begun = 0
      walked = {}
    }
  })
  const seen = ({ x, y }: Spot) => !!map.cells[Math.round(y) * map.width + Math.round(x)]
  const friends = $derived(fight?.team.map((f) => f.name) ?? [])
  const people = $derived([
    ...map.people.map((p) => ({ ...p, ...walked[p.name] })),
    ...Object.entries(walked)
      .filter(([name]) => name !== player && !map.people.some((p) => p.name === name))
      .map(([name, at]) => ({ name, alive: true, friend: friends.includes(name), ...at })),
  ].filter(seen))
  const me = $derived(walked[player] ?? map.player)

  function spot(e: MouseEvent): Spot | undefined {
    const r = canvas!.getBoundingClientRect()
    const x = Math.floor(((e.clientX - r.left) / r.width) * map.width)
    const y = Math.floor(((e.clientY - r.top) / r.height) * map.height)
    return x >= 0 && y >= 0 && x < map.width && y < map.height ? { x, y } : undefined
  }
  const arranged = $derived(arrange(map))
  /** The map without people, painted again only when the map changes. */
  const board = $derived.by(() => {
    if (!sheet) return
    const canvas = document.createElement('canvas')
    canvas.width = map.width * S
    canvas.height = map.height * S
    const c = canvas.getContext('2d')
    if (!c) return
    paintMap(c, sheet, map, arranged)
    return canvas
  })
  // Fire, water and snow move above it.
  $effect(() => {
    if (moving && board) return animate(moving, map, arranged.lights)
  })

  function token(c: CanvasRenderingContext2D, at: Spot, name: string, colour: string, rim: [string, string]) {
    const [x, y] = [at.x * S + S / 2, at.y * S + S / 2]
    const disc = (r: number, fill: string, dx = 0, dy = 0) => {
      c.fillStyle = fill
      c.beginPath()
      c.arc(x + dx, y + dy, r, 0, 7)
      c.fill()
    }
    disc(29, '#0007', 3, 6)
    disc(29, '#15111a')
    disc(27, rim[1])
    disc(26, rim[0], -0.5, -1)
    disc(21, '#15111a')
    disc(19.5, colour)
    c.fillStyle = '#fff'
    c.font = '800 28px Alegreya, serif'
    c.textAlign = 'center'
    c.textBaseline = 'middle'
    c.fillText(letterOf(name, lang), x, y + 1)
  }
  $effect(() => {
    if (!canvas || !board) return
    canvas.width = map.width * S
    canvas.height = map.height * S
    const c = canvas.getContext('2d')
    if (!c) return
    c.drawImage(board, 0, 0)
    // A faint grid shows distances.
    c.strokeStyle = '#120d1826'
    c.lineWidth = 2
    map.cells.forEach((cell, i) => {
      if (cell) c.strokeRect((i % map.width) * S, Math.floor(i / map.width) * S, S, S)
    })
    if (fight && !fight.result && !moves.length) {
      c.fillStyle = '#ffe9a838'
      for (const { x, y } of fight.reach) c.fillRect(x * S + 3, y * S + 3, S - 6, S - 6)
    }
    const fates = new Map(fight?.foes.map((f) => [f.name, f.fate]))
    c.globalAlpha = 0.75
    for (const f of fight?.foes ?? []) if (f.fell && seen(f.fell)) token(c, f.fell, f.name, DEAD, ['#6d6157', '#38302c'])
    c.globalAlpha = 1
    for (const p of people) {
      const fate = fates.get(p.name)
      if (fate === 'fled') continue
      if (fate === 'standing') token(c, p, p.name, FOE, ['#e0705a', '#7a2430'])
      else token(c, p, p.name, p.alive && !fate ? colourOf(p.name) : DEAD, p.friend ? [FRIEND_RIM, '#35592f'] : ['#b98147', '#5a3420'])
    }
    token(c, me, player, PLAYER, ['#ffe08a', '#a8752c'])
  })
</script>

<div class="board" role="img" aria-label={t(lang, 'map.label', { name: map.name })}>
  <canvas
    bind:this={canvas}
    style:aspect-ratio="{map.width} / {map.height}"
    style:--shape={map.width / map.height}
    onpointermove={(e) => (under = spot(e))}
    onpointerleave={() => (under = undefined)}
  ></canvas>
  <canvas
    class="moving"
    bind:this={moving}
    width={map.width * TILE}
    height={map.height * TILE}
    style:aspect-ratio="{map.width} / {map.height}"
    style:--shape={map.width / map.height}
  ></canvas>
  <div class="caption">{caption}</div>
</div>

<style>
  .board {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    aspect-ratio: 20 / 14;
    container-type: size;
  }
  canvas {
    display: block;
    grid-area: 1 / 1;
    width: min(100cqw, 100cqh * var(--shape));
  }
  .moving {
    pointer-events: none;
    image-rendering: pixelated;
  }
  .caption {
    position: absolute;
    /* In front of the curtain of Arrival.svelte. */
    z-index: 3;
    bottom: -20px;
    max-width: 90%;
    padding: 0 10px 2px;
    border: 4px solid;
    border-image: url('../assets/ui/brass.png') 4 fill / 6px;
    image-rendering: pixelated;
    color: #24150c;
    font: 700 17px/1.2 var(--serif);
    pointer-events: none;
  }
</style>
