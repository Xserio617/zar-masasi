// What moves on a map by itself: firelight, embers, glints on water, falling snow.
import type { MapView } from './api'
import type { Light } from './blocks'
import { still } from './motion'
import { TILE } from './tiles'

/** Frames in a second. Few, as in the drawings. */
const BEAT = 10
const LIQUID = ['water', 'lava', 'swamp']

export interface Alive {
  glints: { x: number; y: number; ground: string }[]
  lights: Light[]
  /** Tiles that smoke and throw embers. */
  embers: { x: number; y: number }[]
  snow: boolean
}

export function alive(map: MapView, lights: Light[]): Alive {
  const at = (i: number) => ({ x: i % map.width, y: Math.floor(i / map.width) })
  const seen = map.cells.flatMap((cell, i) => (cell ? [{ ...cell, ...at(i) }] : []))
  return {
    glints: seen.filter((c) => LIQUID.includes(c.ground) && !c.object).map(({ x, y, ground }) => ({ x, y, ground })),
    lights,
    embers: seen.filter((c) => c.object === 'campfire').map(({ x, y }) => ({ x, y })),
    snow: seen.filter((c) => c.ground === 'snow').length > seen.length / 4,
  }
}

const COLOURS: Record<string, string> = { water: '#a9dce0', swamp: '#5f8f78', lava: '#ffe08a' }
/** A number from 0 to 1 that belongs to these numbers. */
const odd = (a: number, b = 0) => {
  const n = Math.sin(a * 127.1 + b * 311.7) * 43758.5453
  return n - Math.floor(n)
}

/** Paints one frame. The canvas has one pixel for each pixel of the drawings. */
function paintAlive(c: CanvasRenderingContext2D, map: MapView, { glints, lights, embers, snow }: Alive, beat: number) {
  const [width, height] = [map.width * TILE, map.height * TILE]
  c.clearRect(0, 0, width, height)

  for (const { x, y, ground } of glints) {
    // Each tile glints now and then, each time in another place.
    const life = beat / 14 + odd(x, y) * 5
    const [turn, age] = [Math.floor(life), life % 1]
    const seed = x * 37 + y * 101 + turn * 13
    if (odd(seed) > 0.45) continue
    const long = Math.round(Math.sin(age * Math.PI) * (3 + odd(seed, 1) * 5))
    if (!long) continue
    c.globalAlpha = 0.65
    c.fillStyle = COLOURS[ground]
    const [left, top] = [x * TILE + 8 + Math.floor(odd(seed, 2) * 12), y * TILE + 8 + Math.floor(odd(seed, 3) * 16)]
    if (ground === 'lava') c.fillRect(left, top - Math.floor(age * 4), 2, 2)
    else c.fillRect(left - (long >> 1), top, long, 1)
  }

  lights.forEach(({ x, y, radius }, i) => {
    const flicker = odd(beat, i) * 0.6 + odd(Math.floor(beat / 3), i + 9) * 0.4
    const [cx, cy, r] = [x * TILE + TILE / 2, y * TILE + TILE / 3, radius * TILE * (0.55 + flicker * 0.12)]
    const glow = c.createRadialGradient(cx, cy, 0, cx, cy, r)
    glow.addColorStop(0, '#ffc46a')
    glow.addColorStop(1, '#ff9a3a00')
    c.globalAlpha = 0.04 + flicker * 0.12
    c.fillStyle = glow
    c.fillRect(cx - r, cy - r, r * 2, r * 2)
  })

  for (const { x, y } of embers)
    for (let i = 0; i < 5; i++) {
      const life = beat / 16 + i / 5 + odd(x, y)
      const [turn, age] = [Math.floor(life), life % 1]
      const drift = (odd(turn, i) - 0.5) * 18 * age + Math.sin(age * 9 + i) * 2
      c.globalAlpha = 1 - age
      c.fillStyle = age < 0.5 ? '#ffd27a' : '#e8703a'
      c.fillRect(Math.round(x * TILE + 16 + drift), Math.round(y * TILE + 14 - age * 30), 1, 1)
    }

  if (snow) {
    c.fillStyle = '#ffffff'
    for (let i = 0; i < map.width * 4; i++) {
      const fast = 0.7 + odd(i, 5) * 0.9
      const y = Math.floor((odd(i, 6) * height + beat * fast * 2) % height)
      const x = Math.floor((odd(i, 7) * width + beat * 0.5 + Math.sin(beat / 12 + i) * 5 + width) % width)
      const cell = map.cells[Math.floor(y / TILE) * map.width + Math.floor(x / TILE)]
      // Under a roof it does not snow.
      if (!cell || !OPEN.includes(cell.ground)) continue
      c.globalAlpha = 0.85
      c.fillRect(x, y, i % 3 ? 1 : 2, i % 3 ? 1 : 2)
    }
  }
  c.globalAlpha = 1
}
/** Keeps a canvas moving until the returned function is called. */
export function animate(canvas: HTMLCanvasElement, map: MapView, lights: Light[]) {
  const c = canvas.getContext('2d')
  if (!c || still) return () => {}
  const life = alive(map, lights)
  let beat = 0
  const timer = setInterval(() => {
    if (!document.hidden) paintAlive(c, map, life, ++beat)
  }, 1000 / BEAT)
  return () => clearInterval(timer)
}
const OPEN = ['snow', 'grass', 'dirt', 'sand', 'swamp', 'water', 'cobblestone']
