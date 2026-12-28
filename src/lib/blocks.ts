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
  /** How far it lies from its tile, in tiles. */
  dx?: number
  dy?: number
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
/** What is found of a ground beside it. */
const STRAYS: Record<string, string> = {
  stone_floor: 'stray_stone', cobblestone: 'stray_stone', castle_floor: 'stray_stone',
  wood_floor: 'stray_wood', parquet: 'stray_wood',
  grass: 'stray_tuft', dirt: 'stray_earth', sand: 'stray_sand', snow: 'stray_snow',
}
/** What hangs on the walls of a room. */
const HUNG: Record<string, string[]> = {
  wood_wall: ['shelf', 'herbs', 'pans', 'arms', 'torch'],
  stone_wall: ['shelf', 'banner', 'arms', 'torch', 'herbs'],
  castle_wall: ['banner', 'torch', 'banner', 'arms'],
}
/** These stand against a wall when there is one behind them. */
const LEANS = ['barrel', 'crate', 'chest', 'bed', 'altar', 'chair', 'rubble']
const WILD = ['tree', 'bush', 'rock']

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
/** Another one that changes slowly from tile to tile, so that like lies beside like. */
function patchy(x: number, y: number, salt: number) {
  const [u, v] = [x / 3.2, y / 3.2]
  const [i, j] = [Math.floor(u), Math.floor(v)]
  const [a, b] = [u - i, v - j].map((t) => t * t * (3 - 2 * t))
  const mix = (p: number, q: number, t: number) => p + (q - p) * t
  return mix(mix(chance(i, j, salt), chance(i + 1, j, salt), a), mix(chance(i, j + 1, salt), chance(i + 1, j + 1, salt), a), b)
}
/** One of several versions of a drawing. The third and fourth are worn, and lie together. */
function version(tile: string, x: number, y: number) {
  if (!(`${tile}:v1` in positions)) return tile
  const pick = chance(x, y, 5)
  if (patchy(x, y, 6) > 0.62 && pick < 0.6) return `${tile}:v${pick < 0.3 ? 3 : 4}`
  return pick < 0.34 ? tile : `${tile}:v${pick < 0.67 ? 1 : 2}`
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
  /** Lies on the ground, over the borders of tiles. */
  const loose: Piece[] = []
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
    if (quarters.every((q) => !q.kind)) return void to.push({ tile: version(tile, x, y), x, y })
    const other = `${tile}:hb` in positions && chance(x, y, 7) < 0.5 ? 'b' : ''
    for (const { part, kind, cells } of quarters) {
      if (kind) below?.(part, cells)
      to.push({ tile: tile + kind + (kind && other), x, y, part })
    }
  }

  function floor(name: string, x: number, y: number) {
    const before = ground.length
    if (!height(name)) ground.push({ tile: version(name, x, y), x, y })
    else {
      const lower = (c: Near): c is Cell => !!c && !isWall(c) && height(c.ground) < height(name)
      join(ground, name, x, y, (c) => !lower(c), (part, cells) => {
        const under = cells.find(lower)
        if (under) ground.push({ tile: under.ground, x, y, part })
      })
    }
    // Details would hang over a ragged edge.
    if (ground.length === before + 1) detail(ground, name, x, y, height(name) ? 0.46 : 0.13)
  }

  function detail(to: Piece[], name: string, x: number, y: number, odds: number) {
    const count = DETAILS.get(name)
    if (!count || chance(x, y, 1) > odds) return
    // Flowers of one kind grow together.
    const pick = chance(x, y, 8) < 0.5 ? chance(Math.floor(x / 3), Math.floor(y / 3), 2) : chance(x, y, 2)
    to.push({ tile: `${name}:${1 + Math.floor(pick * count)}`, x, y, flip: chance(x, y, 3) > 0.5 })
  }

  /** A little of one ground on the other, on the line between two tiles. */
  function border(x: number, y: number, down: boolean) {
    const [here, there] = [near(x, y), near(x + (down ? 0 : 1), y + (down ? 1 : 0))]
    if (!here || !there || isWall(here) || isWall(there) || isDoor(here) || isDoor(there) || here.ground === there.ground) return
    // Carpets are swept.
    if (here.ground === 'carpet' || there.ground === 'carpet') return
    const salt = down ? 20 : 30
    if (chance(x, y, salt) > 0.6) return
    const [wet, dry] = isLiquid(here.ground) ? [here.ground, there.ground] : [there.ground, here.ground]
    const which = chance(x, y, salt + 1) < 0.5
    let name: string | undefined
    let inward = 0.5 + (which ? 0.14 : -0.14)
    if (isLiquid(wet)) {
      if (wet !== 'water' || isLiquid(dry)) return
      name = dry === 'sand' ? 'shell' : dry === 'grass' || dry === 'swamp' || dry === 'dirt' ? 'reeds' : undefined
      inward = wet === here.ground ? 0.85 : 0.15
    } else name = STRAYS[which ? here.ground : there.ground]
    const count = name && DETAILS.get(name)
    if (!count) return
    const along = (chance(x, y, salt + 2) - 0.5) * 0.5
    const [dx, dy] = down ? [along, inward] : [inward, along]
    loose.push({ tile: `${name}:${1 + Math.floor(chance(x, y, salt + 3) * count)}`, x, y, dx, dy, flip: chance(x, y, salt + 4) > 0.5 })
  }

  function wall(name: string, x: number, y: number, open: boolean) {
    const solid = (c: Near) => !c || isWall(c) || isDoor(c)
    join(ground, name, x, y, solid)
    const south = near(x, y + 1)
    if (!open && solid(south)) return
    const inside = !!south && !height(south.ground) || south?.ground === 'carpet'
    let face = version(`${name}:face`, x, y)
    // Nothing climbs up a wall indoors.
    if (inside && name !== 'cave_wall' && face.endsWith(':v3')) face = `${name}:face`
    ground.push({ tile: face, x, y })
    const hung = HUNG[name]
    if (inside && !open && hung && !south?.object && !near(x, y)?.object && chance(x, y, 9) < 0.34) {
      const what = hung[Math.floor(chance(x, y, 10) * hung.length)]
      // One lord, one banner.
      ground.push({ tile: `hung:${what}${what === 'banner' ? `:${1 + Math.floor(chance(map.width, map.height, 11) * 3)}` : ''}`, x, y })
      if (what === 'torch') lights.push({ x, y, radius: 1.7 })
    }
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

  const shift = (x: number, y: number, salt: number, most: number) => Math.round((chance(x, y, salt) * 2 - 1) * most * 32) / 32
  /** Puts a thing where somebody would have put it, or where it would have grown. */
  function seat(piece: Piece, { ground: under }: Cell, [north, east, south, west]: Near[]): Piece {
    const { x, y } = piece
    const kind = piece.tile.split(':')[0]
    if (kind === 'chair') {
      const table = (c: Near) => c?.object === 'table'
      if (table(north)) return { ...piece, tile: 'chair:back', dy: -0.25 }
      if (table(south)) return { ...piece, dy: 0.2 }
      if (table(east)) return { ...piece, tile: 'chair:side', dx: 0.22 }
      if (table(west)) return { ...piece, tile: 'chair:side', dx: -0.22, flip: true }
    }
    if (WILD.includes(kind)) {
      let cold = under === 'snow' ? 8 : 0
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) if (near(x + dx, y + dy)?.ground === 'snow') cold++
      const pick = chance(x, y, 16)
      let { tile } = piece
      if (cold > 2) tile = kind !== 'tree' ? `${kind}:snow` : pick < 0.45 ? 'tree:snow' : pick < 0.85 ? 'tree:snow2' : 'tree:bare'
      else if (kind === 'tree' && (under === 'swamp' || under === 'cave_floor')) tile = pick < 0.6 ? 'tree:bare' : tile
      return { ...piece, tile, dx: shift(x, y, 17, 0.2), dy: shift(x, y, 18, 0.12), flip: chance(x, y, 19) > 0.5 }
    }
    if (LEANS.includes(kind) && isWall(north)) return { ...piece, dy: -0.22 }
    if (kind === 'barrel' || kind === 'crate') return { ...piece, dx: shift(x, y, 17, 0.09), dy: shift(x, y, 18, 0.06) }
    return piece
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
        if (isWall(north) && isWall(west) && !object && north!.ground !== 'wood_wall' && chance(x, y, 12) < 0.5) ground.push({ tile: 'extra:cobweb', x, y })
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
      else if (size > 1) objects.push({ tile: other ? `${thing}:${other}` : thing, x, y: y + size - 1, size })
      else objects.push(seat({ tile: other ? `${thing}:${other}` : thing, x, y }, cell, [north, east, south, west]))
      if (thing === 'tree' && cell.ground === 'grass' && chance(x, y, 13) < 0.5) loose.push({ tile: `leaves:${chance(x, y, 14) < 0.5 ? 1 : 2}`, x, y, dx: chance(x, y, 15) - 0.5, dy: 0.2 })
    }
    const radius = object && LIGHTS[object]
    if (radius) lights.push({ x, y, radius })

    border(x, y, false)
    border(x, y, true)

    const known = (c: Near) => c !== null
    const edge: Piece[] = []
    join(edge, 'fog', x, y, known)
    fog.push(...edge.filter((p) => p.tile !== 'fog'))
  })
  const depth = (p: Piece) => p.y + (p.dy ?? 0)
  objects.sort((a, b) => depth(a) - depth(b))
  return { ground: [...ground, ...loose], objects, fog, lights }
}
