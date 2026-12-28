import { fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { expect, test } from 'vitest'
import type { GameEvent, PlayedTurn } from '../../src/lib/api'
import Table from '../../src/screens/Table.svelte'
import { type Args, type Handlers, backend, bond, fail, send, turn, view } from './helpers'

const saved = (change = {}) => ({ view: view(), turns: [turn()], pendingText: null, running: false, ...change })
async function open(handlers: Handlers, adventure: object = saved()) {
  const b = backend({ open_adventure: () => adventure, ...handlers })
  const r = render(Table, { lang: 'tr', id: 7, onhome: () => {} })
  await screen.findByText('Brynora', { exact: false, selector: 'h2' }).catch(() => {})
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
  lead: 'Nefesini tutuyorsun.',
  reason: 'Kapıyı dinlemek',
  request: { ability: 'wis', skill: 'perception', dc: 12, mode },
  result: { rolls, kept: 14, modifier: 3, total: 17, dc: 12, success: true },
})

const throwDie = async () => {
  await fireEvent.click(await screen.findByRole('button', { name: 'Zar at' }))
  await fireEvent.click(await screen.findByRole('button', { name: 'Devam et' }))
}

test('text and rolls appear as they arrive, then the turn is kept', async () => {
  const p = pending()
  await open({ take_turn: p.take_turn })
  await write('Dinliyorum')
  await enter()
  send(p.args(), { kind: 'game', event: check('normal', [14]) })
  send(p.args(), { kind: 'text', text: 'İki kişi ' })
  send(p.args(), { kind: 'text', text: 'fısıldaşıyor.' })
  await throwDie()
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
  expect(screen.getByRole('group', { name: 'Durum' }).textContent).toMatch(/5\s*\/ 12\s+can/)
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
  expect(screen.getByRole('button', { name: /Cirit/ })).toBeTruthy()
  await fireEvent.click(screen.getByRole('tab', { name: 'Kişiler' }))
  expect(panel()).toMatch(/Garric.*öldü/)
  await fireEvent.click(screen.getByRole('tab', { name: 'Günlük' }))
  expect(panel()).toContain('Sandık sahte')
})

test('the map cannot be walked by hand', async () => {
  const { calls } = await open({})
  const before = calls.length
  const map = screen.getByRole('img', { name: 'Harita: Avlu' })
  await fireEvent.click(map.querySelector('canvas') ?? map)
  await fireEvent.keyDown(map, { key: 'ArrowDown' })
  expect(calls).toHaveLength(before)
})

test('an adventure that cannot be opened offers the way back', async () => {
  await open({ open_adventure: () => fail('not_found') })
  expect(await screen.findByRole('alert')).toBeTruthy()
  expect(screen.getByRole('button', { name: 'Maceralara dön' })).toBeTruthy()
})

const tab = (name: string) => fireEvent.click(screen.getByRole('tab', { name }))
const press = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }))

test('picking something in the bag tells what it is', async () => {
  await open({})
  const card = () => screen.getByRole('group', { name: /^(Büyük kılıç|Paslı Anahtar)$/ }).textContent!
  await press('Büyük kılıç')
  expect(card()).toMatch(/2d6/)
  await press('Paslı Anahtar')
  expect(card()).toContain('Üstünde tilki var')
  expect(card()).not.toMatch(/2d6/)
  expect(screen.getByRole('button', { name: 'Paslı Anahtar' }).getAttribute('aria-expanded')).toBe('true')
})

test('a pile says how many there are', async () => {
  await open({})
  expect(screen.getByRole('button', { name: 'Cirit, 8 tane' })).toBeTruthy()
})

test('a used up thing leaves the bag without leaving a hole', async () => {
  const after = view()
  after.character.story_items = []
  await open({ take_turn: () => ({ view: after, turn: turn({ no: 2 }) }) })
  await press('Paslı Anahtar')
  await write('Anahtarı veriyorum')
  await enter()
  await waitFor(() => expect(screen.queryByRole('button', { name: 'Paslı Anahtar' })).toBeNull())
  expect(screen.getByRole('button', { name: /Cirit/ })).toBeTruthy()
})

test('an empty bag says so', async () => {
  const bare = view()
  bare.character.items = []
  bare.character.story_items = []
  await open({}, saved({ view: bare }))
  expect(screen.getByRole('tabpanel').textContent).toContain('Çantan boş')
})

test('health, armour and gold are always in sight', async () => {
  await open({})
  await tab('Günlük')
  const strip = screen.getByRole('group', { name: 'Durum' }).textContent!
  expect(strip).toMatch(/12\s*\/ 12/)
  expect(strip).toMatch(/16/)
  expect(strip).toMatch(/4/)
})

test('found and lost items are told', async () => {
  const events: GameEvent[] = [
    { type: 'item_gained', item: 'gold', count: 5 },
    { type: 'item_lost', item: 'Paslı Anahtar', count: 1 },
  ]
  await open({}, saved({ turns: [turn({ events })] }))
  expect(story()).toContain('Çantana girdi: 5 Altın')
  expect(story()).toContain('Çantandan çıktı: Paslı Anahtar')
})

test('the journal shows records and chapters', async () => {
  await open({})
  await tab('Günlük')
  const panel = screen.getByRole('tabpanel').textContent!
  expect(panel).toContain("Garric'e söz verdin")
  expect(panel).toMatch(/Fener yandı.*kapandı/)
  expect(panel).toMatch(/Limana vardın.*30\. tura kadar/)
})

test('a record can be corrected and deleted', async () => {
  const after = view({ facts: [{ id: 1, turn: 5, kind: 'promise', text: 'Söz yok', open: true }] })
  const { calls, count } = await open({ edit_journal: () => after })
  await tab('Günlük')
  await press("Düzenle: Garric'e söz verdin")
  await fireEvent.input(screen.getByLabelText('Kayıt'), { target: { value: 'Söz yok' } })
  await press('Kaydet')
  expect(calls.at(-1)).toMatchObject({ args: { id: 7, edit: { target: 'fact', id: 1, text: 'Söz yok' } } })
  await waitFor(() => expect(screen.queryByLabelText('Kayıt')).toBeNull())
  expect(screen.getByRole('tabpanel').textContent).toContain('Söz yok')
  await press('Düzenle: Limana vardın.')
  await press('Vazgeç')
  expect(count('edit_journal')).toBe(1)
  await press('Düzenle: Limana vardın.')
  await press('Sil')
  expect(calls.at(-1)).toMatchObject({ args: { edit: { target: 'chapter', last_turn: 30, text: null } } })
})

test('a failed correction keeps the text', async () => {
  await open({ edit_journal: () => fail('storage') })
  await tab('Günlük')
  await press("Düzenle: Garric'e söz verdin")
  await fireEvent.input(screen.getByLabelText('Kayıt'), { target: { value: 'Yeni' } })
  await press('Kaydet')
  expect(await screen.findByRole('alert')).toBeTruthy()
  expect((screen.getByLabelText('Kayıt') as HTMLTextAreaElement).value).toBe('Yeni')
})

test('the journal waits while the DM is speaking', async () => {
  const p = pending()
  await open({ take_turn: p.take_turn })
  await tab('Günlük')
  await write('Dinliyorum')
  await enter()
  expect((screen.getByRole('button', { name: 'Düzenle: Limana vardın.' }) as HTMLButtonElement).disabled).toBe(true)
})

test('a turn that is still running is waited for, not offered again', async () => {
  const done = saved({ turns: [turn(), turn({ no: 2, player: 'Kapıyı aç', narration: 'Kapı açıldı.' })] })
  const answers = [saved({ running: true, pendingText: 'Kapıyı aç' }), done]
  const { count } = await open({ open_adventure: () => answers.shift() ?? done, take_turn: () => fail('network') })
  expect(box().value).toBe('')
  expect(story()).toContain('Kapıyı aç')
  await write('Başka')
  await enter()
  expect(count('take_turn')).toBe(0)
  await waitFor(() => expect(story()).toContain('Kapı açıldı.'), { timeout: 4000 })
  expect(story().match(/Kapıyı aç/g)).toHaveLength(1)
})

test('shows the tokens of the last turn and of the adventure', async () => {
  await open({})
  const tokens = screen.getByText('Son tur 12.400, toplam 46.330 token').closest('details')!
  const rows = [...tokens.querySelectorAll('tr')].map((r) => [...r.children].map((c) => c.textContent))
  expect(rows.slice(1)).toEqual([
    ['Gönderilen', '12.000', '41.200'],
    ['Bunun önbellekten geleni', '9.000', '30.000'],
    ['Alınan', '400', '5.130'],
  ])
})

test('turns from before the counter only show the total', async () => {
  await open({}, saved({ turns: [turn({ usage: null })] }))
  expect(screen.getByText('Toplam 46.330 token')).toBeTruthy()
})

test('a failed turn still counts', async () => {
  const more = view({ usage: { input_tokens: 50000, output_tokens: 6000, cached_tokens: 0 } })
  let opened = 0
  await open({ take_turn: () => fail('network'), open_adventure: () => saved(opened++ ? { view: more } : {}) })
  await write('Dinliyorum')
  await enter()
  await screen.findByText(/toplam 56.000 token/)
})

test('marks in the story are styled, not shown', async () => {
  await open({}, saved({ turns: [turn({ player: '*Eğilirim.*', narration: 'Aldric susar. *Başını çevirir.*' })] }))
  expect(screen.getByText('Başını çevirir.').className).toContain('act')
  expect(screen.getByText('Eğilirim.').className).toContain('act')
  expect(story()).not.toContain('*')
})

test('the die waits for the player and gives nothing away', async () => {
  const p = pending()
  await open({ take_turn: p.take_turn })
  await write('Dinliyorum')
  await enter()
  send(p.args(), { kind: 'game', event: check('normal', [14]) })
  send(p.args(), { kind: 'text', text: 'Fısıltılar.' })
  p.settle().ok({ view: view(), turn: turn({ no: 2, narration: 'Fısıltılar.', events: [check('normal', [14])] }) })
  const dialog = await screen.findByRole('dialog', { name: 'Kapıyı dinlemek' })
  expect(dialog.textContent).toContain('Algı, ZS 12')
  await new Promise((r) => setTimeout(r, 30))
  expect(document.body.textContent).not.toMatch(/Fısıltılar|= 17|başarılı/)
  await fireEvent.click(screen.getByRole('button', { name: 'Zar at' }))
  expect(dialog.textContent).toMatch(/14 \+ 3 = 17\s*başarılı/)
  expect(story()).not.toContain('Fısıltılar')
  await fireEvent.click(screen.getByRole('button', { name: 'Devam et' }))
  await waitFor(() => expect(story()).toContain('Fısıltılar'))
  expect(screen.queryByRole('dialog')).toBeNull()
})

test('a turn that fails takes the die away', async () => {
  const p = pending()
  await open({ take_turn: p.take_turn })
  await write('Dinliyorum')
  await enter()
  send(p.args(), { kind: 'game', event: check('normal', [14]) })
  await screen.findByRole('dialog')
  p.settle().fail('network')
  await screen.findByRole('alert')
  expect(screen.queryByRole('dialog')).toBeNull()
  expect(box().value).toBe('Dinliyorum')
})

test('whoever speaks has a balloon with a place for the picture', async () => {
  const narration = 'Sis var.\n\nGarric: *Eğilir.* "Sus."'
  await open({}, saved({ turns: [turn({ player: '"Neden?" *kapıya bakıyorum*', narration })] }))
  const garric = screen.getByRole('group', { name: 'Garric' })
  expect(garric.textContent).toContain('"Sus."')
  expect(garric.textContent).not.toContain('Sis var.')
  expect(garric.querySelector('.portrait')).toBeTruthy()
  expect(screen.getByRole('group', { name: 'Brynora' }).textContent).toContain('"Neden?"')
})

test('without spoken words the player has no balloon', async () => {
  await open({}, saved({ turns: [turn({ player: 'Dinliyorum', narration: 'Sessiz.' })] }))
  expect(screen.queryByRole('group', { name: 'Brynora' })).toBeNull()
  expect(story()).toContain('Dinliyorum')
})

test('companions have a card with what they told', async () => {
  const c = { ...view().character, name: 'Theron', species: 'Orc' as const, class: 'Bard' as const, hp: 4, max_hp: 9 }
  const party = [{ character: c, manner: 'az konuşur', told: ['Bir kervanda doğdu.'], more: true }]
  const npcs = [...view().npcs, { name: 'Theron', place: 'Meyhane', attitude: 'dost', note: '', alive: true, bond: bond() }]
  const events = [{ type: 'joined' as const, name: 'Theron' }, { type: 'story_told' as const, name: 'Theron', text: 'Bir kervanda doğdu.' }]
  backend({ open_adventure: () => ({ view: view({ party, npcs }), turns: [turn({ events })], pendingText: null, running: false }) })
  render(Table, { lang: 'tr', id: 7, onhome: () => {} })
  expect((await screen.findByRole('log')).textContent).toMatch(/Theron.*takımına katıldı.*Theron.*Bir kervanda doğdu/s)
  expect(screen.getByRole('group', { name: 'Yoldaşların' }).textContent).toContain('4 / 9')
  await fireEvent.click(screen.getByRole('tab', { name: 'Kişiler' }))
  const panel = screen.getByRole('tabpanel').textContent
  expect(panel).toMatch(/Theron.*Ork Ozan.*az konuşur.*Bir kervanda doğdu.*daha anlatacakları var/si)
  expect(panel!.match(/Theron/g)).toHaveLength(1)
})

const friend = () => ({
  character: { ...view().character, name: 'Osric', class: 'Cleric' as const },
  manner: 'huysuzdur',
  told: [],
  more: true,
})
const fallen = () => {
  const dead = view({ party: [friend()] })
  dead.character.life = 'dead'
  dead.character.level = 3
  return dead
}

test('after a death the player goes on as a companion, and old words stay with the dead', async () => {
  const p = pending()
  const next = view({ character: friend().character, fallen: [{ name: 'Brynora', last_turn: 1 }] })
  const { calls } = await open(
    { succeed: () => next, take_turn: p.take_turn },
    saved({ view: fallen(), turns: [turn({ player: '"Dur!"' })] }),
  )
  await press('Kiminle devam edeceksin?')
  expect(document.body.textContent).toContain('2. seviyeden')
  await fireEvent.click(screen.getByRole('radio', { name: /Osric/ }))
  await press('Hikâyeye devam et')
  await waitFor(() => expect(p.args()?.text).toBeTruthy())
  expect(calls.find((c) => c.cmd === 'succeed')!.args).toEqual({ id: 7, heir: { type: 'companion', name: 'Osric' } })
  expect(story()).toContain('Brynora')
})

test('somebody new is described, and a taken name is explained', async () => {
  const { calls } = await open(
    { new_character: () => view().character, succeed: () => fail('name_taken') },
    saved({ view: fallen() }),
  )
  await press('Kiminle devam edeceksin?')
  await fireEvent.click(screen.getByRole('radio', { name: /Yeni biri/ }))
  await fireEvent.input(screen.getByLabelText('Karakterinin adı'), { target: { value: 'Osric' } })
  await fireEvent.click(screen.getByRole('radio', { name: /Yolda/ }))
  await fireEvent.click(screen.getByRole('radio', { name: /Ailesinden .*Brynora/ }))
  await press('Hikâyeye devam et')
  expect((await screen.findByRole('alert')).textContent).toContain('Başka bir isim')
  expect(calls.find((c) => c.cmd === 'new_character')!.args.level).toBe(2)
  expect(calls.find((c) => c.cmd === 'succeed')!.args.heir).toMatchObject({
    type: 'new',
    name: 'Osric',
    arrival: 'road',
    kinship: 'family',
  })
})

test('people show how they feel', async () => {
  const mirena = { name: 'Mirena', place: 'Han', attitude: '', note: '', alive: true }
  const feels = bond({ closeness: -35, pace: 60, mood: 15, mourns: 'Ada' })
  await open(
    {},
    saved({
      view: view({ npcs: [{ ...mirena, bond: feels }] }),
      turns: [turn({ events: [{ type: 'bond', name: 'Mirena', change: -8, reason: 'Sözünü tutmadın' }] })],
    }),
  )
  expect(story()).toMatch(/Mirena senden uzaklaştı \(−8\).*Sözünü tutmadın/)
  await tab('Kişiler')
  expect(screen.getByRole('tabpanel').textContent).toMatch(/soğuk.*Yakınlık −35.*×0,6.*yıkılmış.*Ada/s)
})
