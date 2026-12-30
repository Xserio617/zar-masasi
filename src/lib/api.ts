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
export const SPECIES = ['Human', 'Elf', 'Dwarf', 'Halfling', 'Dragonborn', 'Gnome', 'Goliath', 'Orc', 'Tiefling'] as const
export type Species = (typeof SPECIES)[number]
export const CLASSES = ['Fighter', 'Rogue', 'Wizard', 'Cleric', 'Barbarian', 'Bard', 'Druid', 'Monk', 'Paladin', 'Ranger',
  'Sorcerer', 'Warlock', 'Alchemist', 'Runeblade', 'Witch', 'Shieldbearer'] as const
export type Class = (typeof CLASSES)[number]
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
  people: (Spot & { name: string; alive: boolean; foe?: string | null; friend?: boolean })[]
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
/** Somebody who travels and fights with the character. */
export interface Companion {
  character: Character
  manner: string
  /** What they told about themselves so far. */
  told: string[]
  more: boolean
}
/** What somebody feels about the character. */
export interface Bond {
  /** From -100 to 100. */
  closeness: number
  /** How fast they warm to the character, in percent. */
  pace: number
  /** From 0 to 100. */
  mood: number
  tie: 'stranger' | 'family' | 'friend' | 'enemy'
  romance: boolean
  mourns: string | null
}
export type Arrival = 'captive' | 'road' | 'same_enemy' | 'search'
export type Kinship = 'stranger' | 'family' | 'friend'
/** Who takes the place of a dead character. */
export type Heir =
  | { type: 'companion'; name: string }
  | { type: 'new'; name: string; species: Species; class: Class; about: About; arrival: Arrival; kinship: Kinship }
export interface PlayerView {
  character: Character
  scene: { title: string; description: string }
  npcs: { name: string; place: string; attitude: string; note: string; alive: boolean; bond: Bond }[]
  party: Companion[]
  revealed: string[]
  facts: Fact[]
  chapters: Chapter[]
  map: MapView | null
  /** Missing in tests and before the first fight. */
  fight?: FightView | null
  /** Characters the player had before, and the last turn of each. */
  fallen: { name: string; last_turn: number }[]
  /** The way to the next level. Nothing is needed at the highest one. */
  progress: { have: number; need: number; part: number }
  usage: Usage
}
export type Outcome = 'won' | 'fell' | 'escaped'
export interface Strike {
  rolls: number[]
  kept: number
  modifier: number
  sum: number
  against: number
  /** The target rolled to get out of the way. */
  dodge: boolean
  hit: boolean
  crit: boolean
  damage: number[]
  total: number
}
type Deed =
  | 'dash' | 'dodge' | 'retreat' | 'stand' | 'surge' | 'inspire' | 'inspired' | 'mark' | 'hex' | 'rage' | 'reckless'
  | 'sorcery' | 'rush' | 'relentless' | 'dies' | 'evil_eye' | 'aim' | 'rune_edge' | 'rune_ward' | 'brace' | 'sacred_weapon'
  | 'cutting' | 'toppled' | 'blessing'
export type FightEvent =
  | { type: 'initiative'; order: [name: string, initiative: number][] }
  | { type: 'round'; round: number }
  | { type: 'moved'; name: string; path: Spot[] }
  | { type: 'attack'; name: string; target: string; with: string; strike: Strike; reaction: boolean; left: number }
  | { type: 'graze'; name: string; target: string; total: number; left: number }
  | { type: 'healed'; name: string; with: string; rolls: number[]; total: number; by?: string }
  | { type: 'softened'; name: string; what: 'rage' | 'deflect' | 'endurance' | 'spare' | 'rush' | 'cover'; total: number }
  | { type: 'death_save'; name: string; roll: number }
  | { type: 'did'; name: string; what: Deed }
  | { type: 'escape'; roll: number; modifier: number; total: number; dc: number; success: boolean }
  | { type: 'prone' | 'down' | 'fled'; name: string }
  | { type: 'over'; result: Outcome; xp: number }
  | { type: 'level_up'; level: number; max_hp: number }
export type FightAction =
  | { type: 'attack'; with: string; target: string }
  | { type: 'approach' | 'mark' | 'evil_eye' | Help; target: string }
  | { type: 'begin' | 'dash' | 'dodge' | 'retreat' | 'second_wind' | 'surge' | 'flee' | 'end' }
  | { type: 'rage' | 'reckless' | 'smite' | 'sorcery' | 'rush' | 'patient_defense' }
  | { type: 'aim' | 'rune_edge' | 'rune_ward' | 'brace' | 'sacred_weapon' }
/** What is done for somebody of the team. */
export type Help = 'healing_word' | 'lay_on_hands' | 'cure' | 'inspire'
export interface Choice {
  with: string
  /** Pairs of how many and how many sides. */
  dice: [number, number][]
  plus: number
  slot: boolean
  off_hand: boolean
  /** The hero walks up to the target first where `walks` is set. */
  targets: { name: string; chance: number; walks: boolean }[]
}
export interface Foe {
  name: string
  kind: string
  /** Percent. */
  health: number
  fate: 'standing' | 'down' | 'fled'
  fell: Spot | null
  shaken: boolean
  open: boolean
  slowed: boolean
  marked: boolean
  away: number | null
}
export interface Friend {
  name: string
  hp: number
  max_hp: number
  life: Life
  /** Hit points on top that are lost first. */
  spare: number
  states: string[]
}
export interface FightView {
  /** 0 until the initiative is rolled. */
  round: number
  result: Outcome | null
  order: [name: string, initiative: number][]
  foes: Foe[]
  /** The hero comes first. */
  team: Friend[]
  moves: number
  action: boolean
  bonus: boolean
  prone: boolean
  dodging: boolean
  attacks: Choice[]
  others: string[]
  aid: { what: Help; targets: string[] }[]
  slots: number
  /** How often other things still work. */
  left: [what: string, count: number][]
  reach: Spot[]
  log: FightEvent[]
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
  | { type: 'joined' | 'left'; name: string }
  | { type: 'bond'; name: string; change: number; reason: string }
  | { type: 'romance'; name: string; begins: boolean }
  | { type: 'story_told'; name: string; text: string }
  | { type: 'item_gained' | 'item_lost'; item: string; count: number }
  | { type: 'secret_revealed'; text: string }
  | { type: 'settled'; kind: string; text: string }
  | { type: 'fight_begins'; foes: string[] }
  | { type: 'rested'; long: boolean; healed: number }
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
export const newCharacter = (species: Species, name: Class, level: number) =>
  call<Character>('new_character', { species, class: name, level })
export const openAdventure = (id: number) => call<OpenAdventure>('open_adventure', { id })
export const editJournal = (id: number, edit: JournalEdit) => call<PlayerView>('edit_journal', { id, edit })
export const wear = (id: number, item: string, on: boolean) => call<PlayerView>('wear', { id, item, on })
export const succeed = (id: number, heir: Heir) => call<PlayerView>('succeed', { id, heir })
export const fight = (id: number, action: FightAction) =>
  call<{ view: PlayerView; events: FightEvent[] }>('fight', { id, action })
export const randomName = (gender: Gender) => call<string>('random_name', { gender })
/** The newer version, or null when this is the newest. */
export const checkUpdate = () => call<string | null>('check_update')
export const openDownload = () => call<null>('open_download')
export function takeTurn(id: number, text: string, onmessage: (m: LiveMessage) => void) {
  const channel = new Channel<LiveMessage>()
  channel.onmessage = onmessage
  return call<PlayedTurn>('take_turn', { id, text, channel })
}
