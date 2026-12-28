// Puts a map on a canvas: ground, things, light, and the dark beyond what the player knows.
import type { MapView } from './api'
import type { Arranged, Piece } from './blocks'
import { TILE, placeOf } from './tiles'

/** Twice the drawing size keeps the letters on the tokens sharp. */
export const S = TILE * 2
export const DARK = '#06140c'

export function paintMap(c: CanvasRenderingContext2D, image: HTMLImageElement, map: MapView, { ground, objects, fog, lights }: Arranged) {
  const [width, height] = [map.width * S, map.height * S]
  c.imageSmoothingEnabled = false

  function put({ tile, x: column, y: row, dx = 0, dy = 0, part, flip, size = 1 }: Piece) {
    const whole = (d: number) => Math.round(d * TILE) / TILE
    const [x, y] = [column + whole(dx), row + whole(dy)]
    const [sx, sy, tall] = placeOf(tile)
    if (part) {
      const [px, py, half] = [part[1] === 'e' ? TILE / 2 : 0, part[0] === 's' ? TILE / 2 : 0, TILE / 2]
      c.drawImage(image, sx + px, sy + py, half, half, x * S + px * 2, y * S + py * 2, S / 2, S / 2)
      return
    }
    const top = y * S + S - tall * 2 * size
    if (!flip) return c.drawImage(image, sx, sy, TILE, tall, x * S, top, S * size, tall * 2 * size)
    c.save()
    c.translate(x * S + S, top)
    c.scale(-1, 1)
    c.drawImage(image, sx, sy, TILE, tall, 0, 0, S, tall * 2)
    c.restore()
  }

  c.fillStyle = DARK
  c.fillRect(0, 0, width, height)
  ground.forEach(put)
  objects.forEach(put)

  // Evening light everywhere, and warm light around every fire.
  if (lights.length) {
    c.fillStyle = '#14203c3d'
    // A torch on a wall does not make it evening.
    if (lights.some((l) => l.radius > 1.7)) c.fillRect(0, 0, width, height)
    for (const { x, y, radius } of lights) {
      const [cx, cy, r] = [x * S + S / 2, y * S + S / 3, radius * S]
      for (const [mode, strong, weak] of [
        ['soft-light', '#ffc46acc', '#ffb04a55'],
        ['lighter', '#ff9a3a42', '#ff7a2a14'],
      ] as const) {
        const glow = c.createRadialGradient(cx, cy, 0, cx, cy, r)
        glow.addColorStop(0, strong)
        glow.addColorStop(0.45, weak)
        glow.addColorStop(1, '#ff7a2a00')
        c.globalCompositeOperation = mode
        c.fillStyle = glow
        c.fillRect(cx - r, cy - r, r * 2, r * 2)
      }
      c.globalCompositeOperation = 'source-over'
    }
  }

  // Tall things and light may reach over tiles the player has not seen.
  c.fillStyle = DARK
  map.cells.forEach((cell, i) => {
    if (!cell) c.fillRect((i % map.width) * S, Math.floor(i / map.width) * S, S, S)
  })
  fog.forEach(put)
}
