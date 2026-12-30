import { expect, test } from 'vitest'
import items from '../../src/assets/items.json'
import tiles from '../../src/assets/tiles.json'
import { slotOf } from '../../src/lib/gear'
import { CLASSES, SPECIES } from '../../src/lib/api'
import { en, t, tr } from '../../src/lib/i18n'

const codes = `missing_key invalid_key model_not_found no_credit rate_limited overloaded bad_request network
  bad_response insecure_url empty_input input_too_long character_dead tool_limit truncated refused empty_reply
  turn_in_progress not_found newer_version storage vault missing_model missing_setup  no_decision no_record not_wearable fight_in_progress not_now name_taken browser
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
    dagger shortbow arrows quarterstaff mace thieves_tools holy_symbol spellbook burglars_pack scholars_pack priests_pack
    greataxe handaxe spear sickle longsword scimitar longbow studded_leather explorers_pack entertainers_pack instrument
    herbalism_kit crystal orb occult_book mistletoe`
  for (const kind of kinds.split(/\s+/)) {
    for (const group of ['tile', 'about', 'sort']) expect(tr).toHaveProperty([`${group}.${kind}`])
    expect(items, kind).toHaveProperty([kind])
    if (kind !== 'arrows') expect(slotOf(kind), kind).toBeTruthy()
  }
})

test('every class and species is described', () => {
  for (const c of CLASSES) for (const group of ['class', 'role', 'magic', 'path', 'pathNote']) expect(tr).toHaveProperty([`${group}.${c}`])
  for (const s of SPECIES) for (const group of ['species', 'trait']) expect(tr).toHaveProperty([`${group}.${s}`])
})

test('everything in a fight has a name and a picture', () => {
  const magic = `vicious_mockery dissonant_whispers starry_wisp ice_knife sorcerous_burst chromatic_orb eldritch_blast
    flurry breath fists fire_bolt magic_missile sacred_flame guiding_bolt acid_flask fire_flask wither life_drain lands_aid
    shield_bash`
  for (const a of magic.split(/\s+/)) {
    expect(tr).toHaveProperty([`with.${a}`])
    expect(items, a).toHaveProperty([`with:${a}`])
  }
  const acts = `second_wind rage reckless smite mark sorcery surge patient_defense rush dash dodge approach retreat flee end
    healing_word lay_on_hands cure inspire evil_eye aim rune_edge rune_ward brace sacred_weapon`
  for (const a of acts.split(/\s+/)) for (const group of ['act', 'actNote']) expect(tr).toHaveProperty([`${group}.${a}`])
  const did = `dash dodge stand retreat surge inspire inspired mark hex rage reckless sorcery rush relentless dies soft_rage
    soft_deflect soft_endurance soft_spare soft_cover evil_eye aim rune_edge rune_ward brace sacred_weapon cutting toppled
    blessing`
  for (const what of did.split(/\s+/)) expect(tr).toHaveProperty([`log.${what}`])
  for (const s of 'raging reckless dodging prone inspired sorcery aiming runed blessed'.split(' ')) expect(tr).toHaveProperty([`state.${s}`])
})

test('fills in values', () => {
  expect(t('tr', 'home.turns', { name: 'Brynora', count: 3 })).toBe('Brynora ile 3 tur oynandı')
})
