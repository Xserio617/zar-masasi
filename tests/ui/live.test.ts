import { expect, test } from 'vitest'
import type { MapView } from '../../src/lib/api'
import { alive } from '../../src/lib/live'

const map = (...grounds: (string | null)[]): MapView => ({
  name: '', width: grounds.length, height: 1, people: [], player: { x: 0, y: 0 },
  cells: grounds.map((g) => (g ? { ground: g.split('+')[0], object: g.split('+')[1] ?? null } : null)),
})

test('water glints, a camp fire throws embers, and what was not seen stays still', () => {
  const a = alive(map('water', null, 'grass+campfire', 'grass'), [])
  expect(a.glints).toEqual([{ x: 0, y: 0, ground: 'water' }])
  expect(a.embers).toEqual([{ x: 2, y: 0 }])
})

test('it snows only where snow lies', () => {
  expect(alive(map('snow', 'snow', 'grass'), []).snow).toBe(true)
  expect(alive(map('grass', 'dirt', 'grass'), []).snow).toBe(false)
})
