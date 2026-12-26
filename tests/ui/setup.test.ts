import { fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { expect, test, vi } from 'vitest'
import type { Setup as SetupInfo } from '../../src/lib/api'
import Setup from '../../src/screens/Setup.svelte'
import { type Handlers, backend, fail } from './helpers'

const fresh: SetupInfo = { settings: null, hasKey: false }
const saved: SetupInfo = {
  settings: { provider: 'anthropic', base_url: '', model: 'm', lang: 'tr' },
  hasKey: true,
}
function open(handlers: Handlers, setup = fresh) {
  const onsaved = vi.fn()
  render(Setup, { lang: 'tr', setup, onsaved, onlang: () => {} })
  return { ...backend(handlers), onsaved }
}
const type = (label: string | RegExp, value: string) =>
  fireEvent.input(screen.getByLabelText(label), { target: { value } })
const choose = (value: string) => fireEvent.change(screen.getByLabelText('Sağlayıcı'), { target: { value } })
const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }))

test('address is asked only for compatible providers', async () => {
  open({})
  expect(screen.queryByLabelText('Adres')).toBeNull()
  await choose('openai_compat')
  expect(screen.getByLabelText('Adres')).toBeTruthy()
})

test('DeepSeek comes first and needs only a key', async () => {
  const { calls, onsaved } = open({ save_setup: () => null })
  expect((screen.getByLabelText('Sağlayıcı') as HTMLSelectElement).value).toBe('deepseek')
  expect(screen.queryByLabelText('Model')).toBeNull()
  expect(screen.queryByLabelText('Adres')).toBeNull()
  expect(screen.getByText(/platform\.deepseek\.com/)).toBeTruthy()
  await type('API key', 'secret')
  await click('Kaydet ve başla')
  await waitFor(() => expect(onsaved).toHaveBeenCalled())
  expect(calls[0].args.settings).toEqual({ provider: 'deepseek', base_url: '', model: 'deepseek-flash', lang: 'tr' })
})

test('says where the text and the key go', () => {
  open({})
  expect(screen.getByText(/seçtiğin sağlayıcıya gider/)).toBeTruthy()
  expect(screen.getByText(/kimlik kasasında/)).toBeTruthy()
})

test.each([
  ['ready', () => 'ready', /Bağlantı hazır/],
  ['no_tool_support', () => 'no_tool_support', /araç kullanamıyor/],
  ['invalid_key', () => fail('invalid_key'), /key'i kabul etmedi/],
])('connection result %s has its own text', async (_, answer, text) => {
  open({ test_connection: answer })
  await choose('anthropic')
  await type('Model', 'm')
  await type('API key', 'k')
  await click('Bağlantıyı dene')
  expect(await screen.findByText(text)).toBeTruthy()
})

test('saving hands over the key and empties the box', async () => {
  const { calls, onsaved } = open({ save_setup: () => null })
  await choose('anthropic')
  await type('Model', 'm')
  await type('API key', 'secret')
  await click('Kaydet ve başla')
  await waitFor(() => expect(onsaved).toHaveBeenCalled())
  expect(calls[0].args).toMatchObject({ key: 'secret', settings: { provider: 'anthropic', model: 'm', lang: 'tr' } })
  expect((screen.getByLabelText('API key') as HTMLInputElement).value).toBe('')
})

test('a failed save keeps the key box and says why', async () => {
  const { onsaved } = open({ save_setup: () => fail('vault') })
  await choose('anthropic')
  await type('Model', 'm')
  await type('API key', 'secret')
  await click('Kaydet ve başla')
  expect(await screen.findByRole('alert')).toBeTruthy()
  expect(onsaved).not.toHaveBeenCalled()
  expect((screen.getByLabelText('API key') as HTMLInputElement).value).toBe('secret')
})

test('a stored key is mentioned, not shown', async () => {
  const { calls } = open({ save_setup: () => null }, saved)
  expect(screen.getByText(/Key kayıtlı/)).toBeTruthy()
  await click('Kaydet')
  expect(calls[0].args.key).toBeNull()
})

test('the rules licence can be read', () => {
  open({}, saved)
  expect(screen.getByText(/System Reference Document 5.2.1/)).toBeTruthy()
})
