import { expect, test } from 'vitest'
import tiles from '../../src/assets/tiles.json'
import { en, t, tr } from '../../src/lib/i18n'

const codes = `missing_key invalid_key model_not_found no_credit rate_limited overloaded bad_request network
  bad_response insecure_url empty_input input_too_long character_dead tool_limit truncated refused empty_reply
  turn_in_progress not_found newer_version storage vault missing_model missing_setup no_map no_path cannot_move no_decision no_record
  unknown`.split(/\s+/)

test('both languages have the same texts', () => {
  expect(Object.keys(en).sort()).toEqual(Object.keys(tr).sort())
})

test('every error code and drawing has a text', () => {
  // Names with a colon are edges and variants of another drawing.
  const names = Object.keys(tiles).filter((n) => !n.includes(':') && n !== 'fog')
  for (const key of [...codes.map((c) => `error.${c}`), ...names.map((n) => `tile.${n}`)]) {
    expect(tr, key).toHaveProperty([key])
  }
})

test('fills in values', () => {
  expect(t('tr', 'home.turns', { name: 'Işıl', count: 3 })).toBe('Işıl ile 3 tur oynandı')
})
