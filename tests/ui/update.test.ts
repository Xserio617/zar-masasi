import { fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { expect, test } from 'vitest'
import App from '../../src/App.svelte'
import { type Handlers, backend, fail } from './helpers'

const settings = { provider: 'anthropic', base_url: '', model: 'm', lang: 'tr' }
const start = (handlers: Handlers) => {
  const b = backend({ get_setup: () => ({ settings, hasKey: true }), list_adventures: () => [], ...handlers })
  render(App)
  return b
}

test('a new version is announced and leads to the download page', async () => {
  const { count } = start({ check_update: () => '0.2.0', open_download: () => null })
  expect(await screen.findByText(/0\.2\.0 sürümü çıktı/)).toBeTruthy()
  await fireEvent.click(screen.getByRole('button', { name: 'İndirme sayfasını aç' }))
  expect(count('open_download')).toBe(1)
})

test('a browser that does not open is explained', async () => {
  start({ check_update: () => '0.2.0', open_download: () => fail('browser') })
  await fireEvent.click(await screen.findByRole('button', { name: 'İndirme sayfasını aç' }))
  expect((await screen.findByRole('alert')).textContent).toMatch(/Tarayıcı açılamadı/)
})

for (const [name, answer] of [['the newest version', () => null], ['a failed check', () => fail('network')]] as const)
  test(`${name} shows nothing`, async () => {
    const { count } = start({ check_update: answer })
    await screen.findByText(/Henüz maceran yok/)
    await waitFor(() => expect(count('check_update')).toBe(1))
    expect(screen.queryByRole('button', { name: 'İndirme sayfasını aç' })).toBeNull()
    expect(screen.queryByRole('alert')).toBeNull()
  })

test('asks once, not on every return to the list', async () => {
  const { count } = start({ check_update: () => '0.2.0' })
  await fireEvent.click(await screen.findByRole('button', { name: 'Ayarlar' }))
  await fireEvent.click(await screen.findByRole('button', { name: 'Geri dön' }))
  expect(await screen.findByText(/0\.2\.0 sürümü çıktı/)).toBeTruthy()
  expect(count('check_update')).toBe(1)
})
