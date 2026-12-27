import { expect, test } from 'vitest'
import { along } from '../../src/lib/motion'

const path = [
  { x: 0, y: 0 },
  { x: 1, y: 0 },
  { x: 1, y: 1 },
]

test('a token follows its path tile by tile', () => {
  expect(along(path, 0)).toEqual({ x: 0, y: 0 })
  expect(along(path, 0.5)).toEqual({ x: 0.5, y: 0 })
  expect(along(path, 1.5)).toEqual({ x: 1, y: 0.5 })
  expect(along(path, 9)).toEqual({ x: 1, y: 1 })
})
