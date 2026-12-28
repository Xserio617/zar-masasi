import { fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { expect, test } from 'vitest'
import type { FightEvent, FightView } from '../../src/lib/api'
import { after, line } from '../../src/lib/battle'
import Table from '../../src/screens/Table.svelte'
import { type Handlers, backend, turn, view } from './helpers'

const fight = (change: Partial<FightView> = {}): FightView => ({
  round: 1,
  result: null,
  order: [['Brynora', 17], ['Kurt', 9]],
  foes: [{ name: 'Kurt', kind: 'wolf', health: 100, fate: 'standing', fell: null, shaken: false, open: false, away: 3 }],
  moves: 6,
  action: true,
  bonus: true,
  prone: false,
  dodging: false,
  attacks: [{ with: 'greatsword', dice: [[2, 6]], plus: 3, slot: false, off_hand: false, targets: [{ name: 'Kurt', chance: 70, walks: true }] }],
  others: ['dodge', 'flee', 'end'],
  slots: 0,
  reach: [],
  log: [],
  ...change,
})
const blow = (target: string, left: number, total: number): FightEvent => ({
  type: 'attack',
  name: target === 'Kurt' ? 'Brynora' : 'Kurt',
  target,
  with: target === 'Kurt' ? 'greatsword' : 'bite',
  strike: { rolls: [15], kept: 15, modifier: 5, sum: 20, against: 12, dodge: false, hit: true, crit: false, damage: [4, 3], total },
  reaction: false,
  left,
})
function open(start: FightView, handlers: Handlers = {}) {
  const b = backend({ open_adventure: () => ({ view: view({ fight: start }), turns: [turn()], pendingText: null, running: false }), ...handlers })
  render(Table, { lang: 'tr', id: 7, onhome: () => {} })
  return b
}

test('the story tells how a fight begins, and the player rolls for it', async () => {
  const b = open(fight({ round: 0, attacks: [], others: [] }), { fight: () => ({ view: view({ fight: fight() }), events: [{ type: 'initiative', order: fight().order }] }) })
  const go = await screen.findByRole('button', { name: 'İnisiyatif at' })
  expect(screen.getByRole('log').textContent).toContain('Sis var.')
  expect(screen.queryByLabelText('Ne yapıyorsun?')).toBeNull()
  expect(b.count('fight')).toBe(0)
  await fireEvent.click(go)
  await screen.findByRole('button', { name: /Büyük kılıç.*isabet/ })
  expect(b.calls.at(-1)!.args.action).toEqual({ type: 'begin' })
})

test('a blow is sent, told and ends the fight', async () => {
  const events: FightEvent[] = [blow('Kurt', 0, 10), { type: 'down', name: 'Kurt' }, { type: 'over', result: 'won', xp: 50 }]
  const over = fight({ result: 'won', attacks: [], others: [], log: events, foes: [{ ...fight().foes[0], health: 0, fate: 'down', away: null }] })
  const b = open(fight(), { fight: () => ({ view: view({ fight: over }), events }) })
  await fireEvent.click(await screen.findByRole('button', { name: /Büyük kılıç.*isabet/ }))
  expect(b.calls.at(-1)!.args.action).toEqual({ type: 'attack', with: 'greatsword', target: 'Kurt' })
  await screen.findByText('Kazandın')
  expect(screen.getByRole('log').textContent).toContain('Brynora vurdu: Kurt, 10 hasar')
  await fireEvent.click(screen.getByRole('button', { name: 'Hikâyeye dön' }))
  await waitFor(() => expect(screen.getByLabelText('Ne yapıyorsun?')).toBeTruthy())
})

test('a refused choice says why and leaves the fight open', async () => {
  open(fight(), { fight: () => Promise.reject({ code: 'not_now' }) })
  await fireEvent.click(await screen.findByRole('button', { name: 'Savun' }))
  expect((await screen.findByRole('alert')).textContent).toContain('Bunu şu an yapamazsın')
  expect(screen.getByRole('button', { name: 'Turu bitir' })).toBeTruthy()
})

test('every event changes what the table shows', () => {
  const start = view({ fight: fight() })
  expect(after(start, blow('Brynora', 50, 6)).character.hp).toBe(6)
  expect(after(start, blow('Brynora', 0, 60)).character.hp).toBe(0)
  expect(after(start, blow('Kurt', 40, 6)).fight!.foes[0].health).toBe(40)
  expect(after(start, { type: 'fled', name: 'Kurt' }).fight!.foes[0].fate).toBe('fled')
  expect(after(start, blow('Kurt', 40, 6)).map).toBe(start.map)
})

test('saving throws and sure hits show their own numbers', () => {
  const e = blow('Kurt', 40, 6) as Extract<FightEvent, { type: 'attack' }>
  expect(line('tr', { ...e, with: 'sacred_flame', strike: { ...e.strike, dodge: true, against: 13 } })!.numbers).toContain('ZS 13')
  expect(line('tr', { ...e, with: 'magic_missile', strike: { ...e.strike, rolls: [] } })!.numbers).toBe('Büyü füzesi: ıskalamaz')
})
