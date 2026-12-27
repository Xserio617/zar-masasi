import { Channel, invoke } from '@tauri-apps/api/core'

export type Lang = 'tr' | 'en'
export type Provider = 'deepseek' | 'anthropic' | 'openai_compat'
export type Ability = 'str' | 'dex' | 'con' | 'int' | 'wis' | 'cha'
export type RollMode = 'normal' | 'advantage' | 'disadvantage'
export type Life = 'awake' | 'stable' | 'dead' | { dying: { successes: number; failures: number } }

export interface Settings {
  provider: Provider
  base_url: string
  model: string
  lang: Lang
}
export interface Setup {
  settings: Settings | null
  hasKey: boolean
}
export interface AdventureInfo {
  id: number
  title: string
  character: string
  turns: number
  updated_at: number
}
export interface StoryItem {
  name: string
  note: string
  icon: string
}
export type Gender = 'woman' | 'man' | 'nonbinary' | 'open'
/** Who the character is beyond the rules. Everything may be left open. */
export interface About {
  gender: Gender
  age: number | null
  personality: string
  past: string
}
export interface Usage {
  /** Everything that was sent, cached or not. */
  input_tokens: number
  output_tokens: number
  cached_tokens: number
}
export interface Worn {
  slot: string
  /** The name on record. */
  item: string
}
export type Species = 'Human' | 'Elf' | 'Dwarf' | 'Halfling'
export type Class = 'Fighter' | 'Rogue' | 'Wizard' | 'Cleric'
export interface Character {
  name: string
  about: About
  species: Species
  class: Class
  level: number
  xp: number
  abilities: Record<Ability, number>
  skills: string[]
  hp: number
  max_hp: number
  ac: number
  life: Life
  items: { kind: string; count: number }[]
  story_items: StoryItem[]
  worn: Worn[]
}
export interface Spot {
  x: number
  y: number
}
export interface Cell {
  ground: string
  object: string | null
}
export interface MapView {
  name: string
  width: number
  height: number
  /** Row by row; null where the player has not looked yet. */
  cells: (Cell | null)[]
  player: Spot
  people: (Spot & { name: string; alive: boolean })[]
}
/** Something the DM must not forget. Closed ones are over. */
export interface Fact {
  id: number
  turn: number
  kind: string
  text: string
  open: boolean
}
/** Stands in for the turns up to `last_turn`, which the DM no longer reads. */
export interface Chapter {
  last_turn: number
  text: string
}
/** A null text deletes the entry. */
export type JournalEdit =
  | { target: 'fact'; id: number; text: string | null }
  | { target: 'chapter'; last_turn: number; text: string | null }
export interface PlayerView {
  character: Character
  scene: { title: string; description: string }
  npcs: { name: string; place: string; attitude: string; note: string; alive: boolean }[]
  revealed: string[]
  facts: Fact[]
  chapters: Chapter[]
  map: MapView | null
  /** The way to the next level. Nothing is needed at the highest one. */
  progress: { have: number; need: number; part: number }
  usage: Usage
}
export type CheckEvent = {
  type: 'check'
  /** Read before the die falls. Missing in old turns. */
  lead?: string
  reason: string
  request: { ability: Ability; skill: string | null; dc: number; mode: RollMode }
  result: { rolls: number[]; kept: number; modifier: number; total: number; dc: number; success: boolean }
}
export type GameEvent =
  | CheckEvent
  | { type: 'damage' | 'heal'; reason: string; rolls: number[]; total: number }
  | { type: 'death_save'; roll: number }
  | { type: 'npc_changed' | 'map_drawn'; name: string }
  | { type: 'scene_changed'; title: string; way?: string; back?: boolean }
  | { type: 'moved'; name: string; path: Spot[] }
  | { type: 'item_gained' | 'item_lost'; item: string; count: number }
  | { type: 'secret_revealed'; text: string }
  | { type: 'settled'; kind: string; text: string }
  | { type: 'experience'; amount: number }
  | { type: 'level_up'; level: number; max_hp: number }
export interface SavedTurn {
  no: number
  player: string
  narration: string
  events: GameEvent[]
  /** Null in turns played before tokens were counted. */
  usage: Usage | null
}
export interface OpenAdventure {
  /** A turn is being played right now, with the pending text. */
  running: boolean
  view: PlayerView
  turns: SavedTurn[]
  pendingText: string | null
}
export interface PlayedTurn {
  view: PlayerView
  turn: SavedTurn
}
export type LiveMessage =
  | { kind: 'text'; text: string }
  | { kind: 'game'; event: GameEvent }
  /** How things stand before the telling begins. */
  | { kind: 'view'; view: PlayerView }

export class ApiError extends Error {
  constructor(readonly code: string) {
    super(code)
  }
}
export const codeOf = (e: unknown) => (e instanceof ApiError ? e.code : 'unknown')

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args)
  } catch (e) {
    const code = (e as { code?: unknown } | null)?.code
    throw new ApiError(typeof code === 'string' ? code : 'unknown')
  }
}

export const getSetup = () => call<Setup>('get_setup')
export const saveSetup = (settings: Settings, key: string | null) => call<null>('save_setup', { settings, key })
export const testConnection = (settings: Settings, key: string | null) =>
  call<'ready' | 'no_tool_support'>('test_connection', { settings, key })
export const listAdventures = () => call<AdventureInfo[]>('list_adventures')
export interface NewAdventure {
  title: string
  premise: string
  characterName: string
  species: Species
  class: Class
  about: About
}
export const createAdventure = (a: NewAdventure) => call<number>('create_adventure', { ...a })
/** What a new character would be. */
export const newCharacter = (species: Species, name: Class) =>
  call<Character>('new_character', { species, class: name })
export const openAdventure = (id: number) => call<OpenAdventure>('open_adventure', { id })
export const editJournal = (id: number, edit: JournalEdit) => call<PlayerView>('edit_journal', { id, edit })
export const wear = (id: number, item: string, on: boolean) => call<PlayerView>('wear', { id, item, on })
export const randomName = (gender: Gender) => call<string>('random_name', { gender })
export function takeTurn(id: number, text: string, onmessage: (m: LiveMessage) => void) {
  const channel = new Channel<LiveMessage>()
  channel.onmessage = onmessage
  return call<PlayedTurn>('take_turn', { id, text, channel })
}
