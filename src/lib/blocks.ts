// Works out which drawings make up a map. The DM names one texture per tile; how that tile meets its neighbours
// (shores, creeping grass, wall faces, joined tables) is decided here, from what the player has seen only.
import positions from '../assets/tiles.json'
import type { Cell, MapView } from './api'

type Part = 'nw' | 'ne' | 'sw' | 'se'
/** One drawing on tile (x, y), or only a quarter of it. */
export interface Piece {
  tile: string
  x: number
  y: number
  part?: Part
  flip?: boolean
  /** How many tiles wide it is drawn, from (x, y) to the right and up. */
  size?: number
}
export interface Light {
  x: number
  y: number
  /** In tiles. */
  radius: number
}
export interface Arranged {
  ground: Piece[]
  /** From the back to the front. */
  objects: Piece[]
  fog: Piece[]
  lights: Light[]
}
type Near = Cell | null | undefined

const PARTS: [Part, number, number][] = [
  ['nw', -1, -1],
  ['ne', 1, -1],
  ['sw', -1, 1],
  ['se', 1, 1],
]
/** The higher ground ends in a ragged edge and shows the lower one below. Floors laid by people are all 0. */
const HEIGHT: Record<string, number> = {
  cave_floor: 1,
  dirt: 2,
  sand: 3,
  swamp: 4,
  grass: 5,
  snow: 6,
  carpet: 7,
  water: 8,
  lava: 9,
  chasm: 10,
}
/** Painted over a square of tiles, these are one big thing instead of many small ones. */
const GROWS = ['tent', 'well', 'statue', 'campfire', 'altar', 'rock', 'fireplace', 'bookshelf', 'stairs', 'trapdoor']
const LIGHTS: Record<string, number> = { campfire: 3.4, fireplace: 3, lantern: 2.8, altar: 1.8 }

const height = (ground: string) => HEIGHT[ground] ?? 0
const isWall = (c: Near) => !!c && c.ground.endsWith('_wall')
const isDoor = (c: Near) => c?.object === 'door' || c?.object === 'locked_door'
const isLiquid = (ground: string) => height(ground) >= HEIGHT.water

/** A steady random number for a tile, so that a map looks the same every time. */
function chance(x: number, y: number, salt: number) {
  let n = Math.imul(x + 11, 374761393) + Math.imul(y + 7, 668265263) + Math.imul(salt, 2147483629)
  n = Math.imul(n ^ (n >>> 13), 1274126177)
  return ((n ^ (n >>> 16)) >>> 0) / 2 ** 32
}
/** How many loose details, such as flowers or cracks, are drawn for a texture. */
const DETAILS = new Map<string, number>()
for (const name of Object.keys(positions)) {
  const [texture, n] = name.split(':')
  if (Number(n)) DETAILS.set(texture, Math.max(DETAILS.get(texture) ?? 0, Number(n)))
}

export function arrange(map: MapView): Arranged {
  const ground: Piece[] = []
  const objects: Piece[] = []
  const fog: Piece[] = []
  const lights: Light[] = []

  /** `undefined` outside the map, `null` where the player has not looked. */
  const near = (x: number, y: number): Near =>
    x < 0 || y < 0 || x >= map.width || y >= map.height ? undefined : map.cells[y * map.width + x]

  /** Puts a texture together from quarters, each chosen by the three tiles it touches. */
  function join(to: Piece[], tile: string, x: number, y: number, joins: (c: Near) => boolean, below?: (part: Part, cells: Near[]) => void) {
    const quarters = PARTS.map(([part, dx, dy]) => {
      const cells = [near(x + dx, y), near(x, y + dy), near(x + dx, y + dy)]
      const [side, over, corner] = cells.map(joins)
      const kind = side && over ? (corner ? '' : ':inner') : side ? ':h' : over ? ':v' : ':single'
      return { part, kind, cells }
    })
    if (quarters.every((q) => !q.kind)) return void to.push({ tile, x, y })
    for (const { part, kind, cells } of quarters) {
      if (kind) below?.(part, cells)
      to.push({ tile: tile + kind, x, y, part })
    }
  }

  function floor(name: string, x: number, y: number) {
    const before = ground.length
    if (!height(name)) ground.push({ tile: name, x, y })
    else {
      const lower = (c: Near): c is Cell => !!c && !isWall(c) && height(c.ground) < height(name)
      join(ground, name, x, y, (c) => !lower(c), (part, cells) => {
        const under = cells.find(lower)
        if (under) ground.push({ tile: under.ground, x, y, part })
      })
    }
    // Details would hang over a ragged edge.
    if (ground.length === before + 1) detail(ground, name, x, y, height(name) ? 0.36 : 0.13)
  }

  function detail(to: Piece[], name: string, x: number, y: number, odds: number) {
    const count = DETAILS.get(name)
    if (!count || chance(x, y, 1) > odds) return
    to.push({ tile: `${name}:${1 + Math.floor(chance(x, y, 2) * count)}`, x, y, flip: chance(x, y, 3) > 0.5 })
  }

  function wall(name: string, x: number, y: number, open: boolean) {
    const solid = (c: Near) => !c || isWall(c) || isDoor(c)
    join(ground, name, x, y, solid)
    const south = near(x, y + 1)
    if (!open && solid(south)) return
    ground.push({ tile: `${name}:face`, x, y })
    if (!solid(near(x - 1, y))) ground.push({ tile: 'end:w', x, y })
    if (!solid(near(x + 1, y))) ground.push({ tile: 'end:e', x, y })
  }

  /** Tiles whose thing is already part of a bigger one. */
  const taken = new Set<number>()
  function grown(thing: string, x: number, y: number) {
    const free = (dx: number, dy: number) =>
      near(x + dx, y + dy)?.object === thing && !taken.has((y + dy) * map.width + x + dx)
    let size = 1
    while (GROWS.includes(thing) && Array.from({ length: 2 * size + 1 }, (_, i) => free(Math.min(i, size), Math.min(2 * size - i, size))).every(Boolean)) size++
    return size
  }

  map.cells.forEach((cell, i) => {
    if (!cell) return
    const x = i % map.width
    const y = Math.floor(i / map.width)
    const [north, east, south, west] = [near(x, y - 1), near(x + 1, y), near(x, y + 1), near(x - 1, y)]
    const { object } = cell
    /** What lies in front of or behind a thing that stands in a wall. */
    const room = [south, west, north, east].find((c) => c && !isWall(c))?.ground ?? 'stone_floor'

    let thing = object
    if (isDoor(cell)) {
      const across = isWall(west) || isWall(east)
      const stone = [west, east, north, south].find(isWall)?.ground ?? (isWall(cell) ? cell.ground : undefined)
      if (stone && (across || !(isWall(north) || isWall(south)))) wall(stone, x, y, true)
      else {
        floor(isWall(cell) ? room : cell.ground, x, y)
        if (stone) thing = `${object}:side`
      }
    } else if (isWall(cell) && object !== 'stairs' && object !== 'trapdoor') wall(cell.ground, x, y, false)
    else {
      const name = isWall(cell) ? room : cell.ground
      floor(name, x, y)
      if (!isLiquid(name)) {
        if (isWall(north)) ground.push({ tile: 'shadow:n', x, y })
        if (isWall(west)) ground.push({ tile: 'shadow:w', x, y })
      }
    }

    if (thing === 'table') {
      join(objects, thing, x, y, (c) => c?.object === 'table')
      detail(objects, thing, x, y, 0.75)
    } else if (thing && !taken.has(i)) {
      const size = grown(thing, x, y)
      const long = thing === 'bed' && south?.object === 'bed'
      for (let dy = 0; dy < (long ? 2 : size); dy++) for (let dx = 0; dx < size; dx++) taken.add(i + dy * map.width + dx)
      const kinds = DETAILS.get(thing)
      const other = kinds && Math.floor(chance(x, y, 4) * (kinds + 1))
      if (long) objects.push({ tile: 'bed:long', x, y: y + 1 })
      else objects.push({ tile: other ? `${thing}:${other}` : thing, x, y: y + size - 1, ...(size > 1 && { size }) })
    }
    const radius = object && LIGHTS[object]
    if (radius) lights.push({ x, y, radius })

    const known = (c: Near) => c !== null
    const edge: Piece[] = []
    join(edge, 'fog', x, y, known)
    fog.push(...edge.filter((p) => p.tile !== 'fog'))
  })
  objects.sort((a, b) => a.y - b.y)
  return { ground, objects, fog, lights }
}
