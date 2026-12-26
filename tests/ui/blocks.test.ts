import { expect, test } from 'vitest'
import tiles from '../../src/assets/tiles.json'
import type { Cell, MapView } from '../../src/lib/api'
import { type Piece, arrange } from '../../src/lib/blocks'

const KEY: Record<string, [string, string | null]> = {
  g: ['grass', null], d: ['dirt', null], w: ['water', null], p: ['parquet', null], s: ['stone_floor', null],
  W: ['stone_wall', null], D: ['stone_wall', 'door'], L: ['stone_wall', 'locked_door'],
  t: ['parquet', 'table'], f: ['parquet', 'fireplace'], c: ['carpet', null], F: ['stone_wall', 'fireplace'],
  e: ['grass', 'tent'], b: ['parquet', 'bed'], T: ['grass', 'tree'],
}
/** '?' is a tile the player has not seen. */
function map(...rows: string[]): MapView {
  const cells = [...rows.join('')].map((k): Cell | null => (k === '?' ? null : { ground: KEY[k][0], object: KEY[k][1] }))
  return { name: '', width: rows[0].length, height: rows.length, cells, player: { x: 0, y: 0 }, people: [], reach: [] }
}
const at = (pieces: Piece[], x: number, y: number) => pieces.filter((p) => p.x === x && p.y === y).map((p) => (p.part ? `${p.tile} ${p.part}` : p.tile))
const ground = (m: MapView, x: number, y: number) => at(arrange(m).ground, x, y).filter((t) => !/:\d/.test(t))
const things = (m: MapView, x: number, y: number) => at(arrange(m).objects, x, y).filter((t) => !/:\d/.test(t))

test('a lone pond has a shore on every side, over the grass around it', () => {
  const pond = ground(map('ggg', 'gwg', 'ggg'), 1, 1)
  for (const part of ['nw', 'ne', 'sw', 'se']) {
    expect(pond.indexOf(`grass ${part}`)).toBeLessThan(pond.indexOf(`water:single ${part}`))
    expect(pond).toContain(`water:single ${part}`)
  }
})

test('open water is one whole tile', () => {
  expect(ground(map('www', 'www', 'www'), 1, 1)).toEqual(['water'])
})

test('a shore follows its neighbours', () => {
  const m = map('ggg', 'www', 'wwg')
  expect(ground(m, 1, 1)).toEqual(expect.arrayContaining(['water:h nw', 'water:h ne', 'water sw', 'water:inner se']))
  expect(ground(m, 1, 2)).toEqual(expect.arrayContaining(['water:v ne', 'water:v se', 'water nw', 'water sw']))
})

test('grass creeps over dirt, and the dirt itself stays plain', () => {
  const m = map('gd')
  expect(ground(m, 1, 0)).toEqual(['dirt'])
  expect(ground(m, 0, 0)).toEqual(expect.arrayContaining(['dirt ne', 'grass:v ne', 'grass nw']))
})

test('floors laid by people meet in a straight line', () => {
  expect(ground(map('ps'), 0, 0)).toEqual(['parquet'])
  expect(ground(map('ps'), 1, 0)).toEqual(['stone_floor'])
})

test('nothing is given away about tiles that were not seen', () => {
  const m = map('w?', '??')
  expect(ground(m, 0, 0)).toEqual(['water'])
  expect(arrange(m).ground.every((p) => p.x === 0 && p.y === 0)).toBe(true)
  expect(ground(map('W', '?'), 0, 0)).not.toContain('stone_wall:face')
})

test('a wall shows its face only where a room lies below it', () => {
  const m = map('WWW', 'WpW', 'WWW')
  expect(ground(m, 1, 0)).toContain('stone_wall:face')
  expect(ground(m, 0, 0)).not.toContain('stone_wall:face')
  expect(ground(m, 1, 2)).not.toContain('stone_wall:face')
  expect(ground(m, 1, 1)).toEqual(['parquet', 'shadow:n', 'shadow:w'])
})

test('a door turns with the wall it is in', () => {
  const across = map('ggg', 'WDW', 'ppp')
  expect(ground(across, 1, 1)).toContain('stone_wall:face')
  expect(things(across, 1, 1)).toEqual(['door'])
  const along = map('gWp', 'gLp', 'gWp')
  expect(things(along, 1, 1)).toEqual(['locked_door:side'])
  expect(ground(along, 1, 1)).not.toContain('stone_wall:face')
  expect(ground(along, 1, 1)).toContain('grass nw')
})

test('a thing put on a wall keeps the wall', () => {
  const m = map('WFW', 'ppp')
  expect(ground(m, 1, 0)).toContain('stone_wall:face')
  expect(things(m, 1, 0)).toEqual(['fireplace'])
})

test('tables side by side become one long table', () => {
  const m = map('ppp', 'ttp', 'ppp')
  expect(things(m, 0, 1)).toEqual(expect.arrayContaining(['table:h ne', 'table:h se']))
  expect(things(m, 1, 1)).toEqual(expect.arrayContaining(['table:h nw', 'table:single ne']))
})

test('a big thing painted over a square is one big thing', () => {
  const { objects } = arrange(map('geeg', 'geeg', 'gegg'))
  expect(objects).toEqual([
    { tile: 'tent', x: 1, y: 1, size: 2 },
    { tile: 'tent', x: 1, y: 2 },
  ])
  expect(arrange(map('TT', 'TT')).objects).toHaveLength(4)
})

test('a bed over two tiles is one long bed', () => {
  const { objects } = arrange(map('bpb', 'bbp'))
  expect(objects).toEqual([
    { tile: 'bed', x: 2, y: 0 },
    { tile: 'bed:long', x: 0, y: 1 },
    { tile: 'bed', x: 1, y: 1 },
  ])
})

test('things further down are drawn later', () => {
  const ys = arrange(map('tf', 'ft', 'tt')).objects.map((p) => p.y)
  expect(ys).toEqual([...ys].sort())
})

test('fires give light', () => {
  expect(arrange(map('pf')).lights).toEqual([expect.objectContaining({ x: 1, y: 0 })])
})

test('the edge of the known world is softened', () => {
  const { fog } = arrange(map('gg?'))
  expect(at(fog, 1, 0)).toEqual(expect.arrayContaining(['fog:v ne', 'fog:v se']))
  expect(at(fog, 0, 0)).toEqual([])
})

test('the same map always looks the same, and every piece is drawn', () => {
  const rows = ['ggggdddwww', 'gWWDWWdwww', 'gWttpWdddw', 'gLcccWgggg', 'gWfpFWgggg', 'gWWWWWgg??']
  const a = arrange(map(...rows))
  expect(arrange(map(...rows))).toEqual(a)
  for (const p of [...a.ground, ...a.objects, ...a.fog]) expect(tiles, p.tile).toHaveProperty([p.tile])
})

test('every texture the DM can name can be arranged', () => {
  const walls = Object.keys(tiles).filter((n) => n.endsWith('_wall'))
  expect(walls).toHaveLength(4)
  for (const n of [...walls, 'grass', 'dirt', 'sand', 'snow', 'swamp', 'cave_floor', 'water', 'lava', 'chasm', 'carpet', 'table'])
    for (const kind of ['single', 'h', 'v', 'inner']) expect(tiles, n).toHaveProperty([`${n}:${kind}`])
  for (const n of walls) expect(tiles).toHaveProperty([`${n}:face`])
})
