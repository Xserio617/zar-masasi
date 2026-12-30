import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { expect, test, vi } from 'vitest'
import App from '../../src/App.svelte'
import Home from '../../src/screens/Home.svelte'
import type { Character } from '../../src/lib/api'
import { type Handlers, backend, fail, view } from './helpers'

const starter = (species: string, name: string): Character => ({
  ...view().character,
  species: species as Character['species'],
  class: name as Character['class'],
  max_hp: name === 'Wizard' ? 8 : 12,
  items: [{ kind: name === 'Wizard' ? 'spellbook' : 'greatsword', count: 1 }, { kind: 'gold', count: 5 }],
  story_items: [],
  worn: [],
})

function open(handlers: Handlers) {
  const b = backend({ new_character: ({ species, class: c }) => starter(species, c), ...handlers })
  const onopen = vi.fn()
  render(Home, { lang: 'tr', onopen, onsettings: () => {} })
  return { ...b, onopen }
}
const settings = { provider: 'anthropic', base_url: '', model: 'm', lang: 'tr' }

test('an empty list invites to start', async () => {
  open({ list_adventures: () => [] })
  expect(await screen.findByText(/Henüz maceran yok/)).toBeTruthy()
})

test('lists adventures and opens one', async () => {
  const { onopen } = open({
    list_adventures: () => [{ id: 7, title: 'Sisli Liman', character: 'Brynora', turns: 3, updated_at: 0 }],
  })
  await fireEvent.click(await screen.findByRole('button', { name: /Sisli Liman/ }))
  expect(onopen).toHaveBeenCalledWith(7)
})

test('a new adventure asks for title, character and world', async () => {
  const { calls, onopen } = open({ list_adventures: () => [], create_adventure: () => 9 })
  await screen.findByText(/Henüz maceran yok/)
  await fireEvent.click(screen.getByRole('button', { name: 'Yeni macera' }))
  for (const [label, value] of [['Maceranın adı', 'Sis'], ['Karakterinin adı', 'Ada'], [/Nasıl bir dünya/, 'Liman']] as const)
    await fireEvent.input(screen.getByLabelText(label), { target: { value } })
  await fireEvent.click(screen.getByRole('button', { name: 'Maceraya gir' }))
  await waitFor(() => expect(onopen).toHaveBeenCalledWith(9))
  expect(calls.at(-1)!.args).toEqual({ title: 'Sis',
    premise: 'Liman',
    characterName: 'Ada',
    species: 'Human',
    class: 'Fighter',
    about: { gender: 'open', age: null, personality: '', past: '' },
  })
})

test('a storage problem is explained', async () => {
  open({ list_adventures: () => fail('storage') })
  expect((await screen.findByRole('alert')).textContent).toMatch(/kayıt dosyası/i)
})

test('starts with setup, or with the list once set up', async () => {
  backend({ get_setup: () => ({ settings: null, hasKey: false }) })
  const { unmount } = render(App)
  expect(await screen.findByLabelText('API key')).toBeTruthy()
  unmount()
  backend({
    get_setup: () => ({ settings, hasKey: true }),
    list_adventures: () => [{ id: 7, title: 'Sis', character: 'Brynora', turns: 0, updated_at: 0 }],
    open_adventure: () => ({ view: view(), turns: [], pendingText: null }),
  })
  render(App)
  await fireEvent.click(await screen.findByRole('button', { name: /Sis/ }))
  expect(await screen.findByLabelText('Ne yapıyorsun?')).toBeTruthy()
})

test('says who the character is', async () => {
  const { calls, onopen } = open({ list_adventures: () => [], create_adventure: () => 9 })
  await fireEvent.click(await screen.findByRole('button', { name: 'Yeni macera' }))
  const fields = [
    ['Maceranın adı', 'Sis'],
    ['Karakterinin adı', 'Ada'],
    ['Yaşı', '34'],
    ['Kişiliği', 'Alaycı'],
    ['Geçmişi', 'Kardeşi kayıp'],
  ] as const
  for (const [label, value] of fields) await fireEvent.input(screen.getByLabelText(label), { target: { value } })
  await fireEvent.change(screen.getByLabelText('Cinsiyeti'), { target: { value: 'woman' } })
  await fireEvent.click(screen.getByRole('button', { name: 'Maceraya gir' }))
  await waitFor(() => expect(onopen).toHaveBeenCalled())
  expect(calls.at(-1)!.args.about).toEqual({ gender: 'woman', age: 34, personality: 'Alaycı', past: 'Kardeşi kayıp' })
})

test('the program can name the character', async () => {
  const { calls } = open({ list_adventures: () => [], random_name: () => 'Brynora' })
  await fireEvent.click(await screen.findByRole('button', { name: 'Yeni macera' }))
  await fireEvent.change(screen.getByLabelText('Cinsiyeti'), { target: { value: 'woman' } })
  await fireEvent.click(screen.getByRole('button', { name: 'Rastgele isim' }))
  await waitFor(() => expect((screen.getByLabelText('Karakterinin adı') as HTMLInputElement).value).toBe('Brynora'))
  expect(calls.at(-1)).toMatchObject({ cmd: 'random_name', args: { gender: 'woman' } })
})

test('class and species are chosen and shown with what they bring', async () => {
  const { calls, onopen } = open({ list_adventures: () => [], create_adventure: () => 9 })
  await fireEvent.click(await screen.findByRole('button', { name: 'Yeni macera' }))
  for (const [group, count] of [['Sınıfı', 16], ['Irkı', 9]] as const)
    expect(within(screen.getByRole('group', { name: group })).getAllByRole('radio')).toHaveLength(count)
  const start = () => screen.getByRole('region', { name: 'Başlangıçta' }).textContent
  await waitFor(() => expect(start()).toMatch(/12 can.*Büyük kılıç/s))
  await fireEvent.click(screen.getByRole('radio', { name: /Büyücü/ }))
  await fireEvent.click(screen.getByRole('radio', { name: /Elf/ }))
  await waitFor(() => expect(start()).toMatch(/8 can.*Büyü kitabı/s))
  for (const [label, value] of [['Maceranın adı', 'Sis'], ['Karakterinin adı', 'Ada']] as const)
    await fireEvent.input(screen.getByLabelText(label), { target: { value } })
  await fireEvent.click(screen.getByRole('button', { name: 'Maceraya gir' }))
  await waitFor(() => expect(onopen).toHaveBeenCalled())
  expect(calls.at(-1)!.args).toMatchObject({ species: 'Elf', class: 'Wizard' })
})
