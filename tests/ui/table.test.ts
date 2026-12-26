import { fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { expect, test } from 'vitest'
import type { GameEvent, PlayedTurn } from '../../src/lib/api'
import Table from '../../src/screens/Table.svelte'
import { type Args, type Handlers, backend, fail, send, turn, view } from './helpers'

const saved = (change = {}) => ({ view: view(), turns: [turn()], pendingText: null, ...change })
async function open(handlers: Handlers, adventure: object = saved()) {
  const b = backend({ open_adventure: () => adventure, ...handlers })
  const r = render(Table, { lang: 'tr', id: 7, onhome: () => {} })
  await screen.findByText('Işıl', { exact: false, selector: 'h2' }).catch(() => {})
  await screen.findByLabelText('Ne yapıyorsun?').catch(() => {})
  return { ...b, ...r }
}
const box = () => screen.getByLabelText('Ne yapıyorsun?') as HTMLTextAreaElement
const write = (value: string) => fireEvent.input(box(), { target: { value } })
const enter = () => fireEvent.keyDown(box(), { key: 'Enter' })
const story = () => screen.getByRole('log').textContent!

/** A turn that stays open until it is settled by the test. */
function pending() {
  let args!: Args
  let settle!: { ok: (v: PlayedTurn) => void; fail: (code: string) => void }
  const take_turn = (a: Args) => {
    args = a
    return new Promise((resolve, reject) => {
      settle = { ok: resolve, fail: (code) => reject({ code }) }
    })
  }
  return { take_turn, args: () => args, settle: () => settle }
}
const check = (mode: 'normal' | 'advantage', rolls: number[]): GameEvent => ({
  type: 'check',
  reason: 'Kapıyı dinlemek',
  request: { ability: 'wis', skill: 'perception', dc: 12, mode },
  result: { rolls, kept: 14, modifier: 3, total: 17, dc: 12, success: true },
})

test('text and rolls appear as they arrive, then the turn is kept', async () => {
  const p = pending()
  await open({ take_turn: p.take_turn })
  await write('Dinliyorum')
  await enter()
  send(p.args(), { kind: 'game', event: check('normal', [14]) })
  send(p.args(), { kind: 'text', text: 'İki kişi ' })
  send(p.args(), { kind: 'text', text: 'fısıldaşıyor.' })
  await waitFor(() => expect(story()).toContain('İki kişi fısıldaşıyor.'))
  expect(story()).toContain('Algı: d20 14 + 3 = 17')
  expect(story()).toContain('ZS 12')
  expect(story()).toContain('başarılı')
  const hurt = view()
  hurt.character.hp = 5
  const done = turn({ no: 2, player: 'Dinliyorum', narration: 'İki kişi fısıldaşıyor.', events: [check('normal', [14])] })
  p.settle().ok({ view: hurt, turn: done })
  await waitFor(() => expect(box().value).toBe(''))
  expect(story().match(/fısıldaşıyor/g)).toHaveLength(1)
  await fireEvent.click(screen.getByRole('tab', { name: 'Karakter' }))
  expect(screen.getByRole('tabpanel').textContent).toMatch(/5\s*\/ 12\s+can/)
})

test('advantage shows both dice', async () => {
  await open({}, saved({ turns: [turn({ events: [check('advantage', [14, 6])] })] }))
  expect(story()).toContain('Algı: d20 14 | 6 (avantaj), 14 + 3 = 17')
})

test('double_submit_sends_once', async () => {
  const p = pending()
  const { count } = await open({ take_turn: p.take_turn })
  await write('Dinliyorum')
  enter()
  enter()
  await fireEvent.click(screen.getByRole('button', { name: 'Gönder' }))
  expect(count('take_turn')).toBe(1)
})

test('shift+enter and unfinished characters do not send', async () => {
  const { count } = await open({})
  await write('Dinliyorum')
  await fireEvent.keyDown(box(), { key: 'Enter', shiftKey: true })
  await fireEvent.keyDown(box(), { key: 'Enter', isComposing: true })
  expect(count('take_turn')).toBe(0)
})

test('failure_keeps_text', async () => {
  const p = pending()
  const { count } = await open({ take_turn: p.take_turn })
  await write('Dinliyorum')
  await enter()
  send(p.args(), { kind: 'text', text: 'Yarım kal' })
  await waitFor(() => expect(story()).toContain('Yarım kal'))
  p.settle().fail('network')
  expect((await screen.findByRole('alert')).textContent).toMatch(/bağlan/i)
  expect(story()).not.toContain('Yarım kal')
  expect(box().value).toBe('Dinliyorum')
  await fireEvent.click(screen.getByRole('button', { name: 'Tekrar dene' }))
  expect(count('take_turn')).toBe(2)
})

test('pending_text_restored', async () => {
  await open({}, saved({ pendingText: 'Kapıyı açıyorum' }))
  expect(box().value).toBe('Kapıyı açıyorum')
})

test('narration_is_plain_text', async () => {
  const { container } = await open({}, saved({ turns: [turn({ narration: '<img src=x onerror=alert(1)>' })] }))
  expect(story()).toContain('<img src=x onerror=alert(1)>')
  expect(container.querySelector('.story img')).toBeNull()
})

test('dead_disables_input', async () => {
  const dead = view()
  dead.character.life = 'dead'
  await open({}, saved({ view: dead }))
  expect(screen.queryByLabelText('Ne yapıyorsun?')).toBeNull()
  expect(screen.getByRole('button', { name: 'Maceralara dön' })).toBeTruthy()
})

test('a new adventure starts with one button', async () => {
  const p = pending()
  await open({ take_turn: p.take_turn }, saved({ turns: [], view: view({ map: null }) }))
  await fireEvent.click(screen.getByRole('button', { name: 'Macerayı başlat' }))
  expect(p.args()).toMatchObject({ id: 7 })
  expect(p.args().text.length).toBeGreaterThan(5)
})

test('hints fill the box without sending', async () => {
  const { count } = await open({})
  await fireEvent.click(screen.getByRole('button', { name: 'Etrafı incele' }))
  expect(box().value).not.toBe('')
  expect(count('take_turn')).toBe(0)
})

test('bag, people and journal are under the map', async () => {
  await open({})
  const panel = () => screen.getByRole('tabpanel').textContent!
  expect(panel()).toContain('Cirit')
  await fireEvent.click(screen.getByRole('tab', { name: 'Kişiler' }))
  expect(panel()).toMatch(/Rıza.*öldü/)
  await fireEvent.click(screen.getByRole('tab', { name: 'Günlük' }))
  expect(panel()).toContain('Sandık sahte')
})

const board = () => screen.getByLabelText(/Harita/)
const at = (clientX: number, clientY: number) => {
  const canvas = board().querySelector('canvas')!
  canvas.getBoundingClientRect = () => ({ left: 0, top: 0, width: 300, height: 200 }) as DOMRect
  return fireEvent.click(canvas, { clientX, clientY })
}

test('walks to a reachable tile by click or arrow key', async () => {
  const { calls, count } = await open({ move_to: () => view() })
  await at(150, 50)
  expect(count('move_to')).toBe(0)
  await at(50, 150)
  expect(calls.at(-1)).toMatchObject({ cmd: 'move_to', args: { id: 7, x: 0, y: 1 } })
  await waitFor(() => expect(board().getAttribute('aria-busy')).toBe('false'))
  await fireEvent.keyDown(board(), { key: 'ArrowDown' })
  expect(count('move_to')).toBe(2)
  await fireEvent.keyDown(board(), { key: 'ArrowRight' })
  expect(count('move_to')).toBe(2)
})

test('cannot walk while the DM is speaking', async () => {
  const p = pending()
  const { count } = await open({ take_turn: p.take_turn, move_to: () => view() })
  await write('Dinliyorum')
  await enter()
  await at(50, 150)
  expect(count('move_to')).toBe(0)
})

test('an adventure that cannot be opened offers the way back', async () => {
  await open({ open_adventure: () => fail('not_found') })
  expect(await screen.findByRole('alert')).toBeTruthy()
  expect(screen.getByRole('button', { name: 'Maceralara dön' })).toBeTruthy()
})
