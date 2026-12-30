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
  foes: [{ name: 'Kurt', kind: 'wolf', health: 100, fate: 'standing', fell: null, shaken: false, open: false, slowed: false, marked: false, away: 3 }],
  team: [{ name: 'Brynora', hp: 12, max_hp: 12, life: 'awake', spare: 0, states: [] }],
  moves: 6,
  action: true,
  bonus: true,
  prone: false,
  dodging: false,
  attacks: [{ with: 'greatsword', dice: [[2, 6]], plus: 3, slot: false, off_hand: false, targets: [{ name: 'Kurt', chance: 70, walks: true }] }],
  others: ['dodge', 'flee', 'end'],
  aid: [],
  slots: 0,
  left: [],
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

const garric = { name: 'Garric', hp: 3, max_hp: 10, life: 'awake' as const, spare: 0, states: ['raging'] }
const team = [...fight().team, garric]

test('companions stand beside the hero and get help', async () => {
  const aid = [{ what: 'healing_word' as const, targets: ['Brynora', 'Garric'] }]
  const b = open(fight({ team, aid }), { fight: () => ({ view: view({ fight: fight({ team }) }), events: [] }) })
  // The one who needs it most is meant unless the player picks somebody.
  await fireEvent.click(await screen.findByRole('button', { name: 'Şifa sözü: Garric' }))
  expect(b.calls.at(-1)!.args.action).toEqual({ type: 'healing_word', target: 'Garric' })
})

test('the player picks whom to help', async () => {
  const aid = [{ what: 'cure' as const, targets: ['Brynora', 'Garric'] }]
  open(fight({ team, aid }))
  await fireEvent.click(await screen.findByRole('radio', { name: /Brynora/ }))
  expect(screen.getByRole('button', { name: 'Yara iyileştir: Brynora' })).toBeTruthy()
})

test('what a class can do is offered with how often', async () => {
  const b = open(fight({ others: ['rage', 'mark', 'end'], left: [['rage', 2]] }), { fight: () => ({ view: view({ fight: fight() }), events: [] }) })
  expect(await screen.findByRole('button', { name: 'Öfkelen (2)' })).toBeTruthy()
  await fireEvent.click(screen.getByRole('button', { name: 'İşaretle' }))
  expect(b.calls.at(-1)!.args.action).toEqual({ type: 'mark', target: 'Kurt' })
})

test('what happens to a companion shows on the companion', () => {
  const start = view({ fight: fight({ team }) })
  const hit = after(start, { ...blow('Garric', 0, 6), name: 'Kurt' } as FightEvent)
  expect(hit.fight!.team[1].hp).toBe(0)
  expect(hit.character.hp).toBe(12)
  expect(hit.fight!.foes[0].health).toBe(100)
  const healed = after(start, { type: 'healed', name: 'Garric', with: 'cure', rolls: [4], total: 4, by: 'Brynora' })
  expect(healed.fight!.team[1].hp).toBe(7)
})

test('half harm, softened blows and help are told', () => {
  const e = blow('Kurt', 40, 6) as Extract<FightEvent, { type: 'attack' }>
  expect(line('tr', { ...e, strike: { ...e.strike, hit: false, total: 3 } })!.text).toBe('Kurt yarısından kurtuldu: 3 hasar')
  expect(line('tr', { type: 'healed', name: 'Garric', with: 'cure', rolls: [4], total: 4, by: 'Brynora' })!.text).toBe('Brynora iyileştirdi: Garric, 4 can')
  expect(line('tr', { type: 'softened', name: 'Garric', what: 'rage', total: 3 })!.text).toContain('3 hasar')
  expect(line('tr', { type: 'death_save', name: 'Garric', roll: 12 })!.text).toContain('12')
})

test('the evil eye falls on the chosen foe', async () => {
  const b = open(fight({ others: ['evil_eye', 'end'], left: [['evil_eye', 3]] }), { fight: () => ({ view: view({ fight: fight() }), events: [] }) })
  await fireEvent.click(await screen.findByRole('button', { name: 'Nazar değdir (3)' }))
  expect(b.calls.at(-1)!.args.action).toEqual({ type: 'evil_eye', target: 'Kurt' })
})
