<script lang="ts">
  import type { Lang, MapView, Spot } from './api'
  import { arrange } from './blocks'
  import { label, t } from './i18n'
  import { S, paintMap } from './paint'
  import { DEAD, PLAYER, colourOf, letterOf } from './people'
  import { loaded } from './tiles'

  interface Props {
    lang: Lang
    map: MapView
    player: string
    busy: boolean
    onwalk: (to: Spot) => void
  }
  let { lang, map, player, busy, onwalk }: Props = $props()

  const STEPS: Record<string, [number, number]> = {
    ArrowUp: [0, -1],
    ArrowDown: [0, 1],
    ArrowLeft: [-1, 0],
    ArrowRight: [1, 0],
  }

  let canvas = $state<HTMLCanvasElement>()
  let sheet = $state.raw<HTMLImageElement>()
  let under = $state<Spot>()
  loaded.then((image) => (sheet = image))

  const reachable = (s: Spot) => map.reach.some((r) => r.x === s.x && r.y === s.y)
  const canWalk = $derived(!busy && !!under && reachable(under))
  const caption = $derived.by(() => {
    if (!under) return map.name
    const { x, y } = under
    const person = map.people.find((p) => p.x === x && p.y === y)
    if (person) return person.name
    if (map.player.x === x && map.player.y === y) return player
    const cell = map.cells[y * map.width + x]
    return cell ? label(lang, 'tile', cell.object ?? cell.ground) : map.name
  })

  function spot(e: MouseEvent): Spot | undefined {
    const r = canvas!.getBoundingClientRect()
    const x = Math.floor(((e.clientX - r.left) / r.width) * map.width)
    const y = Math.floor(((e.clientY - r.top) / r.height) * map.height)
    return x >= 0 && y >= 0 && x < map.width && y < map.height ? { x, y } : undefined
  }
  function walk(to: Spot | undefined) {
    if (to && !busy && reachable(to)) onwalk(to)
  }
  function key(e: KeyboardEvent) {
    const step = STEPS[e.key]
    if (!step) return
    e.preventDefault()
    walk({ x: map.player.x + step[0], y: map.player.y + step[1] })
  }

  /** The map without people, painted again only when the map changes. */
  const board = $derived.by(() => {
    if (!sheet) return
    const canvas = document.createElement('canvas')
    canvas.width = map.width * S
    canvas.height = map.height * S
    const c = canvas.getContext('2d')
    if (!c) return
    paintMap(c, sheet, map, arrange(map))
    return canvas
  })

  function corners(c: CanvasRenderingContext2D, { x, y }: Spot, colour: string) {
    const [l, r, k] = [5, S - 5, 15]
    c.strokeStyle = colour
    c.lineWidth = 5
    c.beginPath()
    for (const [px, py, dx, dy] of [
      [l, l, k, k],
      [r, l, -k, k],
      [l, r, k, -k],
      [r, r, -k, -k],
    ]) {
      c.moveTo(x * S + px + dx, y * S + py)
      c.lineTo(x * S + px, y * S + py)
      c.lineTo(x * S + px, y * S + py + dy)
    }
    c.stroke()
  }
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
    // The squares only matter where one can walk.
    c.fillStyle = '#f6ecd00a'
    c.strokeStyle = '#120d1826'
    c.lineWidth = 2
    for (const { x, y } of map.reach) {
      c.strokeRect(x * S, y * S, S, S)
      if (!busy) c.fillRect(x * S + 1, y * S + 1, S - 2, S - 2)
    }
    if (canWalk && under) corners(c, under, '#ffe08a')
    for (const p of map.people) token(c, p, p.name, p.alive ? colourOf(p.name) : DEAD, ['#b98147', '#5a3420'])
    token(c, map.player, player, PLAYER, ['#ffe08a', '#a8752c'])
  })
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class="board"
  role="application"
  tabindex="0"
  aria-label={t(lang, 'map.label', { name: map.name })}
  aria-busy={busy}
  onkeydown={key}
>
  <!-- The keyboard way is on the surrounding element. -->
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <canvas
    bind:this={canvas}
    style:aspect-ratio="{map.width} / {map.height}"
    style:--shape={map.width / map.height}
    class={{ walk: canWalk }}
    onclick={(e) => walk(spot(e))}
    onpointermove={(e) => (under = spot(e))}
    onpointerleave={() => (under = undefined)}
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
  .board:focus-visible {
    outline-offset: -3px;
  }
  canvas {
    display: block;
    width: min(100cqw, 100cqh * var(--shape));
  }
  .walk {
    cursor: pointer;
  }
  .caption {
    position: absolute;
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
