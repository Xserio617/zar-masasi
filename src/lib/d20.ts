type V = [number, number, number]
/** Rows of a rotation. */
export type Turn = [V, V, V]
interface Face {
  corners: V[]
  /** Outwards. */
  n: V
  /** Where the top and the right of the number point. */
  up: V
  right: V
  number: number
}

const dot = (a: V, b: V) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const cross = (a: V, b: V): V => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
const unit = (a: V): V => a.map((v) => v / Math.hypot(...a)) as V
const middle = (c: V[]): V => [0, 1, 2].map((i) => (c[0][i] + c[1][i] + c[2][i]) / 3) as V
export const turned = (t: Turn, v: V): V => [dot(t[0], v), dot(t[1], v), dot(t[2], v)]

const G = (1 + Math.sqrt(5)) / 2
const CORNERS = [-1, 1]
  .flatMap((a) => [-G, G].flatMap((b): V[] => [[0, a, b], [a, b, 0], [b, 0, a]]))
  .map(unit)

export const FACES: Face[] = (() => {
  const faces: Omit<Face, 'number'>[] = []
  const near = (a: V, b: V) => dot(a, b) > 0.4 && a !== b
  CORNERS.forEach((a, i) =>
    CORNERS.slice(i + 1).forEach((b, j) =>
      CORNERS.slice(i + j + 2).forEach((c) => {
        if (!near(a, b) || !near(b, c) || !near(a, c)) return
        const m = middle([a, b, c])
        const n = unit(m)
        const up = unit([a[0] - m[0], a[1] - m[1], a[2] - m[2]])
        faces.push({ corners: [a, b, c], n, up, right: cross(up, n) })
      }),
    ),
  )
  // Opposite sides add up to 21, and neighbours are far apart.
  const order = [20, 8, 14, 2, 17, 5, 11, 15, 9, 18]
  const numbers = new Map<Omit<Face, 'number'>, number>()
  for (const f of faces) {
    if (numbers.has(f)) continue
    const number = order[numbers.size / 2]
    numbers.set(f, number)
    numbers.set(faces.find((o) => dot(o.n, f.n) < -0.999)!, 21 - number)
  }
  return faces.map((f) => ({ ...f, number: numbers.get(f)! }))
})()

/** The number that looks at the player. */
export const front = (t: Turn) => FACES.reduce((a, b) => (dot(t[2], b.n) > dot(t[2], a.n) ? b : a)).number

/** At rest with this number in front and upright. */
export function landed(number: number): Turn {
  const f = FACES.find((f) => f.number === number)!
  return [f.right, f.up, f.n]
}

function spin([x, y, z]: V, angle: number, t: Turn): Turn {
  const [c, s] = [Math.cos(angle), Math.sin(angle)]
  const k = 1 - c
  const r: Turn = [
    [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
    [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
    [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
  ]
  return r.map((row) => [0, 1, 2].map((i) => row[0] * t[0][i] + row[1] * t[1][i] + row[2] * t[2][i])) as Turn
}

/** On its way to the number, from 0 to 1. */
export const tumble = (number: number, part: number): Turn =>
  part >= 1 ? landed(number) : spin(unit([0.75, -0.6, 0.3]), 19 * (1 - part) ** 2.2, landed(number))
/** Held in the hand before the throw. */
export const held = (seconds: number): Turn =>
  spin([0, 1, 0], 0.32 * Math.sin(seconds * 1.3), spin([1, 0, 0], 0.22 * Math.sin(seconds * 0.9), landed(20)))

const mix = (a: V, b: V, part: number) => `rgb(${a.map((v, i) => Math.round(v + (b[i] - v) * part)).join(' ')})`
export const BRASS: [V, V] = [[104, 66, 26], [255, 226, 150]]
export const WINE: [V, V] = [[78, 22, 34], [226, 138, 120]]
const LIGHT = unit([-0.45, 0.65, 0.75])

/** Paints the die in the middle of x and y. */
export function paintDie(c: CanvasRenderingContext2D, t: Turn, x: number, y: number, r: number, [dark, lit]: [V, V]) {
  c.save()
  c.translate(x, y)
  c.lineJoin = 'round'
  c.textAlign = 'center'
  c.textBaseline = 'middle'
  for (const f of FACES) {
    const n = turned(t, f.n)
    if (n[2] <= 0) continue
    c.beginPath()
    for (const corner of f.corners) {
      const [px, py] = turned(t, corner)
      c.lineTo(px * r, -py * r)
    }
    c.closePath()
    c.fillStyle = mix(dark, lit, Math.max(0, dot(n, LIGHT)) ** 1.3)
    c.fill()
    c.strokeStyle = '#15111a'
    c.lineWidth = r * 0.028
    c.stroke()
    const at = turned(t, middle(f.corners))
    const [right, up] = [turned(t, f.right), turned(t, f.up)]
    c.save()
    c.transform(right[0], -right[1], -up[0], up[1], at[0] * r, -at[1] * r)
    c.fillStyle = '#15111a'
    c.font = `800 ${r * 0.36}px Alegreya, serif`
    c.fillText(f.number === 6 || f.number === 9 ? `${f.number}.` : `${f.number}`, 0, r * 0.03)
    c.restore()
  }
  c.restore()
}
