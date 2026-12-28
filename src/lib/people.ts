const COLOURS = ['#a3403f', '#96632b', '#6b559e', '#4a7d43', '#b0602f', '#54708c', '#8d4a77']

/** The same person has the same colour on the map and in the lists. */
export function colourOf(name: string) {
  const sum = [...name].reduce((n, ch) => (n * 31 + ch.codePointAt(0)!) % 9973, 7)
  return COLOURS[sum % COLOURS.length]
}
export const PLAYER = '#2f8394'
/** Whoever fights the player. */
export const FOE = '#a12f35'
export const DEAD = '#55585c'
export const letterOf = (name: string, lang: string) => [...name.trim()][0]?.toLocaleUpperCase(lang) ?? ''
/** The ring around the token of a companion. */
export const FRIEND_RIM = '#8fce7c'

const HURT = 1 / 3
export const low = (c: { hp: number; max_hp: number }) => c.hp <= c.max_hp * HURT
