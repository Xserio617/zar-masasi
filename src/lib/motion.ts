import type { Spot } from './api'

/** Milliseconds a token takes for one tile. */
export const PACE = 170
export const still = globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? true

/** Where a token is after this many tiles of its path. */
export function along(path: Spot[], tiles: number): Spot {
  const i = Math.min(Math.floor(tiles), path.length - 1)
  const [a, b] = [path[i], path[Math.min(i + 1, path.length - 1)]]
  const part = tiles - i
  return a === b ? { ...a } : { x: a.x + (b.x - a.x) * part, y: a.y + (b.y - a.y) * part }
}
