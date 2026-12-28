import { expect, test } from 'vitest'
import items from '../../src/assets/items.json'
import tiles from '../../src/assets/tiles.json'
import { slotOf } from '../../src/lib/gear'
import { en, t, tr } from '../../src/lib/i18n'

const codes = `missing_key invalid_key model_not_found no_credit rate_limited overloaded bad_request network
  bad_response insecure_url empty_input input_too_long character_dead tool_limit truncated refused empty_reply
  turn_in_progress not_found newer_version storage vault missing_model missing_setup  no_decision no_record not_wearable fight_in_progress not_now
  unknown`.split(/\s+/)

test('both languages have the same texts', () => {
  expect(Object.keys(en).sort()).toEqual(Object.keys(tr).sort())
})

test('every error code and drawing has a text', () => {
  // Names with a colon are edges and variants of another drawing.
  const names = Object.keys({ ...tiles, ...items }).filter((n) => !n.includes(':') && n !== 'fog')
  for (const key of [...codes.map((c) => `error.${c}`), ...names.map((n) => `tile.${n}`)]) {
    expect(tr, key).toHaveProperty([key])
  }
})

test('everything the game can hand out has a text and a place', () => {
  const kinds = `chain_mail greatsword flail javelin dungeoneers_pack leather_armor chain_shirt robe shield shortsword
    dagger shortbow arrows quarterstaff mace thieves_tools holy_symbol spellbook burglars_pack scholars_pack priests_pack`
  for (const kind of kinds.split(/\s+/)) {
    for (const group of ['tile', 'about', 'sort']) expect(tr).toHaveProperty([`${group}.${kind}`])
    expect(items, kind).toHaveProperty([kind])
    if (kind !== 'arrows') expect(slotOf(kind), kind).toBeTruthy()
  }
})

test('fills in values', () => {
  expect(t('tr', 'home.turns', { name: 'Brynora', count: 3 })).toBe('Brynora ile 3 tur oynandı')
})
