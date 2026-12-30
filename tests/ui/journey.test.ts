import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { expect, test } from 'vitest'
import type { GameEvent, PlayedTurn } from '../../src/lib/api'
import Table from '../../src/screens/Table.svelte'
import { type Args, type Handlers, backend, fail, send, turn, view } from './helpers'

async function open(handlers: Handlers = {}, change: object = {}) {
  const b = backend({
    open_adventure: () => ({ view: view(), turns: [turn()], pendingText: null, running: false, ...change }),
    ...handlers,
  })
  const r = render(Table, { lang: 'tr', id: 7, onhome: () => {} })
  await screen.findByLabelText('Ne yapıyorsun?')
  return { ...b, ...r }
}
const story = () => screen.getByRole('log').textContent!
const press = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }))
const status = () => screen.getByRole('group', { name: 'Durum' })

/** Plays a turn that stays open until it is settled. */
async function playing() {
  let args!: Args
  let ok!: (v: PlayedTurn) => void
  let stop!: (e: unknown) => void
  await open({
    take_turn: (a) => {
      args = a
      return new Promise((resolve, reject) => ((ok = resolve as typeof ok), (stop = reject)))
    },
  })
  const box = screen.getByLabelText('Ne yapıyorsun?')
  await fireEvent.input(box, { target: { value: 'Gidiyorum' } })
  await fireEvent.keyDown(box, { key: 'Enter' })
  return {
    game: (event: GameEvent) => send(args, { kind: 'game', event }),
    view: (v: ReturnType<typeof view>) => send(args, { kind: 'view', view: v }),
    ok: (v: PlayedTurn) => ok(v),
    fail: () => stop({ code: 'network' }),
  }
}
const quest: GameEvent[] = [
  { type: 'settled', kind: 'quest', text: 'Kayıp gemiyi bul' },
  { type: 'experience', amount: 105 },
  { type: 'level_up', level: 2, max_hp: 20 },
]

test('words belong to whoever says them', async () => {
  await open({}, { turns: [turn({ narration: 'Sis var.\n\nReis: "Geç kaldın."' })] })
  const speech = screen.getByRole('group', { name: 'Reis' })
  expect(speech.textContent).toContain('"Geç kaldın."')
  expect(speech.textContent).not.toContain('Sis var')
})

test('the way to a new place comes before its name', async () => {
  const events: GameEvent[] = [{ type: 'scene_changed', title: 'Kuyu', way: 'Basamakları iniyorsun.', back: false }]
  await open({}, { turns: [turn({ player: 'İniyorum', events, narration: 'Karanlık.' })] })
  expect(story()).toMatch(/İniyorum.*Basamakları iniyorsun\..*Kuyu.*Karanlık/s)
})

test('the table changes before the story is told', async () => {
  const t = await playing()
  const there = view()
  there.character.hp = 3
  there.map = { ...there.map!, name: 'Kuyu' }
  t.game({ type: 'scene_changed', title: 'Kuyu', way: 'Basamakları iniyorsun.', back: false })
  t.view(there)
  expect(await screen.findByRole('img', { name: 'Harita: Kuyu' })).toBeTruthy()
  expect(status().textContent).toMatch(/3\s*\/ 12/)
})

test('a turn that fails puts the table back', async () => {
  const t = await playing()
  const there = view()
  there.character.hp = 3
  t.view(there)
  await waitFor(() => expect(status().textContent).toMatch(/3\s*\/ 12/))
  t.fail()
  await waitFor(() => expect(status().textContent).toMatch(/12\s*\/ 12/))
})

test('a finished quest is celebrated and stays in the story', async () => {
  const t = await playing()
  quest.forEach(t.game)
  t.view(view())
  const feat = await screen.findByRole('status', { name: 'Görev tamamlandı' })
  expect(feat.textContent).toContain('Kayıp gemiyi bul')
  expect(feat.textContent).toContain('+105 deneyim')
  expect(feat.textContent).toContain('2. seviye')
  expect(story()).toContain('Kayıp gemiyi bul')
})

test('old turns do not celebrate again', async () => {
  await open({}, { turns: [turn({ events: quest })] })
  expect(story()).toContain('Kayıp gemiyi bul')
  expect(screen.queryByRole('status')).toBeNull()
})

test('the way to the next level is in sight', async () => {
  await open()
  expect(status().textContent).toContain('1. seviye')
  expect(within(status()).getByRole('progressbar', { name: '90 / 300 deneyim' }).getAttribute('aria-valuenow')).toBe('30')
})

test('things can be put on and taken off', async () => {
  const after = view()
  after.character.worn = []
  const { calls } = await open({ wear: () => after })
  const worn = screen.getByRole('list', { name: 'Üzerindekiler' })
  await fireEvent.click(within(worn).getByRole('button', { name: 'Büyük kılıç' }))
  await press('Çıkar')
  expect(calls.at(-1)).toMatchObject({ cmd: 'wear', args: { id: 7, item: 'greatsword', on: false } })
  await waitFor(() => expect(within(worn).queryByRole('button')).toBeNull())
  await press('Büyük kılıç')
  await press('Kuşan')
  expect(calls.at(-1)).toMatchObject({ cmd: 'wear', args: { item: 'greatsword', on: true } })
})

test('what cannot be worn offers nothing', async () => {
  const v = view()
  v.character.story_items = [{ name: 'Eski Mektup', note: 'Mühürlü', icon: 'letter' }]
  await open({}, { view: v })
  await press('Eski Mektup')
  expect(screen.getByRole('group', { name: 'Eski Mektup' }).textContent).toContain('Mühürlü')
  expect(screen.queryByRole('button', { name: 'Kuşan' })).toBeNull()
})

test('a change that fails is explained', async () => {
  await open({ wear: () => fail('turn_in_progress') })
  await press('Cirit, 8 tane')
  await press('Kuşan')
  expect((await screen.findByRole('alert')).textContent).toMatch(/zaten sürüyor/)
})

test('the sentence before the die is read first', async () => {
  const t = await playing()
  t.game({
    type: 'check',
    lead: 'Nefesini tutup eğiliyorsun.',
    reason: 'Dinlemek',
    request: { ability: 'wis', skill: null, dc: 10, mode: 'normal' },
    result: { rolls: [14], kept: 14, modifier: 1, total: 15, dc: 10, success: true },
  })
  const dialog = await screen.findByRole('dialog')
  expect(dialog.textContent).toContain('Nefesini tutup eğiliyorsun.')
  await press('Zar at')
  await press('Devam et')
  await waitFor(() => expect(story()).toMatch(/Nefesini tutup eğiliyorsun\..*d20 14/s))
})

test('the name of a new place is not said twice', async () => {
  const events: GameEvent[] = [{ type: 'scene_changed', title: 'Kuyu', way: '', back: true }]
  await open({}, { turns: [turn({ events, narration: '[Kuyu]\n\nKaranlık.' })] })
  expect(story().match(/Kuyu/g)).toHaveLength(1)
})

test('a sentence that was read before the die is not read again', async () => {
  const t = await playing()
  t.game({ type: 'scene_changed', title: 'Kuyu', way: 'Basamakları iniyorsun.', back: false })
  const narration = 'Basamakları iniyorsun. Karanlık.\n\nSu damlıyor.'
  t.ok({ view: view(), turn: turn({ no: 2, narration, events: [{ type: 'scene_changed', title: 'Kuyu', way: 'Basamakları iniyorsun.', back: false }] }) })
  await waitFor(() => expect(story()).toContain('Su damlıyor.'))
  expect(story().match(/Basamakları/g)).toHaveLength(1)
  expect(story()).toContain('Karanlık.')
})

test('the sheet says class and species, and the magic they know', async () => {
  const v = view()
  Object.assign(v.character, { species: 'Halfling', class: 'Cleric', level: 2 })
  await open({}, { view: v })
  await fireEvent.click(screen.getByRole('tab', { name: 'Karakter' }))
  const sheet = screen.getByRole('tabpanel').textContent
  expect(sheet).toContain('Buçukluk Rahip, 2. seviye')
  expect(sheet).toMatch(/Büyüleri.*Yol Gösterme/s)
})

test('the sheet tells the path from level three on', async () => {
  const v = view()
  Object.assign(v.character, { class: 'Witch', level: 3 })
  await open({}, { view: v })
  await fireEvent.click(screen.getByRole('tab', { name: 'Karakter' }))
  expect(screen.getByRole('tabpanel').textContent).toMatch(/Uzmanlığı.*Çifte Nazar/s)
})
