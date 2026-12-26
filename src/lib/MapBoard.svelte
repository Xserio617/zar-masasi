<script lang="ts">
  import type { Lang, MapView, Spot } from './api'
  import { label, t } from './i18n'
  import { TILE, loaded, tileAt } from './tiles'

  interface Props {
    lang: Lang
    map: MapView
    player: string
    busy: boolean
    onwalk: (to: Spot) => void
  }
  let { lang, map, player, busy, onwalk }: Props = $props()

  // Twice the drawing size keeps names on the tokens sharp.
  const S = TILE * 2
  const COLOURS = ['#8f3438', '#7a5227', '#5b4a86', '#3f6b3a', '#8a5a1f', '#4b5f72']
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

  function draw(c: CanvasRenderingContext2D, image: HTMLImageElement) {
    c.imageSmoothingEnabled = false
    c.fillStyle = '#0b1c16'
    c.fillRect(0, 0, map.width * S, map.height * S)
    map.cells.forEach((cell, i) => {
      if (!cell) return
      const x = (i % map.width) * S
      const y = Math.floor(i / map.width) * S
      for (const name of [cell.ground, cell.object]) {
        const from = name && tileAt(name)
        if (from) c.drawImage(image, from[0], from[1], TILE, TILE, x, y, S, S)
      }
      c.strokeStyle = '#0a141040'
      c.lineWidth = 1
      c.strokeRect(x + 0.5, y + 0.5, S - 1, S - 1)
    })
    if (canWalk && under) {
      c.fillStyle = '#f1ead659'
      c.fillRect(under.x * S + 4, under.y * S + 4, S - 8, S - 8)
    }
    const token = (at: Spot, name: string, colour: string, ring: string) => {
      const [x, y] = [at.x * S + S / 2, at.y * S + S / 2]
      for (const [r, fill, shift] of [
        [27, '#0008', 3],
        [27, ring, 0],
        [23, colour, 0],
      ] as const) {
        c.fillStyle = fill
        c.beginPath()
        c.arc(x + shift, y + shift, r, 0, 7)
        c.fill()
      }
      c.fillStyle = '#fff'
      c.font = '800 29px Alegreya, serif'
      c.textAlign = 'center'
      c.textBaseline = 'middle'
      c.fillText([...name.trim()][0]?.toLocaleUpperCase(lang) ?? '', x, y + 1)
    }
    for (const p of map.people) {
      const n = [...p.name].reduce((sum, ch) => sum + ch.codePointAt(0)!, 0)
      token(p, p.name, p.alive ? COLOURS[n % COLOURS.length] : '#4a4a4a', '#241710')
    }
    token(map.player, player, '#2f7d8c', '#f1ead6')
  }
  $effect(() => {
    if (!canvas || !sheet) return
    canvas.width = map.width * S
    canvas.height = map.height * S
    const c = canvas.getContext('2d')
    if (c) draw(c, sheet)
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
    left: 0;
    bottom: 0;
    max-width: 100%;
    padding: 4px 14px;
    background: var(--deep);
    border-top-right-radius: 6px;
    font: 700 19px var(--serif);
    pointer-events: none;
  }
</style>
