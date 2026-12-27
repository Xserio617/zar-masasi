import type { GameEvent } from './api'

/** What a stretch of the story is, told by the signs around it. */
export type Kind = 'plain' | 'speech' | 'act' | 'faint' | 'place' | 'blow'
export interface Part {
  kind: Kind
  text: string
}

const SIGNS: Record<string, Kind> = {
  '**': 'blow',
  '*': 'act',
  '(': 'faint',
  '[': 'place',
  '"': 'speech',
  '“': 'speech',
  '«': 'speech',
}
const CLOSED = /(\*\*)([^*]+)\*\*|(\*)([^*]+)\*|(\()[^()]*\)|(\[)([^[\]]*)\]|(")[^"]*"|(“)[^”]*”|(«)[^»]*»/g
const OPEN = /\*\*|[*(["“«]/

/** Whether something went wrong, hurt or came to light. The DM is asked by the same rule. */
const isBlow = (e: GameEvent) =>
  e.type === 'check' ? !e.result.success : ['damage', 'death_save', 'secret_revealed'].includes(e.type)

/**
 * Splits a paragraph by its marks. The marks for a new place and for a blow
 * count only in a turn where that happened. While the text is still arriving
 * the last mark may be open.
 */
export function marks(text: string, events: GameEvent[], live = false): Part[] {
  const parts: Part[] = []
  const add = (kind: Kind, text: string) => {
    if (kind === 'place' && !events.some((e) => e.type === 'scene_changed')) kind = 'plain'
    if (kind === 'blow' && !events.some(isBlow)) kind = 'plain'
    text = text.replaceAll('*', '')
    const last = parts.at(-1)
    if (kind === 'plain' && last?.kind === 'plain') last.text += text
    else if (text) parts.push({ kind, text })
  }
  let at = 0
  for (const m of text.matchAll(CLOSED)) {
    add('plain', text.slice(at, m.index))
    const [sign, inner] = m.slice(1).filter((s) => s !== undefined)
    add(SIGNS[sign], inner ?? m[0])
    at = m.index + m[0].length
  }
  const rest = text.slice(at)
  const open = live ? OPEN.exec(rest) : null
  if (!open) add('plain', rest)
  else {
    const kind = SIGNS[open[0]]
    add('plain', rest.slice(0, open.index))
    add(kind, rest.slice(open.index + (kind === 'speech' || kind === 'faint' ? 0 : open[0].length)))
  }
  return parts
}

export interface Passage {
  /** Whoever speaks in it. */
  speaker?: string
  text: string
}
const NAMED = /^([^\s"“«*()[\]:.,][^\n"“«*()[\]:.,]{0,39}):[^\S\n]*(?=(["“«*(])|$)/
const fold = (text: string) => text.replace(/[ıİI]/g, 'i').toLowerCase()

const QUOTE = /"[^"]*"|“[^”]*”|«[^»]*»/g
const SAID = /[.,!?…]["”»]$/
/** The player's own words, told back. */
const YOURS = /(diyor|soruyor|söylüyor|fısıldıyor|mırıldanıyor|bağırıyor|sesleniyor)sun|(^|[^\p{L}])you (say|ask|tell|whisper|mutter|shout|call|reply|answer)/iu

/**
 * Finds the speaker of words that stand inside the telling: the one known person
 * who does something there. What stands before that person's sentence stays apart.
 */
function overheard(text: string, names: string[]): Passage[] {
  const said = [...text.matchAll(QUOTE)].find((m) => SAID.test(m[0]))
  // Same length, so that positions stay the same.
  const outside = text.replace(QUOTE, (q) => ' '.repeat(q.length))
  if (!said || YOURS.test(outside)) return [{ text }]
  const found = [...new Set(names)].flatMap((name) => {
    const ways = [name, name.split(' ')[0]].map((n) => n.replace(/[^\p{L}\p{N} ]/gu, '\\$&')).join('|')
    // With an ending after an apostrophe somebody else is acting.
    const m = new RegExp(`(?<![\\p{L}])(?:${ways})(?![\\p{L}'’])`, 'u').exec(outside)
    return m ? [{ name, at: m.index }] : []
  })
  if (found.length !== 1) return [{ text }]
  const before = text.slice(0, Math.min(found[0].at, said.index))
  const start = Math.max(0, ...[...before.matchAll(/[.!?…]["”»*)\]]*\s+/g)].map((m) => m.index + m[0].length))
  const own = { speaker: found[0].name, text: text.slice(start) }
  return start ? [{ text: text.slice(0, start).trimEnd() }, own] : [own]
}

/**
 * Splits a telling into paragraphs and finds out who speaks. The DM puts the
 * name in front, as in a play. Without a known name only a short one counts,
 * otherwise a sign that is read out would speak.
 */
export function passages(text: string, names: string[], live = false): Passage[] {
  const known = new Set(names.flatMap((n) => [fold(n), ...fold(n).split(' ')]))
  const lines = text
    .split(/\n\s*\n|\n(?=[^\n":]{1,40}:[^\S\n]*["“«*(])/)
    // Now and then the name comes after another sentence in the same line.
    .flatMap((s) => {
      const m = /[.!?…]["”»*)]?[^\S\n]+(?=([^\n"“«*()[\]:.,!?…]{1,40}):[^\S\n]*["“«*(])/.exec(s)
      return m && known.has(fold(m[1])) ? [s.slice(0, m.index + m[0].length).trimEnd(), s.slice(m.index + m[0].length)] : [s]
    })
    .filter((s) => s.trim())
  const found = lines.flatMap((line, i): Passage[] => {
    const m = NAMED.exec(line.trim())
    if (!m || (!m[2] && !(live && i === lines.length - 1))) return overheard(line, names)
    const said = fold(m[1].trim())
    const name = names.find((n) => fold(n) === said) ?? names.find((n) => fold(n).split(' ').includes(said))
    if (!name && (!m[2] || said.split(/\s+/).length > 2)) return [{ text: line }]
    return [{ speaker: name ?? m[1].trim(), text: line.trim().slice(m[0].length) }]
  })
  // Whoever goes on after a gesture is not named again.
  return found.reduce<Passage[]>((all, p) => {
    const last = all.at(-1)
    const goesOn = !p.speaker && /^\s*\*[^*]/.test(p.text) && p.text.match(QUOTE)?.some((q) => SAID.test(q))
    if (last?.speaker && goesOn) last.text += `\n\n${p.text.trim()}`
    else all.push(p)
    return all
  }, [])
}
