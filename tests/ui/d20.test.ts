import { expect, test } from 'vitest'
import { FACES, front, landed, tumble } from '../../src/lib/d20'

test('the die has every number once and opposite sides add up to 21', () => {
  expect(FACES.map((f) => f.number).sort((a, b) => a - b)).toEqual(Array.from({ length: 20 }, (_, i) => i + 1))
  for (const f of FACES) {
    const other = FACES.find((o) => o.n.every((v, i) => Math.abs(v + f.n[i]) < 1e-6))!
    expect(f.number + other.number).toBe(21)
  }
})

test('the die comes to rest on the number that was rolled', () => {
  for (let n = 1; n <= 20; n++) {
    expect(front(landed(n))).toBe(n)
    expect(front(tumble(n, 1))).toBe(n)
  }
  expect(tumble(7, 0.2)).not.toEqual(tumble(7, 1))
})
