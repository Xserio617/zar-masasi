import { expect, test } from 'vitest'
import type { GameEvent } from '../../src/lib/api'
import { marks, passages } from '../../src/lib/marks'

const moved: GameEvent = { type: 'scene_changed', title: 'Kuyu', way: '', back: false }
const hurt: GameEvent = { type: 'damage', reason: 'ok', rolls: [3], total: 3 }
const short = (text: string, events: GameEvent[] = [], live = false) =>
  marks(text, events, live).map((p) => `${p.kind}:${p.text}`)

test('each mark becomes its own kind of text', () => {
  expect(short('Aldric döner. "Kaç!" der. *Kapıyı çarpar.* (Uzakta bir çan.)')).toEqual([
    'plain:Aldric döner. ',
    'speech:"Kaç!"',
    'plain: der. ',
    'act:Kapıyı çarpar.',
    'plain: ',
    'faint:(Uzakta bir çan.)',
  ])
  expect(short('“Dur” «Peki»')).toEqual(['speech:“Dur”', 'plain: ', 'speech:«Peki»'])
})

test('a new place and a blow are shown only when they happened', () => {
  const text = '[Kuyunun dibi, gece] **Ok omzuna saplanır.**'
  expect(short(text, [moved, hurt])).toEqual(['place:Kuyunun dibi, gece', 'plain: ', 'blow:Ok omzuna saplanır.'])
  expect(short(text)).toEqual(['plain:Kuyunun dibi, gece Ok omzuna saplanır.'])
})

test('a failed check is a blow, a passed one is not', () => {
  const check = (success: boolean) => ({ type: 'check', result: { success } }) as GameEvent
  expect(short('**Ayağın kayar.**', [check(false)])).toEqual(['blow:Ayağın kayar.'])
  expect(short('**Ayağın kayar.**', [check(true)])).toEqual(['plain:Ayağın kayar.'])
})

test('an open mark counts while the text is still arriving', () => {
  expect(short('Durur. *Elini kal', [], true)).toEqual(['plain:Durur. ', 'act:Elini kal'])
  expect(short('Durur. *Elini kaldırır.')).toEqual(['plain:Durur. Elini kaldırır.'])
  expect(short('Durur. "Bekle')).toEqual(['plain:Durur. "Bekle'])
})

test('marks inside another one leave no signs behind', () => {
  expect(short('"Dur *hemen* burada"')).toEqual(['speech:"Dur hemen burada"'])
})

const said = (text: string, names: string[] = [], live = false) =>
  passages(text, names, live).map((p) => `${p.speaker ?? '-'}|${p.text}`)

test('whoever speaks is taken from the start of the paragraph', () => {
  expect(said('Sis var.\n\nGarric: *Eğilir.* "Sus."\nMirena: "Neden?"\n\nRüzgâr eser.', ['Garric', 'Mirena'])).toEqual([
    '-|Sis var.',
    'Garric|*Eğilir.* "Sus."',
    'Mirena|"Neden?"',
    '-|Rüzgâr eser.',
  ])
})

test('a short name stands for the one on record', () => {
  expect(said('Mirena: "Neden?"', ['Mirena Ashford'])).toEqual(['Mirena Ashford|"Neden?"'])
  expect(said('Yaşlı kadın: "Neden?"')).toEqual(['Yaşlı kadın|"Neden?"'])
})

test('a colon alone makes nobody speak', () => {
  expect(said('Kapıdaki eski tabelada şu yazıyor: "Kapalı."')).toEqual(['-|Kapıdaki eski tabelada şu yazıyor: "Kapalı."'])
  expect(said('Garric: üç gemi, iki kayıkçı.', ['Garric'])).toEqual(['-|Garric: üç gemi, iki kayıkçı.'])
})

test('the name counts while the words are still arriving', () => {
  expect(said('Garric:', ['Garric'], true)).toEqual(['Garric|'])
  expect(said('Garric: "Su', ['Garric'], true)).toEqual(['Garric|"Su'])
})

test('someone known may begin to speak in the middle of a line', () => {
  expect(said('Sis var. Isara: *Eğilir.* "Sus."', ['Isara'])).toEqual(['-|Sis var.', 'Isara|*Eğilir.* "Sus."'])
  expect(said('Tabelada yazıyor. Dikkat: "Uçurum."', ['Isara'])).toEqual(['-|Tabelada yazıyor. Dikkat: "Uçurum."'])
})

test('words inside the telling go to the one known person who does something there', () => {
  const people = ['Gwenara', 'Norgar', 'Jordan']
  expect(
    said('Kapı kapanıyor. Tezgâhın arkasındaki Gwenara başını kaldırıyor. "Aç mısın?" diyor, sesi yorgun. "Otur."', people),
  ).toEqual(['-|Kapı kapanıyor.', 'Gwenara|Tezgâhın arkasındaki Gwenara başını kaldırıyor. "Aç mısın?" diyor, sesi yorgun. "Otur."'])
  expect(said('"Ambar mı?" diyor Jordan, omuz silkip.', people)).toEqual(['Jordan|"Ambar mı?" diyor Jordan, omuz silkip.'])
  expect(said("Gwenara, Norgar'a dönüyor. \"Jordan geldi.\"", people)).toEqual(["Gwenara|Gwenara, Norgar'a dönüyor. \"Jordan geldi.\""])
})

test('nobody is guessed to speak when it is not clear', () => {
  const people = ['Gwenara', 'Jordan']
  for (const text of [
    'Gwenara ile Jordan fısıldaşıyor. "Yarın gece."',
    'İçeriden bir ses geliyor. "Kim var orada?"',
    'Gwenara\'nın arkasında bir tabela var. "Kapalı."',
    'Gwenara sana "Kör Martı" hanını gösteriyor.',
    'Gwenara bakıyor. "Bir oda ver," diyorsun.',
    'Gwenara looks up. "A room," you say.',
  ])
    expect(said(text, people)).toEqual([`-|${text}`])
})

test('a second paragraph of the same speaker stays in the same balloon', () => {
  const first = 'Norgar: "Ambara git."\n\n'
  expect(said(first + '*Pencereye bakıyor.* "Fenere dikkat et."', ['Norgar'])).toEqual([
    'Norgar|"Ambara git."\n\n*Pencereye bakıyor.* "Fenere dikkat et."',
  ])
  expect(said(first + '*Rüzgâr kapıyı çarpıyor.*', ['Norgar'])).toHaveLength(2)
  expect(said(first + '*Jordan başını kaldırıyor.* "Ambar mı?"', ['Norgar', 'Jordan'])[1]).toMatch(/^Jordan\|/)
})
