// The pen every picture of the bag is drawn with: flat colour, a shadow at the lower right with some hatching, a lit
// edge at the upper left, and an ink line that is never quite straight. Used by draw.html.
const INK = '#1a1218'
let ids = 0
const id = () => `i${++ids}`

const hex = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16))
const mix = (a, b, k) => {
  const [x, y] = [hex(a), hex(b)]
  return `#${x.map((v, i) => Math.round(v + (y[i] - v) * k).toString(16).padStart(2, '0')).join('')}`
}
const dark = (c, k = 0.5) => mix(c, '#1c1030', k)
const lit = (c, k = 0.5) => mix(c, '#fff4cf', k)

// Outlines ----------------------------------------------------------------
const oval = (x, y, rx, ry = rx) => `M${x - rx} ${y}a${rx} ${ry} 0 1 0 ${2 * rx} 0a${rx} ${ry} 0 1 0 ${-2 * rx} 0Z`
const rect = (x, y, w, h, r = 0) =>
  `M${x + r} ${y}h${w - 2 * r}q${r} 0 ${r} ${r}v${h - 2 * r}q0 ${r} ${-r} ${r}h${2 * r - w}q${-r} 0 ${-r} ${-r}v${2 * r - h}q0 ${-r} ${r} ${-r}Z`
const poly = (...p) => `M${p.map(([x, y]) => `${x} ${y}`).join('L')}Z`
/** A smooth closed line through points. */
function blob(...p) {
  const n = p.length
  const at = (i) => p[(i + n) % n]
  let d = `M${p[0].join(' ')}`
  for (let i = 0; i < n; i++) {
    const [a, b, c, e] = [at(i - 1), at(i), at(i + 1), at(i + 2)]
    d += `C${b[0] + (c[0] - a[0]) / 6} ${b[1] + (c[1] - a[1]) / 6} ${c[0] - (e[0] - b[0]) / 6} ${c[1] - (e[1] - b[1]) / 6} ${c.join(' ')}`
  }
  return `${d}Z`
}
/** Two circles and all between them: an arm, a leg, a finger. */
function limb(x, y, r, X, Y, R) {
  const a = Math.atan2(Y - y, X - x)
  const o = Math.acos((r - R) / Math.hypot(X - x, Y - y))
  const p = (cx, cy, q, t) => `${cx + q * Math.cos(t)} ${cy + q * Math.sin(t)}`
  return `M${p(x, y, r, a + o)}A${r} ${r} 0 1 1 ${p(x, y, r, a - o)}L${p(X, Y, R, a - o)}A${R} ${R} 0 0 1 ${p(X, Y, R, a + o)}Z`
}

// Paint -------------------------------------------------------------------
const ALL = 'x="-400" y="-400" width="1100" height="1100"'
/** A painted shape. `inside` is drawn on it and cut off at its edge. */
function shape(d, colour, { shade = 9, edge = 3.5, line = 4.5, inside = '', depth = 0.42, light = 0.45, hatch = 0.28 } = {}) {
  const [cut, low, lower, high] = [id(), id(), id(), id()]
  const mask = (name, dx, dy) =>
    `<mask id="${name}" maskUnits="userSpaceOnUse" ${ALL}><rect ${ALL} fill="#fff"/><path d="${d}" transform="translate(${dx} ${dy})"/></mask>`
  return `<g><clipPath id="${cut}"><path d="${d}"/></clipPath>
    ${mask(low, -shade, -shade)}${mask(lower, -shade * 2.1, -shade * 1.7)}${mask(high, edge, edge)}
    <path d="${d}" fill="${colour}"/><g clip-path="url(#${cut})">${inside}
    <rect ${ALL} fill="${dark(colour, 0.62)}" opacity="${depth}" mask="url(#${low})"/>
    <rect ${ALL} fill="url(#hatch)" opacity="${hatch}" mask="url(#${lower})"/>
    <rect ${ALL} fill="${lit(colour, 0.75)}" opacity="${light}" mask="url(#${high})"/></g>
    <path d="${d}" fill="none" stroke="${INK}" stroke-width="${line}"/></g>`
}
/** A painted line with ink on both sides: rope, cord, chain, wire. */
const cord = (d, colour, w = 8, line = 4) =>
  `<path d="${d}" fill="none" stroke="${INK}" stroke-width="${w + 2 * line}"/><path d="${d}" fill="none" stroke="${colour}" stroke-width="${w}"/>
   <path d="${d}" fill="none" stroke="${lit(colour, 0.6)}" stroke-width="${w * 0.28}" transform="translate(${-w * 0.2} ${-w * 0.2})" opacity=".8"/>`
/** Bare ink, for folds and seams. */
const ink = (d, w = 3, colour = INK, opacity = 0.85) =>
  `<path d="${d}" fill="none" stroke="${colour}" stroke-width="${w}" opacity="${opacity}"/>`
const flat = (d, colour, opacity = 1) => `<path d="${d}" fill="${colour}" opacity="${opacity}"/>`
const move = (art, { x = 0, y = 0, turn = 0, size = 1, flip = 1 } = {}) =>
  `<g transform="translate(${x} ${y}) rotate(${turn}) scale(${size * flip} ${size})">${art}</g>`
const times = (n, f) => Array.from({ length: n }, (_, i) => f(i)).join('')

const DEFS = `<defs>
  <pattern id="hatch" width="6.5" height="6.5" patternUnits="userSpaceOnUse" patternTransform="rotate(48)"><rect width="2.1" height="6.5" fill="${INK}"/></pattern>
  <filter id="hand" x="-15%" y="-15%" width="130%" height="130%" color-interpolation-filters="sRGB">
    <feTurbulence type="fractalNoise" baseFrequency=".028" numOctaves="2" seed="4" result="wave"/>
    <feDisplacementMap in="SourceGraphic" in2="wave" scale="5" xChannelSelector="R" yChannelSelector="G" result="drawn"/>
    <feTurbulence type="fractalNoise" baseFrequency=".035 .06" numOctaves="4" seed="9"/>
    <feColorMatrix values="0 0 0 0 .5  0 0 0 0 .5  0 0 0 0 .5  1.5 0 0 0 -.52" result="blotch"/>
    <feComposite in="blotch" in2="drawn" operator="in" result="stain"/>
    <feBlend in="stain" in2="drawn" mode="soft-light" result="painted"/>
    <feMorphology in="drawn" operator="dilate" radius="1.6" result="fat"/>
    <feColorMatrix in="fat" values="0 0 0 0 .1  0 0 0 0 .07  0 0 0 0 .095  0 0 0 1 0" result="rim"/>
    <feMerge><feMergeNode in="rim"/><feMergeNode in="painted"/></feMerge>
  </filter></defs>`
const sheetOf = (pictures, w, h) =>
  Object.entries(pictures)
    .map(([, art]) => `<svg width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><g filter="url(#hand)" stroke-linejoin="round" stroke-linecap="round">${art}</g></svg>`)
    .join('')
