// How a fight is told: one event after the other, each changing what the table shows.
import type { FightEvent, FightView, Lang, PlayerView } from './api'
import { label, t } from './i18n'
import { PACE } from './motion'

/** The table after an event, before the engine's own view takes over. */
export function after(view: PlayerView, e: FightEvent): PlayerView {
  const { character, fight } = view
  if (!fight) return view
  const ours = (name: string) => fight.team.some((f) => f.name === name)
  const within = (hp: number, max: number) => Math.max(0, Math.min(max, hp))
  /** Changes the hit points of somebody of the team. The hero has them in two places. */
  const friend = (name: string, by: number) => ({
    ...view,
    character: name === character.name ? { ...character, hp: within(character.hp + by, character.max_hp) } : character,
    fight: { ...fight, team: fight.team.map((f) => (f.name === name ? { ...f, hp: within(f.hp + by, f.max_hp) } : f)) },
  })
  const foe = (name: string, change: Partial<FightView['foes'][number]>) => ({
    ...view,
    fight: { ...fight, foes: fight.foes.map((f) => (f.name === name ? { ...f, ...change } : f)) },
  })
  if (e.type === 'attack' || e.type === 'graze') {
    if (!ours(e.target)) return foe(e.target, { health: e.left })
    return friend(e.target, -(e.type === 'attack' ? e.strike.total : e.total))
  }
  if (e.type === 'healed') return friend(e.name, e.total)
  if (e.type === 'did' && e.what === 'relentless') return friend(e.name, 1)
  if ((e.type === 'down' || e.type === 'fled') && !ours(e.name)) return foe(e.name, { fate: e.type })
  if (e.type === 'round') return { ...view, fight: { ...fight, round: e.round } }
  if (e.type === 'initiative') return { ...view, fight: { ...fight, round: 1, order: e.order } }
  return view
}

/** How long an event stays before the next one, in milliseconds. */
export function lasts(e: FightEvent) {
  if (e.type === 'moved') return e.path.length * PACE + 150
  if (e.type === 'attack' || e.type === 'escape') return THROW + 950
  return e.type === 'initiative' || e.type === 'down' ? 1000 : 550
}
/** How long the die rolls. */
export const THROW = 850

const signed = (n: number) => `${n < 0 ? '−' : '+'} ${Math.abs(n)}`

export const nameOf = (lang: Lang, thing: string) => {
  const name = label(lang, 'with', thing)
  return name === thing ? label(lang, 'tile', thing) : name
}

/** An event as a line of the log, and the numbers behind it. */
export function line(lang: Lang, e: FightEvent): { text: string; numbers?: string } | undefined {
  switch (e.type) {
    case 'initiative':
      return { text: t(lang, 'log.initiative', { order: e.order.map(([name, n]) => `${name} ${n}`).join(', ') }) }
    case 'attack': {
      const { strike: s, name, target } = e
      const text = t(lang, s.crit ? 'log.crit' : s.hit ? 'log.hit' : s.total ? 'log.half' : 'log.miss', { name, target, total: s.total })
      const sum = `${s.rolls.join(' | ')} ${signed(s.modifier)} = ${s.sum}`
      const thing = { with: nameOf(lang, e.with), target, against: s.against }
      const roll = !s.rolls.length ? t(lang, 'log.sure', thing) : s.dodge ? t(lang, 'log.save', { ...thing, sum }) : t(lang, 'log.roll', { ...thing, roll: sum })
      return { text, numbers: e.reaction ? `${roll} (${t(lang, 'log.reaction')})` : roll }
    }
    case 'graze':
      return { text: t(lang, 'log.graze', { name: e.name, target: e.target, total: e.total }) }
    case 'healed':
      return { text: t(lang, e.by ? 'log.healed_by' : 'log.healed', { name: e.name, total: e.total, by: e.by ?? '' }), numbers: e.rolls.join(' + ') }
    case 'softened':
      return { text: t(lang, `log.soft_${e.what}`, { name: e.name, total: e.total }) }
    case 'death_save':
      return { text: t(lang, 'log.death_save', { name: e.name, roll: e.roll }) }
    case 'did':
      return { text: t(lang, `log.${e.what}`, { name: e.name }) }
    case 'escape':
      return {
        text: t(lang, 'log.escape', {
          roll: `${e.roll} ${signed(e.modifier)}`,
          total: e.total,
          dc: e.dc,
          result: t(lang, e.success ? 'roll.success' : 'roll.failure'),
        }),
      }
    case 'prone':
    case 'down':
    case 'fled':
      return { text: t(lang, `log.${e.type}`, { name: e.name }) }
  }
}
