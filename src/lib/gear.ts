import type { Character, Worn } from './api'

export type Slot = 'head' | 'neck' | 'back' | 'body' | 'main_hand' | 'off_hand' | 'ring' | 'belt'

/** Each place on the body with the drawing that stands in it while it is empty. */
export const SLOTS: Record<Slot, string> = {
  head: 'thing_mask',
  neck: 'thing_amulet',
  body: 'chain_mail',
  main_hand: 'greatsword',
  back: 'thing_cloth',
  ring: 'thing_ring',
  belt: 'thing_pouch',
  off_hand: 'thing_shield',
}

/** Where each drawing goes. The engine decides; this is the same list as in `gear.rs`. */
const PLACES: Record<string, Slot> = {
  chain_mail: 'body',
  greatsword: 'main_hand',
  flail: 'main_hand',
  javelin: 'main_hand',
  dungeoneers_pack: 'back',
  leather_armor: 'body',
  chain_shirt: 'body',
  robe: 'body',
  shield: 'off_hand',
  shortsword: 'main_hand',
  dagger: 'main_hand',
  shortbow: 'main_hand',
  quarterstaff: 'main_hand',
  mace: 'main_hand',
  thieves_tools: 'belt',
  holy_symbol: 'neck',
  spellbook: 'belt',
  burglars_pack: 'back',
  scholars_pack: 'back',
  priests_pack: 'back',
  greataxe: 'main_hand',
  handaxe: 'main_hand',
  spear: 'main_hand',
  sickle: 'main_hand',
  longsword: 'main_hand',
  scimitar: 'main_hand',
  longbow: 'main_hand',
  studded_leather: 'body',
  explorers_pack: 'back',
  entertainers_pack: 'back',
  instrument: 'belt',
  herbalism_kit: 'belt',
  crystal: 'neck',
  orb: 'belt',
  occult_book: 'belt',
  mistletoe: 'neck',
  thing_mask: 'head',
  thing_amulet: 'neck',
  thing_cloth: 'back',
  thing_blade: 'main_hand',
  thing_shield: 'off_hand',
  thing_torch: 'off_hand',
  thing_ring: 'ring',
  thing_pouch: 'belt',
  thing_potion: 'belt',
  thing_rope: 'belt',
  thing_tool: 'belt',
  thing_key: 'belt',
  thing_herb: 'belt',
  thing_drink: 'belt',
}
export const slotOf = (icon: string): Slot | undefined => PLACES[icon]

/** What takes both hands, so nothing fits in the other one. */
export const TWO_HANDED = ['greatsword', 'greataxe', 'shortbow', 'longbow']

/** The drawing of something, by its name on record. */
export function iconOf(item: string, things: { name: string; icon: string }[]) {
  const own = things.find((s) => s.name === item)
  return own ? `thing_${own.icon}` : item
}

/** The layers of `hero.png` in the order they lie in the picture, which is also back to front. */
const LAYERS = ['cloak', 'pack', 'body', 'robe', 'leather', 'studded', 'shirt', 'mail', 'straps', 'clasp', 'amulet', 'symbol',
  'crystal', 'mistletoe', 'belt', 'mask', 'greatsword', 'greataxe', 'longsword', 'flail', 'javelin', 'spear', 'shortsword',
  'scimitar', 'sickle', 'handaxe', 'shortbow', 'longbow', 'staff', 'mace', 'blade', 'shield', 'steel', 'torch', 'ring'] as const
type Layer = (typeof LAYERS)[number]
export const LAYER_COUNT = LAYERS.length

const SHOWS: Record<string, Layer[]> = {
  thing_cloth: ['cloak', 'clasp'],
  dungeoneers_pack: ['pack', 'straps'],
  burglars_pack: ['pack', 'straps'],
  scholars_pack: ['pack', 'straps'],
  priests_pack: ['pack', 'straps'],
  explorers_pack: ['pack', 'straps'],
  entertainers_pack: ['pack', 'straps'],
  studded_leather: ['studded'],
  greataxe: ['greataxe'],
  longsword: ['longsword'],
  spear: ['spear'],
  scimitar: ['scimitar'],
  sickle: ['sickle'],
  handaxe: ['handaxe'],
  longbow: ['longbow'],
  crystal: ['crystal'],
  mistletoe: ['mistletoe'],
  leather_armor: ['leather'],
  chain_shirt: ['shirt'],
  robe: ['robe'],
  shield: ['steel'],
  shortsword: ['shortsword'],
  dagger: ['blade'],
  shortbow: ['shortbow'],
  quarterstaff: ['staff'],
  mace: ['mace'],
  holy_symbol: ['symbol'],
  chain_mail: ['mail'],
  thing_amulet: ['amulet'],
  thing_mask: ['mask'],
  greatsword: ['greatsword'],
  flail: ['flail'],
  javelin: ['javelin'],
  thing_blade: ['blade'],
  thing_shield: ['shield'],
  thing_torch: ['torch'],
  thing_ring: ['ring'],
}

/** Which layers to put on top of each other for what is worn. */
export function layersOf(worn: Worn[], things: Character['story_items']): number[] {
  const shown = new Set<Layer>(['body'])
  for (const w of worn) for (const l of SHOWS[iconOf(w.item, things)] ?? (w.slot === 'belt' ? ['belt'] as const : [])) shown.add(l)
  return LAYERS.flatMap((l, i) => (shown.has(l) ? [i] : []))
}
