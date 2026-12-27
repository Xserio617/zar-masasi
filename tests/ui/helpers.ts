import type { Channel } from '@tauri-apps/api/core'
import { mockIPC } from '@tauri-apps/api/mocks'
import type { LiveMessage, MapView, PlayerView, SavedTurn } from '../../src/lib/api'

export type Args = Record<string, any>
export type Handlers = Record<string, (args: Args) => unknown>

/** Answers commands and returns the list of calls made. */
export function backend(handlers: Handlers) {
  const calls: { cmd: string; args: Args }[] = []
  mockIPC((cmd, args) => {
    calls.push({ cmd, args: args as Args })
    const handler = handlers[cmd]
    if (!handler) throw { code: `no handler for ${cmd}` }
    return handler(args as Args)
  })
  return { calls, count: (cmd: string) => calls.filter((c) => c.cmd === cmd).length }
}

export const fail = (code: string) => Promise.reject({ code })
export const send = (args: Args, message: LiveMessage) => (args.channel as Channel<LiveMessage>).onmessage(message)

export const map: MapView = {
  name: 'Avlu',
  width: 3,
  height: 2,
  cells: [
    { ground: 'grass', object: null },
    { ground: 'grass', object: 'chest' },
    null,
    { ground: 'parquet', object: null },
    { ground: 'parquet', object: null },
    null,
  ],
  player: { x: 0, y: 0 },
  people: [{ name: 'Reis', x: 1, y: 1, alive: true }],
}

export const view = (change: Partial<PlayerView> = {}): PlayerView => ({
  character: {
    name: 'Işıl',
    about: { gender: 'woman', age: 34, personality: 'Alaycı', past: 'Kardeşi kayıp' },
    species: 'Human',
    class: 'Fighter',
    level: 1,
    abilities: { str: 17, dex: 13, con: 15, int: 8, wis: 12, cha: 10 },
    skills: ['athletics', 'perception'],
    hp: 12,
    max_hp: 12,
    ac: 16,
    life: 'awake',
    items: [
      { kind: 'javelin', count: 8 },
      { kind: 'greatsword', count: 1 },
      { kind: 'gold', count: 4 },
    ],
    story_items: [{ name: 'Paslı Anahtar', note: 'Üstünde tilki var', icon: 'key' }],
  },
  scene: { title: 'Fener Yokuşu', description: 'Rüzgârlı' },
  npcs: [{ name: 'Rıza', place: 'Liman', attitude: 'Borçlu', note: 'Topallıyor', alive: false }],
  revealed: ['Sandık sahte'],
  facts: [
    { id: 1, turn: 5, kind: 'promise', text: "Rıza'ya söz verdin", open: true },
    { id: 2, turn: 7, kind: 'quest', text: 'Fener yandı', open: false },
  ],
  chapters: [{ last_turn: 30, text: 'Limana vardın.' }],
  map,
  usage: { input_tokens: 41200, output_tokens: 5130, cached_tokens: 30000 },
  ...change,
})

export const turn = (change: Partial<SavedTurn> = {}): SavedTurn => ({
  no: 1,
  player: 'Bakıyorum',
  narration: 'Sis var.',
  events: [],
  usage: { input_tokens: 12000, output_tokens: 400, cached_tokens: 9000 },
  ...change,
})
