// Every item of the bag on a field of 256, and what the hero wears on one of 288 by 384.
const STEEL = '#b9c4cb', IRON = '#7d8893', BRASS = '#d9a441', GOLD = '#f0bd3c', RED = '#b23a3c', LEATHER = '#a5652f', HIDE = '#7a4526'
const WOOD = '#a06a38', PALE = '#cf9d5c', CREAM = '#efe0b8', LINEN = '#d8c69a', GREEN = '#4f8a4d', BLUE = '#3f6f9c', VIOLET = '#6b4a96', BONE = '#ece2c6'
const GREY = '#a9adb0'

// Weapons, upright, with the hand at the origin ---------------------------
function blade(from, to, w, { colour = STEEL, tip = 26, waist = 0, fuller = true } = {}) {
  const d = `M${-w} ${from}Q${-w + waist} ${(from + to) / 2} ${-w} ${to + tip}L0 ${to}L${w} ${to + tip}Q${w - waist} ${(from + to) / 2} ${w} ${from}Z`
  return shape(d, colour, {
    shade: 0.1, edge: 2, hatch: 0,
    inside: flat(`M0 ${from}V${to}L${w + 9} ${to + tip}V${from}Z`, dark(colour, 0.36)) + (fuller ? ink(`M0 ${from}V${to + tip + 14}`, 2.6, dark(colour, 0.7)) : '') +
      ink(`M${-w * 0.55} ${from - 8}V${to + tip + 8}`, 2.4, '#ffffff', 0.75),
  })
}
const grip = (from, to, w, colour) =>
  shape(rect(-w, from, 2 * w, to - from, 3), colour, { shade: 4, inside: times(9, (i) => ink(`M${-w - 2} ${from + 4 + i * 9}l${2 * w + 4} -6`, 2.4, dark(colour, 0.75), 0.8)) })
const guard = (y, w, h, colour) =>
  shape(`M${-w} ${y - h * 0.2}Q${-w * 0.5} ${y - h * 0.7} 0 ${y - h * 0.55}T${w} ${y - h * 0.2}Q${w + 7} ${y + h * 0.5} ${w - 3} ${y + h * 0.9}Q${w * 0.5} ${y + h * 0.35} 0 ${y + h * 0.6}T${-w + 3} ${y + h * 0.9}Q${-w - 7} ${y + h * 0.5} ${-w} ${y - h * 0.2}Z`, colour, { shade: 5 })
const greatsword = () => blade(-34, -218, 14, { tip: 34 }) + grip(-26, 38, 6.5, RED) + guard(-32, 44, 13, BRASS) + shape(oval(0, 46, 11), BRASS, { shade: 5, inside: flat(oval(0, 46, 4), RED) })
const shortsword = () => blade(-22, -150, 13, { tip: 28, waist: 3 }) + grip(-16, 24, 6.5, HIDE) + guard(-20, 32, 13, BRASS) + shape(oval(0, 31, 10), BRASS, { shade: 5 })
const dagger = (wrap = HIDE, trim = IRON) => blade(-16, -106, 11, { tip: 40 }) + grip(-12, 26, 6.5, wrap) + guard(-14, 24, 12, trim) + shape(oval(0, 32, 8.5), trim, { shade: 4 })
const shaft = (from, to, w, colour = WOOD) => shape(rect(-w, from, 2 * w, to - from, w * 0.8), colour, { shade: w * 0.8, inside: ink(`M${-w * 0.2} ${from + 14}V${to - 20}`, 2, dark(colour, 0.6), 0.6) })
const wraps = (from, n, w, colour) => times(n, (i) => shape(rect(-w - 2, from + i * 8, 2 * w + 4, 8, 3), colour, { shade: 2, line: 2.6 }))
const flail = () => {
  const spikes = times(8, (i) => shape(poly([-8, -20], [0, -42], [8, -20]), STEEL, { shade: 3, line: 3.5 }).replace('<g>', `<g transform="translate(62 -58) rotate(${i * 45 + 20})">`))
  return shaft(-124, 40, 7) + wraps(0, 4, 7, HIDE) + shape(rect(-10, -132, 20, 18, 4), IRON, { shade: 4 }) +
    cord('M0 -132C8 -160 50 -152 56 -118', IRON, 5, 3) + times(5, (i) => shape(oval(...[[5, -143], [21, -150], [37, -145], [49, -131], [56, -114]][i], 7, 6), STEEL, { shade: 3, line: 3 })) +
    spikes + shape(oval(62, -58, 25), IRON, { shade: 9 })
}
const javelin = () => shaft(-150, 96, 5.5, PALE) + wraps(-14, 4, 5.5, HIDE) + shape(`M0 -214Q17 -178 6 -146H-6Q-17 -178 0 -214Z`, STEEL, { shade: 5, inside: ink('M0 -208V-150', 2.4) }) +
  shape('M-5 96l-13 20 0 22 13 -14Z', RED, { shade: 3 }) + shape('M5 96l13 20 0 22 -13 -14Z', RED, { shade: 3 })
const staff = () => shape('M-8 126Q-3 40 -8 -40T-7 -128Q-6 -146 0 -148T9 -128Q3 -60 7 -20T7 126Q0 132 -8 126Z', WOOD, { shade: 6, inside: ink('M-1 -120Q3 -40 -2 20T1 110', 2.2, dark(WOOD, 0.7), 0.6) }) +
  shape('M0 -140C-38 -146 -34 -204 4 -202C36 -200 36 -158 8 -160C-4 -162 -4 -178 8 -178C2 -190 -16 -184 -15 -170C-14 -152 14 -146 22 -152C16 -140 8 -138 0 -140Z', WOOD, { shade: 6 }) + wraps(-16, 5, 8, LINEN)
const mace = () => shaft(-108, 40, 7) + wraps(-4, 5, 7, RED) + [-1, 1].map((s) => shape(`M0 -166L${s * 34} -154L${s * 40} -130L${s * 28} -106L0 -100Z`, STEEL, { shade: 6 })).join('') +
  shape('M-11 -172Q0 -180 11 -172V-98H-11Z', STEEL, { shade: 7 }) + shape(oval(0, -176, 9), BRASS, { shade: 4 }) + shape(rect(-12, -102, 24, 10, 3), BRASS, { shade: 3 })
const bow = () => ink('M-34 -124V124', 3.2, CREAM, 1) +
  shape('M-36 -128Q-22 -118 -14 -96Q26 -56 16 0Q26 56 -14 96Q-22 118 -36 128Q-32 106 -24 88Q8 48 2 0Q8 -48 -24 -88Q-32 -106 -36 -128Z', WOOD, { shade: 5 }) + move(wraps(-20, 5, 8, RED), { x: 9 })
const axe = (two) => {
  const bit = (s) => shape(`M${s * 6} -150Q${s * 34} -152 ${s * 58} -184Q${s * 78} -132 ${s * 58} -78Q${s * 34} -110 ${s * 6} -112Z`, STEEL, { shade: 6, inside: flat(`M${s * 46} -190Q${s * 62} -132 ${s * 46} -72L${s * 90} -72V-190Z`, lit(STEEL, 0.55)) + ink(`M${s * 46} -168Q${s * 60} -132 ${s * 46} -92`, 2.4, dark(STEEL, 0.7)) })
  return shaft(-172, 60, 7) + wraps(two ? -16 : 6, two ? 8 : 5, 7, two ? RED : HIDE) + bit(1) + (two ? bit(-1) : shape('M-6 -146L-26 -138V-124L-6 -116Z', IRON, { shade: 4 })) +
    shape(rect(-12, -156, 24, 50, 5), IRON, { shade: 5 }) + shape(oval(0, 62, 9), two ? BRASS : HIDE, { shade: 4 })
}
const spear = () => shaft(-140, 126, 6, PALE) + shape('M0 -224Q30 -180 10 -140H-10Q-30 -180 0 -224Z', STEEL, { shade: 7, inside: ink('M0 -216V-144', 2.6) }) + wraps(-142, 4, 7, RED) + wraps(-14, 5, 6, HIDE)
const sickle = () => shape('M-9 -52C-60 -78 -64 -164 6 -186C64 -200 98 -160 92 -118C78 -150 46 -164 16 -152C-22 -138 -20 -92 9 -62Z', STEEL, { shade: 7, inside: ink('M-20 -92Q-34 -148 14 -166Q58 -178 84 -138', 2.6, dark(STEEL, 0.7)) }) + grip(-58, 32, 8, WOOD) + shape(rect(-12, -64, 24, 12, 4), BRASS, { shade: 3 }) + shape(oval(0, 36, 10), HIDE, { shade: 4 })
const longsword = () => blade(-28, -196, 11, { tip: 30 }) + grip(-22, 32, 6, BLUE) + shape('M-46 -34H46L52 -26L46 -18H-46L-52 -26Z', IRON, { shade: 4 }) + shape(oval(0, 40, 11), IRON, { shade: 5, inside: flat(oval(0, 40, 4), BLUE) })
const scimitar = () => shape('M-10 -22Q-14 -100 30 -176Q46 -196 70 -204Q58 -140 34 -92Q16 -52 12 -22Z', STEEL, { shade: 7, inside: ink('M0 -30Q0 -100 44 -176', 2.6, dark(STEEL, 0.7)) + ink('M-4 -40Q-4 -104 38 -174', 2.4, '#ffffff', 0.7) }) + grip(-18, 26, 6.5, GREEN) + guard(-20, 28, 13, GOLD) + shape('M-8 24Q0 20 12 26Q20 38 8 42Q-8 42 -8 24Z', GOLD, { shade: 4 })
const longbow = () => ink('M-30 -168V168', 3.2, CREAM, 1) +
  shape('M-33 -174Q-18 -160 -10 -132Q24 -66 14 0Q24 66 -10 132Q-18 160 -33 174Q-28 146 -20 126Q6 60 1 0Q6 -60 -20 -126Q-28 -146 -33 -174Z', '#8a4f2c', { shade: 5 }) + move(wraps(-24, 6, 8, GREEN), { x: 8 }) + shape(rect(-30, -150, 16, 9, 3), GOLD, { shade: 2, line: 2.6 }) + shape(rect(-30, 141, 16, 9, 3), GOLD, { shade: 2, line: 2.6 })
const torch = () => shape('M-9 -58L-5 70Q0 76 5 70L9 -58Z', WOOD, { shade: 5 }) + shape('M-15 -88H15L11 -50Q0 -44 -11 -50Z', LINEN, { shade: 6, inside: ink('M-16 -78L14 -66M-14 -64L12 -52', 3) }) +
  shape('M0 -176C10 -152 34 -138 28 -108C25 -90 12 -82 0 -82S-25 -90 -28 -108C-31 -126 -16 -132 -16 -150C-8 -146 -6 -140 -4 -134C2 -146 -2 -160 0 -176Z', '#e8632c', { shade: 0.1, edge: 0.1, hatch: 0,
    inside: flat('M1 -148C6 -130 20 -122 17 -104Q12 -84 0 -84T-17 -104C-17 -116 -8 -120 -6 -130Q-2 -122 0 -124Q3 -134 1 -148Z', '#fbb13f') + flat('M0 -120Q12 -106 8 -94Q4 -84 -2 -86T-9 -98Q-6 -104 0 -120Z', '#fff0ae') })

// Worn on the body, around the middle of the chest at (144, 150) ----------
const TORSO = 'M126 92Q144 104 162 92L186 100Q198 106 200 124L184 134L180 176L184 226H104L108 176L104 134L88 124Q90 106 102 100Z'
const SLEEVES = [limb(102, 114, 19, 84, 156, 15), limb(186, 114, 19, 204, 156, 15)]
const rings = (colour, box) => {
  let out = ''
  for (let y = box[1]; y < box[3]; y += 9) for (let x = box[0] + ((y / 9) % 2) * 6; x < box[2]; x += 12) out += `M${x} ${y}a6 6 0 0 0 12 0`
  return ink(out, 2.2, dark(colour, 0.72), 0.85)
}
const chainMail = () => {
  const m = '#93a0ab', inside = rings(m, [60, 81, 228, 270])
  return SLEEVES.map((d) => shape(d, m, { inside, shade: 7 })).join('') +
    shape('M126 92Q144 106 162 92L186 100Q196 108 194 130L182 142L180 180L190 252Q166 262 144 254Q122 262 98 252L108 180L106 142L94 130Q92 108 102 100Z', m, { inside }) +
    shape('M120 90Q144 112 168 90L172 104Q144 126 116 104Z', BRASS, { shade: 5 })
}
const chainShirt = () => {
  const m = '#aab6bd', inside = rings(m, [60, 81, 228, 240])
  return shape(TORSO, m, { inside }) + shape('M124 90Q144 108 164 90L168 100Q144 120 120 100Z', HIDE, { shade: 4 }) +
    shape(rect(105, 184, 78, 13, 4), HIDE, { shade: 4 }) + shape(rect(134, 180, 20, 20, 4), BRASS, { shade: 4, inside: flat(rect(139, 186, 10, 9), HIDE) })
}
const leather = () => [limb(102, 112, 21, 92, 134, 18), limb(186, 112, 21, 196, 134, 18)].map((d) => shape(d, HIDE, { shade: 7 })).join('') +
  shape(TORSO, LEATHER, { inside: ink('M144 104V226', 3) + ink('M112 118Q120 150 114 220M176 118Q168 150 174 220', 2.4, dark(LEATHER, 0.7), 0.7) }) +
  times(5, (i) => cord(`M134 ${118 + i * 12}L154 ${126 + i * 12}M154 ${118 + i * 12}L134 ${126 + i * 12}`, CREAM, 2.6, 1.4)) +
  shape('M102 206L98 238L120 246L124 210ZM126 210L124 248L144 252L164 248L162 210ZM164 210L168 246L190 238L186 206Z', HIDE, { shade: 6 }) +
  shape(rect(103, 188, 82, 14, 4), dark(HIDE, 0.25), { shade: 4 }) + shape(rect(135, 184, 18, 21, 4), BRASS, { shade: 4, inside: flat(rect(140, 190, 8, 10), HIDE) })
const studded = () => {
  const c = '#4c4650', nail = (x, y) => shape(oval(x, y, 3.6), BRASS, { shade: 1.4, line: 2.2 })
  return [limb(102, 112, 21, 92, 134, 18), limb(186, 112, 21, 196, 134, 18)].map((d) => shape(d, dark(c, 0.2), { shade: 7 })).join('') + shape(TORSO, c, { inside: ink('M144 104V226', 3) }) +
    times(5, (r) => times(6, (i) => nail(113 + i * 12.4 + (r % 2 ? 3 : 0), 118 + r * 15))) + [[92, 118], [98, 132], [196, 118], [190, 132]].map(([x, y]) => nail(x, y)).join('') +
    shape('M104 206L100 240L144 250L188 240L184 206Z', dark(c, 0.15), { shade: 6, inside: ink('M130 206L126 250M158 206L162 250', 3) }) + times(5, (i) => nail(112 + i * 16, 232 + (i % 4 ? 4 : 0))) +
    shape(rect(103, 192, 82, 14, 4), HIDE, { shade: 4 }) + shape(rect(135, 188, 18, 21, 4), BRASS, { shade: 4, inside: flat(rect(140, 194, 8, 10), HIDE) })
}
const robe = () => {
  const c = VIOLET
  return shape('M112 108Q96 110 88 128L66 196Q74 210 96 206L114 152Z', c) + shape('M176 108Q192 110 200 128L222 196Q214 210 192 206L174 152Z', c) +
    shape('M68 190L64 200Q76 216 98 208L101 198Q80 202 68 190Z', GOLD, { shade: 3 }) + shape('M220 190L224 200Q212 216 190 208L187 198Q208 202 220 190Z', GOLD, { shade: 3 }) +
    shape('M124 92Q144 106 164 92L186 104L180 178L206 326Q174 342 144 332Q114 342 82 326L108 178L102 104Z', c, { inside: ink('M118 214L104 326M134 220L130 332M160 220L164 332M172 214L188 322', 3, dark(c, 0.7), 0.7) + flat('M80 312Q114 328 144 319T210 312V345H78Z', GOLD) + ink('M80 311Q114 327 144 318T210 311', 3) }) +
    shape('M124 90L144 178L164 90L174 98L150 206H138L114 98Z', GOLD, { shade: 5 }) + shape(rect(106, 184, 76, 13, 5), RED, { shade: 4 }) + shape('M150 190L158 236L146 240L142 192Z', RED, { shade: 4 })
}
const amuletOn = (y = 0) => cord(`M126 92Q130 ${126 + y} 144 ${136 + y}Q158 ${126 + y} 162 92`, GOLD, 3.4, 2.2)
const gem = (x, y, r, c) => shape(oval(x, y, r * 1.45), GOLD, { shade: 4, line: 3.6 }) + shape(oval(x, y, r), c, { shade: 4, line: 3 }) + flat(oval(x - r * 0.35, y - r * 0.4, r * 0.24), '#ffffff', 0.9)
const sun = (x, y, r) => shape(`M${times(24, (i) => { const [a, q] = [(i / 24) * 2 * Math.PI, i % 2 ? r * 0.62 : r]; return `${i ? 'L' : ''}${x + q * Math.cos(a)} ${y + q * Math.sin(a)}` })}Z`, GOLD, { shade: r * 0.16 }) +
  shape(oval(x, y, r * 0.44), '#fff0b4', { shade: r * 0.12, line: 3.4 })
const shard = (c = '#7fd0d8') => shape('M0 -60L24 -28L18 40L0 64L-18 40L-24 -28Z', c, { shade: 0.1, hatch: 0, inside: flat('M0 -60L-24 -28L-18 40L0 64L-4 -22Z', lit(c, 0.55)) + flat('M24 -28L18 40L0 64L-4 -22Z', dark(c, 0.28)) + ink('M-24 -28L-4 -22L24 -28M-4 -22L0 64', 2.6, lit(c, 0.8)) })
const sprig = () => { const leaf = (x, y, a) => move(shape('M0 8Q-15 -10 0 -44Q15 -10 0 8Z', GREEN, { shade: 5, inside: ink('M0 6V-34', 2.4, lit(GREEN, 0.5)) }), { x, y, turn: a })
  return ink('M0 -58Q4 -20 -2 30M0 -20Q20 -10 34 14M0 -24Q-22 -10 -34 18', 6, dark(GREEN, 0.4), 1) + [[-2, 26, 180], [34, 10, 140], [-34, 14, -140], [16, -14, 84], [-16, -14, -84], [16, 26, 160], [-20, 26, -160]].map((l) => leaf(...l)).join('') +
    [[-8, 4], [10, 0], [2, 16]].map(([x, y]) => shape(oval(x, y, 9), '#f4efd8', { shade: 3, line: 3.4 })).join('') }
const sunLines = (x, y) => flat(oval(x, y, 6), '#fff6d0') + ink(times(8, (i) => `M${x + 8 * Math.cos(i * 0.785)} ${y + 8 * Math.sin(i * 0.785)}l${4 * Math.cos(i * 0.785)} ${4 * Math.sin(i * 0.785)}`), 2.4, dark(GOLD, 0.6))
const mask = () => shape('M112 44Q144 28 176 44Q180 66 168 78Q154 86 144 72Q134 86 120 78Q108 66 112 44Z', RED, { shade: 6, inside: flat('M110 40L144 30V74Q134 88 118 78Z', lit(RED, 0.18)) }) +
  shape('M118 54Q128 46 138 58Q128 66 118 54Z', INK, { hatch: 0, light: 0, line: 2 }) + shape('M170 54Q160 46 150 58Q160 66 170 54Z', INK, { hatch: 0, light: 0, line: 2 }) + ink('M118 48Q128 40 138 50M170 48Q160 40 150 50', 3, GOLD, 1)
const heater = (c, trim, sign) => shape('M-52 -62Q0 -78 52 -62Q56 20 0 74Q-56 20 -52 -62Z', trim, { shade: 8 }) + shape('M-41 -52Q0 -65 41 -52Q43 14 0 58Q-43 14 -41 -52Z', c, { shade: 9, inside: sign })
const steelShield = () => heater(STEEL, BRASS, flat('M0 -70V70H60V-70Z', dark(STEEL, 0.25))) + shape(oval(0, -10, 16), BRASS, { shade: 6 }) + [[-46, -40], [46, -40], [0, 66], [-38, 16], [38, 16]].map(([x, y]) => shape(oval(x, y, 4), GOLD, { shade: 1.5, line: 2.6 })).join('')
const redShield = () => heater(RED, IRON, flat('M0 -80H60V-10H0ZM0 -10H-60V80H0Z', CREAM)) + shape(oval(0, -10, 13), IRON, { shade: 5 })
const cloak = () => shape('M112 96Q80 130 70 330Q98 350 144 342Q190 350 218 330Q208 130 176 96Z', RED, { shade: 12, inside: ink('M100 150L88 336M122 160L120 342M166 160L168 342M188 150L200 336', 3.4, dark(RED, 0.75), 0.7) })
const clasp = () => shape('M108 98Q124 86 144 104Q164 86 180 98Q186 118 144 124Q102 118 108 98Z', RED, { shade: 6 }) + shape(oval(144, 114, 10), GOLD, { shade: 4 })
const beltOn = () => shape(rect(105, 188, 78, 13, 4), HIDE, { shade: 4 }) + shape(rect(135, 184, 18, 21, 4), BRASS, { shade: 4, inside: flat(rect(140, 190, 8, 10), HIDE) }) + move(pouch(), { x: 116, y: 210, size: 0.24 }) 
const pack = () => shape('M92 92H196Q212 110 208 196H80Q76 110 92 92Z', '#54708a', { shade: 9 }) + shape(limb(88, 86, 14, 200, 86, 14), GREEN, { shade: 6 })
const straps = () => ['M118 92Q106 124 112 172', 'M170 92Q182 124 176 172'].map((d) => cord(d, HIDE, 9, 3)).join('')
const ringOn = () => shape(oval(224, 216, 8), GOLD, { shade: 3, line: 3 }) + shape(oval(224, 208, 5), RED, { shade: 2, line: 2.6 })

/** The grey figure everything is put on: a wooden drawing mannequin without a face. */
const body = () => {
  const g = GREY, part = (d, o) => shape(d, g, { shade: 7, ...o })
  const joint = (x, y, r) => shape(oval(x, y, r), dark(g, 0.3), { shade: 3, line: 3.6 })
  const leg = (s) => { const x = (v) => 144 + s * v
    return part(limb(x(21), 226, 20, x(25), 286, 13)) + part(limb(x(25), 296, 12, x(27), 350, 9)) + joint(x(25), 291, 9) + part(`M${x(18)} 354Q${x(16)} 366 ${x(20)} 368H${x(48)}Q${x(50)} 358 ${x(36)} 350Z`) }
  const arm = (s) => { const x = (v) => 144 + s * v
    return part(limb(x(46), 114, 13, x(63), 160, 10)) + part(limb(x(66), 168, 10, x(78), 208, 7.5)) + joint(x(65), 164, 8) + part(oval(x(81), 218, 10, 12)) + joint(x(45), 112, 11) }
  return leg(-1) + leg(1) + arm(-1) + arm(1) + part(rect(134, 78, 20, 26, 6)) +
    part('M110 100Q144 88 178 100Q188 112 180 140Q174 166 170 180H118Q114 166 108 140Q100 112 110 100Z', { inside: ink('M144 100V178M116 140Q144 154 172 140', 2.4, dark(g, 0.7), 0.55) }) +
    part('M118 184H170Q186 206 182 232Q164 244 144 232Q124 244 106 232Q102 206 118 184Z') + joint(144, 182, 12) +
    part('M144 18Q174 18 172 52Q170 84 144 88Q118 84 116 52Q114 18 144 18Z', { inside: ink('M144 20V88M118 54Q144 62 170 54', 2.2, dark(g, 0.7), 0.5) })
}

// Things -------------------------------------------------------------------
const pouch = () => shape('M-34 -22Q-78 20 -66 60Q-50 86 0 86T66 60Q78 20 34 -22Z', LEATHER, { inside: ink('M-20 -14Q-34 20 -30 40M4 -14Q6 14 0 34M26 -12Q40 18 40 34', 3, dark(LEATHER, 0.7), 0.7) }) +
  shape('M-40 -66Q-20 -52 0 -64T40 -66Q46 -44 30 -24H-30Q-46 -44 -40 -66Z', LEATHER, { shade: 6 }) + cord('M-34 -24Q0 -10 34 -24M20 -18Q36 0 30 24', RED, 6, 3)
const satchel = (c, roll, flap, extra = '') => shape('M84 46Q84 18 128 18T172 46', 'none', { hatch: 0, depth: 0, light: 0, line: 0 }) + cord('M92 58Q92 24 128 24T164 58', HIDE, 9, 4) +
  shape('M52 74Q56 54 80 54H176Q200 54 204 74L212 206Q208 230 128 230T44 206Z', c, { shade: 11 }) + shape(limb(48, 196, 20, 58, 152, 16), dark(c, 0.15)) + shape(limb(208, 196, 20, 198, 152, 16), dark(c, 0.15)) +
  shape(limb(68, 50, 20, 188, 50, 20), roll, { inside: ink('M80 32Q70 50 80 68M176 32Q166 50 176 68', 3) }) + shape(rect(84, 156, 88, 62, 12), lit(c, 0.12), { shade: 8 }) +
  shape('M50 76H206L198 134Q128 166 58 134Z', flap, { shade: 9 }) + [92, 164].map((x) => cord(`M${x} 76V168`, HIDE, 9, 3) + shape(rect(x - 10, 142, 20, 18, 4), BRASS, { shade: 4, inside: flat(rect(x - 4, 147, 8, 8), HIDE) })).join('') + extra
const tome = (c, sign) => shape('M58 48L186 30Q198 30 200 44L212 196Q212 206 200 208L74 230Q56 230 54 212Z', dark(c, 0.3), { shade: 6 }) + shape('M70 208L206 186L209 200L76 222Q64 222 70 208Z', CREAM, { shade: 4, inside: ink('M70 214L208 192M72 219L208 197', 2, dark(CREAM, 0.5), 0.8) }) +
  shape('M58 46L186 28L204 184L72 206Q60 208 58 216Q50 210 50 200L46 62Q46 48 58 46Z', c, { shade: 10, inside: ink('M66 46L80 204', 4, dark(c, 0.7), 0.8) }) +
  ['M160 32L186 28L189 54Z', 'M178 188L204 184L200 158Z'].map((d) => shape(d, GOLD, { shade: 4 })).join('') + move(sign, { x: 134, y: 116, turn: -8 })
const roll = (x, y, w, c = CREAM) => shape(rect(x - w, y - 11, 2 * w, 22, 11), c, { shade: 5 }) + shape(oval(x - w + 6, y, 6, 11), dark(c, 0.3), { shade: 2, line: 3 }) + shape(oval(x + w - 6, y, 6, 11), dark(c, 0.3), { shade: 2, line: 3 })
const lines = (x, y, n, w) => ink(times(n, (i) => `M${x} ${y + i * 14}q${w / 4} -5 ${w / 2} 0t${w / 2 - (i % 3) * 12} 0`), 3.2, '#5c4230', 0.8)
const coin = (x, y, r = 24, k = 0.42) => shape(`M${x - r} ${y}v9a${r} ${r * k} 0 0 0 ${2 * r} 0v-9Z`, dark(GOLD, 0.25), { shade: 4, line: 3.6 }) + shape(oval(x, y, r, r * k), GOLD, { shade: 3, line: 3.6, inside: ink(oval(x, y, r * 0.66, r * k * 0.62), 2.2, dark(GOLD, 0.6), 0.8) })
const potion = (c) => shape(rect(110, 26, 36, 26, 6), PALE, { shade: 6 }) + shape('M106 50H150V94Q204 122 200 172Q194 228 128 228T56 172Q52 122 106 94Z', '#cfe3dc', { shade: 0.1, hatch: 0, inside: flat('M50 148Q90 134 128 148T206 146V240H50Z', c) + ink('M58 148Q92 135 128 148T200 146', 4, lit(c, 0.6), 1) + [[104, 180, 8], [146, 194, 11], [128, 168, 5]].map(([x, y, r]) => flat(oval(x, y, r), lit(c, 0.55), 0.8)).join('') + flat('M176 100Q214 150 178 222L214 230V100Z', INK, 0.25) + ink('M78 144Q74 172 86 194M114 62V88', 7, '#ffffff', 0.85) }) + shape(rect(98, 46, 60, 14, 6), PALE, { shade: 4 })
const stick = (f, o) => move(f, { x: 128, y: 128, ...o })
/** A drawing of the hero's field, made to fill one of the bag. */
const fit = (art, x, y, size) => `<g transform="translate(128 128) scale(${size}) translate(${-x} ${-y})">${art}</g>`
const splash = (c, k = 1) => `<g filter="url(#glow)" opacity=".9">${flat(oval(128, 128, 92 * k), c, 0.55)}</g>`

const ITEMS = {
  chain_mail: fit(chainMail(), 144, 174, 1.3),
  greatsword: stick(greatsword(), { x: 62, y: 194, turn: 45, size: 1.08 }),
  flail: stick(flail(), { x: 74, y: 200, turn: 12, size: 1.22 }),
  javelin: stick(move(javelin(), { x: -18 }), { x: 118, y: 152, turn: 45, size: 0.84 }) + stick(javelin(), { x: 102, y: 158, turn: 45, size: 0.92 }),
  dungeoneers_pack: satchel('#54708a', GREEN, '#46607a', move(torch(), { x: 222, y: 184, turn: 8, size: 0.5 })),
  gold: [[78, 196], [128, 210], [180, 196], [78, 180], [128, 194], [180, 180], [128, 178], [104, 166], [154, 164], [128, 162], [128, 146], [128, 130]].map(([x, y]) => coin(x, y, 30)).join('') + shape(oval(196, 108, 24), GOLD, { shade: 6, inside: ink(oval(196, 108, 15), 2.6, dark(GOLD, 0.6)) }),
  leather_armor: fit(leather(), 144, 170, 1.38),
  chain_shirt: fit(chainShirt(), 144, 158, 1.5),
  robe: fit(robe(), 144, 212, 0.88),
  shield: stick(steelShield(), { y: 126, size: 1.5 }),
  shortsword: stick(shortsword(), { x: 72, y: 186, turn: 45, size: 1.42 }),
  dagger: stick(dagger(), { x: 82, y: 176, turn: 45, size: 1.7 }),
  shortbow: stick(bow(), { x: 122, y: 134, turn: 38, size: 1.06 }),
  arrows: [-26, 0, 26, -12, 14].map((x, i) => move(shape(rect(-3, -60, 6, 80, 2), PALE, { shade: 2, line: 3 }) + shape('M-3 -72L-15 -58V-30L-3 -40Z', i % 2 ? CREAM : RED, { shade: 3, line: 3.4 }) + shape('M3 -72L15 -58V-30L3 -40Z', i % 2 ? CREAM : RED, { shade: 3, line: 3.4 }), { x: 132 + x * 1.1, y: 98 + (i % 3) * 7, turn: x * 0.5 })).join('') +
    shape('M82 104H178L168 222Q130 242 94 222Z', LEATHER, { shade: 11 }) + shape(rect(76, 94, 108, 22, 8), HIDE, { shade: 5 }) + shape('M90 190H172L170 208H92Z', HIDE, { shade: 4 }),
  quarterstaff: stick(staff(), { x: 106, y: 150, turn: 42, size: 0.92 }),
  mace: stick(mace(), { x: 72, y: 190, turn: 45, size: 1.25 }),
  thieves_tools: shape('M28 108Q34 84 58 86H200Q226 84 228 108L222 196Q218 214 196 212H56Q36 214 34 196Z', LEATHER, { shade: 10 }) + shape('M30 146H226L222 198Q218 214 196 212H56Q36 214 34 198Z', HIDE, { shade: 7, inside: ink('M72 146V212M110 146V212M148 146V212M186 146V212', 3) }) +
    [0, 1, 2, 3, 4].map((i) => move(cord(['M0 40V-34q0 -14 12 -12', 'M0 40V-40l10 8 -10 8', 'M0 40V-46', 'M0 40V-34q-2 -16 -14 -8', 'M0 40V-42l-9 6 9 7'][i], STEEL, 6, 3) + shape(rect(-7, 6, 14, 40, 5), [RED, BLUE, GOLD, GREEN, RED][i], { shade: 4, line: 3.4 }), { x: 52 + i * 38, y: 104 })).join('') + ink('M30 148H226', 5),
  holy_symbol: cord('M76 30Q78 88 128 108Q178 88 180 30', GOLD, 5, 3) + sun(128, 158, 68) + shape(oval(128, 100, 9), GOLD, { shade: 3 }),
  spellbook: tome(VIOLET, sun(0, 0, 36)),
  burglars_pack: satchel('#4b4756', '#35313f', '#3c3848', move(cord('M-20 -10a22 24 0 1 0 40 0a22 24 0 1 0 -40 0M-12 -6a15 17 0 1 0 26 0', PALE, 6, 3), { x: 212, y: 170 })),
  scholars_pack: satchel('#7d5a92', BLUE, '#694a7e', move(roll(0, 0, 34), { x: 206, y: 96, turn: -70 })),
  priests_pack: satchel('#c9b27a', CREAM, '#b59a5e', sun(128, 108, 20)),
  greataxe: stick(axe(true), { x: 80, y: 192, turn: 38, size: 0.98 }),
  handaxe: stick(axe(false), { x: 74, y: 188, turn: 34, size: 1.12 }),
  spear: stick(spear(), { x: 112, y: 152, turn: 45, size: 0.84 }),
  sickle: stick(sickle(), { x: 96, y: 202, turn: 10, size: 1.08 }),
  longsword: stick(longsword(), { x: 66, y: 190, turn: 45, size: 1.18 }),
  scimitar: stick(scimitar(), { x: 76, y: 196, turn: 24, size: 1.08 }),
  longbow: stick(longbow(), { x: 122, y: 134, turn: 42, size: 0.84 }),
  studded_leather: fit(studded(), 144, 170, 1.38),
  explorers_pack: satchel('#6f7d3f', '#b5774a', '#5b6833', move(cord('M0 -30V34M0 -30Q22 -34 26 -18', IRON, 6, 3) + shape(oval(0, 34, 11), IRON, { shade: 3 }), { x: 220, y: 166, turn: 12 })),
  entertainers_pack: satchel('#a8405a', GOLD, '#8a3049', move(mask(), { x: 26, y: 78, size: 0.72 })),
  instrument: move(shape(rect(-10, -146, 20, 116, 4), HIDE, { shade: 4, inside: ink(times(7, (i) => `M-10 ${-128 + i * 14}h20`), 2.4, GOLD) }) + shape('M-13 -146H13L28 -196L6 -202Z', WOOD, { shade: 5 }) + [-160, -176].map((y, i) => shape(oval(-6 + i * 7, y, 6), BONE, { shade: 2, line: 3 }) + shape(oval(27 + i * 6, y, 6), BONE, { shade: 2, line: 3 })).join('') +
    shape('M0 -56C34 -50 70 -10 70 38C70 78 40 96 0 96S-70 78 -70 38C-70 -10 -34 -50 0 -56Z', '#cf8d45', { shade: 11, inside: ink('M-34 -30Q-44 30 -26 94M34 -30Q44 30 26 94', 2.4, dark('#cf8d45', 0.6), 0.6) }) + shape(oval(0, 16, 20), INK, { hatch: 0, light: 0, line: 5 }) + ink(oval(0, 16, 26), 3, GOLD, 1) + shape(rect(-28, 62, 56, 10, 4), HIDE, { shade: 3 }) + ink('M-6 -140V66M0 -140V66M6 -140V66', 1.8, '#fff3d0', 1), { x: 104, y: 150, turn: 34, size: 0.94 }),
  herbalism_kit: shape('M100 126H226L214 196Q206 226 163 226T112 196Z', '#8f9aa0', { shade: 11 }) + shape(oval(163, 126, 66, 16), '#8f9aa0', { shade: 4, inside: flat(oval(163, 131, 54, 11), dark(GREEN, 0.3)) }) + move(shape('M-9 -84Q0 -92 9 -84L13 10Q0 22 -13 10Z', CREAM, { shade: 5 }), { x: 184, y: 116, turn: 26 }) +
    [[126, 122, -34], [146, 118, 6], [108, 126, -70]].map(([x, y, a]) => move(shape('M0 8Q-18 -14 0 -52Q18 -14 0 8Z', GREEN, { shade: 5, inside: ink('M0 6V-40', 2.4, lit(GREEN, 0.5)) }), { x, y, turn: a })).join('') +
    shape(rect(42, 124, 26, 16, 4), PALE, { shade: 3 }) + shape('M38 138H72V154Q92 166 88 192Q84 222 55 222T22 192Q18 166 38 154Z', '#cfe3dc', { shade: 0.1, hatch: 0, inside: flat('M10 180Q54 170 100 180V230H10Z', '#7fae4a') + ink('M34 168Q30 190 38 206', 5, '#ffffff', 0.85) }),
  crystal: cord('M70 28Q74 74 128 86Q182 74 186 28', GOLD, 5, 3) + shape(rect(108, 78, 40, 22, 6), GOLD, { shade: 4 }) + move(shard(), { x: 128, y: 160, size: 1.12 }) + ink('M206 104V128M194 116H218M50 178V198M40 188H60', 5, '#d9fbff', 1),
  orb: shape('M74 214Q82 190 104 186H152Q174 190 182 214Q128 236 74 214Z', BRASS, { shade: 7 }) + shape(oval(128, 116, 78), '#4b3a86', { shade: 0.1, hatch: 0, inside: flat(blob([74, 128], [104, 84], [150, 92], [190, 72], [196, 116], [150, 134], [120, 170]), '#7a5fc9', 0.9) + flat(blob([96, 128], [120, 104], [150, 112], [146, 128], [118, 142]), '#c7a6ff', 0.9) + flat('M190 60Q232 130 170 190L230 200V60Z', INK, 0.28) + ink('M72 100Q80 66 112 56', 9, '#ffffff', 0.85) + [[96, 168], [168, 150], [154, 74]].map(([x, y]) => flat(oval(x, y, 4), '#ffffff')).join('') }) + shape('M88 178Q100 196 128 196T168 178L176 192Q160 210 128 210T80 192Z', BRASS, { shade: 5 }),
  occult_book: tome('#2f5a50', shape('M-38 0Q0 -34 38 0Q0 34 -38 0Z', GOLD, { shade: 4 }) + shape(oval(0, 0, 13), RED, { shade: 3 }) + flat(oval(0, 0, 4, 10), INK)),
  mistletoe: cord('M76 28Q82 70 128 78Q174 70 180 28', PALE, 5, 3) + move(sprig(), { x: 128, y: 158, size: 1.36 }) + shape(rect(112, 72, 32, 18, 5), RED, { shade: 4 }),
  thing_bundle: shape('M62 118Q30 170 52 206Q128 244 204 206Q226 170 194 118Q128 84 62 118Z', LINEN, { shade: 14, inside: ink('M104 116Q84 160 92 214M150 114Q172 156 166 212M128 118Q134 160 128 200', 3.4, dark(LINEN, 0.6), 0.7) }) + shape('M128 108Q84 96 66 46Q100 40 122 78Q134 34 180 34Q184 84 146 106Z', LINEN, { shade: 7 }) + cord('M92 112Q128 130 166 110M150 114Q176 130 168 158', BLUE, 8, 3.4),
  thing_key: move(shape('M-10 -20H10V104H42V84H60V124H42V116H10V128H-10Z', BRASS, { shade: 6 }) + `<path fill-rule="evenodd" d="${oval(0, -58, 42)}${oval(0, -58, 21)}" fill="${INK}"/>` + cord(oval(0, -58, 32), BRASS, 17, 4) + shape(rect(-16, -26, 32, 13, 4), BRASS, { shade: 4 }), { x: 112, y: 104, turn: 32 }),
  thing_letter: move(shape(rect(-88, -58, 176, 118, 6), CREAM, { shade: 8, inside: ink('M-88 60L-22 4M88 60L22 4', 3, dark(CREAM, 0.6), 0.8) }) + shape('M-88 -56H88L6 14Q0 18 -6 14Z', lit(CREAM, 0.3), { shade: 6 }) + shape(blob([-22, 10], [-12, -14], [12, -16], [24, 6], [14, 30], [-12, 32]), RED, { shade: 6, inside: ink('M-8 8L0 -4L8 8L0 20Z', 3.4, dark(RED, 0.6)) }), { x: 128, y: 130, turn: -9 }),
  thing_scroll: move(shape(rect(-58, -84, 116, 168), CREAM, { shade: 7 }) + lines(-40, -52, 7, 78) + roll(0, -88, 74) + roll(0, 88, 74) + shape(oval(30, 56, 14), RED, { shade: 5 }), { x: 128, y: 128, turn: 7 }),
  thing_book: tome(RED, shape('M0 -30L22 0L0 30L-22 0Z', GOLD, { shade: 5 })),
  thing_map: move(shape('M-92 -66L-32 -50L30 -70L92 -52V66L30 50L-32 70L-92 52Z', CREAM, { shade: 7, inside: flat(blob([-80, -30], [-40, -40], [-20, -6], [-46, 26], [-84, 14]), '#9cb77a') + flat(blob([14, -40], [70, -46], [84, 4], [52, 34], [20, 12]), '#9cb77a') + ink('M-32 -50V70M30 -70V50', 3, dark(CREAM, 0.6), 0.8) }) + `<path d="M-62 -4Q-30 38 6 20T54 -6" fill="none" stroke="${RED}" stroke-width="6" stroke-dasharray="11 11"/>` + ink('M44 -20L66 6M66 -20L44 6', 7, RED, 1), { x: 128, y: 128, turn: -5 }),
  thing_potion: potion('#c8363f'),
  thing_ring: `<path fill="none"/>` + cord(oval(128, 158, 58, 60), GOLD, 20, 4.5) + shape('M96 92L112 62H144L160 92L128 118Z', '#3fa88a', { shade: 7, inside: ink('M96 92H160M112 62L118 92L128 118L138 92L144 62', 2.6, lit('#3fa88a', 0.5)) }) + ink('M96 92L92 104M160 92L164 104', 7, dark(GOLD, 0.2), 1),
  thing_amulet: cord('M56 34Q64 116 128 134Q192 116 200 34', GOLD, 6, 3) + times(9, (i) => shape(oval(...[[58, 48], [66, 74], [80, 96], [100, 114], [156, 114], [176, 96], [190, 74], [198, 48], [128, 128]][i], 5.5), GOLD, { shade: 2, line: 3 })) + shape('M128 134Q182 160 128 230Q74 160 128 134Z', GOLD, { shade: 8 }) + shape('M128 152Q158 168 128 208Q98 168 128 152Z', '#3a7fb5', { shade: 6 }) + flat(oval(120, 170, 5), '#ffffff', 0.9),
  thing_gem: shape('M60 96L92 48H164L196 96L128 214Z', '#b13f6d', { shade: 0.1, inside: flat('M60 96L92 48L104 96L128 214Z', lit('#b13f6d', 0.3)) + flat('M164 48L196 96L128 214L152 96Z', dark('#b13f6d', 0.35)) + flat('M92 48H164L152 96H104Z', lit('#b13f6d', 0.55)) + ink('M60 96H196M92 48L104 96L128 214L152 96L164 48', 3) }) + ink('M200 40V68M186 54H214M52 172V190M43 181H61', 5, '#fff6d8', 1),
  thing_coin: shape(oval(136, 134, 82), dark(GOLD, 0.35)) + shape(oval(126, 126, 82), GOLD, { shade: 10, inside: ink(oval(126, 126, 64), 4, dark(GOLD, 0.6)) + ink(times(28, (i) => `M${126 + 70 * Math.cos(i * 0.2244)} ${126 + 70 * Math.sin(i * 0.2244)}l.1 .1`), 6, dark(GOLD, 0.45)) }) + shape('M92 158V108L110 128L126 96L142 128L160 108V158Z', dark(GOLD, 0.15), { shade: 5 }),
  thing_pouch: stick(pouch(), { y: 122, size: 1.25 }),
  thing_blade: stick(dagger('#33503f', GOLD), { x: 82, y: 176, turn: 45, size: 1.7 }),
  thing_shield: stick(redShield(), { y: 126, size: 1.5 }),
  thing_torch: stick(torch(), { x: 102, y: 180, turn: 24, size: 1.12 }),
  thing_rope: cord(oval(128, 146, 74, 62), PALE, 17, 4) + cord(oval(128, 138, 70, 58), PALE, 17, 4) + cord(oval(128, 128, 68, 56), PALE, 17, 4) + ink(times(3, (k) => times(26, (i) => { const a = i * 0.2417, [rx, ry, y] = [[74, 62, 146], [70, 58, 138], [68, 56, 128]][k]; return k < 2 && Math.sin(a) < 0.1 ? '' : `M${128 + (rx - 7) * Math.cos(a)} ${y + (ry - 7) * Math.sin(a)}L${128 + (rx + 7) * Math.cos(a + 0.12)} ${y + (ry + 7) * Math.sin(a + 0.12)}` })), 2.6, dark(PALE, 0.65), 0.8) + shape(rect(108, 170, 40, 46, 8), HIDE, { shade: 6 }) + cord('M182 164Q216 196 206 226', PALE, 13, 4),
  thing_tool: move(shaft(-54, 104, 9) + shape('M-52 -88Q-60 -72 -52 -52H34V-60Q58 -58 74 -40Q78 -86 34 -96V-90H-52Z', IRON, { shade: 8 }), { x: 118, y: 120, turn: 38, size: 1.2 }),
  thing_food: shape('M36 168Q44 128 94 124Q160 118 172 156Q180 196 158 210H54Q30 200 36 168Z', '#c98a45', { shade: 12, inside: ink('M70 138L86 160M100 132L116 156M130 132L146 156', 5, lit('#c98a45', 0.7), 1) }) + shape('M118 104L216 66L228 128L150 150Z', '#efc04e', { shade: 7, inside: [[176, 104, 9], [204, 112, 6], [150, 124, 6], [196, 86, 5]].map(([x, y, r]) => flat(oval(x, y, r), dark('#efc04e', 0.3))).join('') }) + shape('M118 104Q150 66 216 66L150 90Z', '#f7d982', { shade: 3 }) + shape(blob([174, 184], [188, 164], [208, 168], [224, 166], [234, 188], [220, 218], [190, 218]), RED, { shade: 8 }) + ink('M206 168Q204 152 214 146', 5, HIDE, 1),
  thing_drink: shape('M170 94Q222 90 218 142T168 188V170Q198 166 200 138T170 112Z', WOOD, { shade: 5 }) + shape('M66 78H178L172 214Q122 234 72 214Z', WOOD, { shade: 12, inside: ink('M92 78L96 226M122 78V230M152 78L148 226', 3) }) + shape('M66 104H178L177 120H67Z', IRON, { shade: 4 }) + shape('M70 184H175L174 200H71Z', IRON, { shade: 4 }) + shape(blob([58, 78], [70, 54], [94, 58], [116, 40], [142, 54], [168, 48], [188, 76], [172, 94], [146, 88], [124, 100], [98, 90], [76, 98]), '#fff3d6', { shade: 6 }),
  thing_herb: ink('M128 226Q124 150 136 60M126 180Q90 160 74 130M128 150Q168 140 186 104M130 120Q104 104 96 74', 6, dark(GREEN, 0.4), 1) + [[74, 126, -52], [58, 160, -84], [188, 100, 48], [198, 140, 78], [94, 72, -26], [138, 56, 6], [164, 72, 32], [102, 176, -70], [156, 172, 60]].map(([x, y, a]) => move(shape('M0 14Q-24 -10 0 -44Q24 -10 0 14Z', GREEN, { shade: 6, inside: ink('M0 12V-36', 2.6, lit(GREEN, 0.5)) }), { x, y, turn: a })).join('') + [[120, 100], [160, 120], [92, 146]].map(([x, y]) => shape(oval(x, y, 8), RED, { shade: 3, line: 3.4 })).join('') + shape(rect(112, 192, 32, 16, 5), LINEN, { shade: 4 }),
  thing_bone: move(shape('M-16 -62Q-44 -66 -42 -90Q-36 -112 -12 -102Q0 -96 0 -90Q0 -96 12 -102Q36 -112 42 -90Q44 -66 16 -62L12 62Q44 66 42 90Q36 112 12 102Q0 96 0 90Q0 96 -12 102Q-36 112 -42 90Q-44 66 -16 62Z', BONE, { shade: 9, inside: ink('M-4 -40V20M6 30L0 44', 2.6, dark(BONE, 0.5), 0.8) }), { x: 128, y: 128, turn: 44, size: 0.98 }),
  thing_cloth: fit(cloak() + clasp(), 144, 218, 0.84),
  thing_mask: fit(mask(), 144, 58, 2.7),
  thing_idol: shape(rect(70, 196, 116, 32, 6), dark('#6f8f86', 0.3)) + shape('M92 198Q80 150 98 130Q84 104 92 74Q104 34 128 34T164 74Q172 104 158 130Q176 150 164 198Z', '#6f8f86', { shade: 11 }) + [108, 148].map((x) => shape(oval(x, 82, 11, 9), '#f2c84b', { shade: 3, line: 3.6 }) + flat(oval(x, 82, 3, 7), INK)).join('') + shape('M110 108H146Q142 124 128 124T110 108Z', INK, { hatch: 0, light: 0, line: 3 }) + flat('M116 109l5 8 5 -8ZM130 109l5 8 5 -8Z', BONE) + ink('M100 156Q128 176 156 156M104 180Q128 192 152 180M128 40V62M112 46L118 64M144 46L138 64', 4),
  thing_box: shape('M40 118H216V206Q216 216 206 216H50Q40 216 40 206Z', WOOD, { shade: 10, inside: ink('M40 150H216M40 184H216', 3) }) + shape('M40 118Q42 62 84 58H172Q214 62 216 118Z', WOOD, { shade: 8, inside: ink('M44 88H212', 3) }) + [64, 176].map((x) => shape(`M${x} 60H${x + 16}V216H${x}Z`, IRON, { shade: 4 })).join('') + shape(rect(38, 110, 180, 14, 4), IRON, { shade: 4 }) + shape(rect(112, 100, 32, 40, 6), GOLD, { shade: 6 }) + shape('M128 112a6 6 0 0 1 3 11l3 9h-12l3 -9a6 6 0 0 1 3 -11Z', INK, { hatch: 0, light: 0, line: 1 }),
  'with:fists': shape('M70 206L84 236H174L186 200Z', HIDE, { shade: 7 }) + shape('M58 112Q56 84 78 84H176Q204 86 204 122V156Q200 208 156 210H108Q68 206 60 160Z', '#d9a27a', { shade: 11 }) + [0, 1, 2, 3].map((i) => shape(rect(60 + i * 36, 66 + (i === 0 || i === 3 ? 6 : 0), 35, 74, 15), '#e0ac84', { shade: 6 })).join('') + shape('M58 132Q92 116 142 134Q158 142 150 158Q142 170 122 162Q92 154 66 164Z', '#e0ac84', { shade: 6 }) + ink('M222 60L240 44M226 92L248 88M200 42L208 20', 7, '#ffe08a', 1),
  'with:fire_bolt': shape('M196 58Q236 130 178 178Q138 206 104 178Q90 196 34 222Q58 186 66 166Q40 176 20 178Q56 150 78 128Q60 126 46 118Q100 104 124 72Q152 36 196 58Z', '#e2532a', { shade: 0.1, hatch: 0, inside: flat('M186 76Q212 128 170 160Q134 180 108 152Q132 130 138 104Q152 66 186 76Z', '#fbab3a') + flat(oval(166, 116, 25), '#fff2b0') }),
  'with:magic_missile': [[66, 178, 0], [92, 92, 0], [168, 190, 0]].map(([x, y]) => move(shape('M96 -46L62 6L40 -8L-54 46L18 -26L4 -44Z', '#7a6be0', { shade: 4, hatch: 0 }) + flat('M80 -36L54 -8L36 -20Z', '#e6e0ff'), { x, y })).join(''),
  'with:sacred_flame': shape('M128 20C146 66 196 94 184 158C178 204 154 230 128 230S78 204 72 158C66 120 96 110 98 74C112 82 116 92 118 106C132 80 124 52 128 20Z', '#f3cf62', { shade: 0.1, hatch: 0, inside: flat('M130 78C138 112 168 130 158 172Q148 216 126 216T94 172C94 146 112 142 116 122Q122 130 126 134Q134 110 130 78Z', '#fff4c4') + flat('M126 148Q148 176 136 196Q126 210 112 194Q106 178 126 148Z', '#ffffff') }) + ink('M36 70L52 82M220 70L204 82M26 130H46M230 130H210', 7, '#f3cf62', 1),
  'with:vicious_mockery': shape('M34 40H222Q236 40 236 56V150Q236 166 222 166H128L78 220V166H34Q20 166 20 150V56Q20 40 34 40Z', '#a8405a', { shade: 9 }) + shape(oval(92, 88, 13, 16), '#fff0b4', { shade: 3 }) + shape(oval(164, 88, 13, 16), '#fff0b4', { shade: 3 }) + ink('M70 66L106 78M186 66L150 78', 8, INK, 1) + shape('M72 118H184Q172 152 128 152T72 118Z', INK, { hatch: 0, light: 0, line: 3 }) + flat('M80 120H176L170 130H86Z', BONE),
  'with:dissonant_whispers': [[60, 34], [104, 62], [150, 92]].map(([x, w], i) => cord(`M${x + 6} ${128 - w}Q${x + 42 + i * 8} 128 ${x + 6} ${128 + w}`, ['#c7a6ff', '#9a78e0', '#6b4fb8'][i], 13, 4)).join('') + shape(blob([20, 118], [40, 108], [58, 120], [58, 136], [40, 148], [20, 138]), '#c7a6ff', { shade: 5 }),
  'with:starry_wisp': ink('M30 214Q84 196 120 150', 14, '#8fb6ff', 0.9) + ink('M52 226Q110 214 146 172M24 188Q62 170 98 132', 7, '#d6e4ff', 0.9) + move(shape(poly([0, -76], [18, -20], [76, -16], [30, 18], [46, 74], [0, 40], [-46, 74], [-30, 18], [-76, -16], [-18, -20]), '#a9c8ff', { shade: 0.1, hatch: 0, inside: flat(poly([0, -44], [12, -10], [44, -8], [18, 12], [26, 44], [0, 24], [-26, 44], [-18, 12], [-44, -8], [-12, -10]), '#ffffff') }), { x: 156, y: 100, turn: 14 }),
  'with:ice_knife': move(shape('M0 -116L26 -58L16 60L0 92L-16 60L-26 -58Z', '#9fdcf0', { shade: 0.1, hatch: 0, inside: flat('M0 -116L-26 -58L-16 60L0 92Z', '#e2f8ff') + ink('M0 -110V88', 3, '#4d93ad') }), { x: 122, y: 134, turn: 45, size: 1.14 }) + [[58, 74, -20, 0.5], [196, 188, 60, 0.55], [94, 214, 130, 0.36]].map(([x, y, a, z]) => move(shape('M0 -50L20 0L0 50L-20 0Z', '#c4eefa', { shade: 0.1, hatch: 0 }), { x, y, turn: a, size: z })).join(''),
  'with:sorcerous_burst': shape(`M${times(20, (i) => { const [a, q] = [i * Math.PI / 10, i % 2 ? 54 : i % 4 ? 88 : 112]; return `${i ? 'L' : ''}${128 + q * Math.cos(a)} ${128 + q * Math.sin(a)}` })}Z`, '#d44f9a', { shade: 0.1, hatch: 0, inside: flat(oval(128, 128, 50), '#ff9ed2') + flat(oval(128, 128, 28), '#fff0fa') }),
  'with:chromatic_orb': shape(oval(138, 118, 84), '#ffffff', { shade: 0.1, hatch: 0, inside: ['#e2532a', '#efc04e', '#4f9a4d', '#3f8fc4', '#7a5fc9'].map((c, i) => { const [a, b] = [i, i + 1].map((k) => k * 1.2566 - 0.6); return flat(`M138 118L${138 + 130 * Math.cos(a)} ${118 + 130 * Math.sin(a)}L${138 + 130 * Math.cos(b)} ${118 + 130 * Math.sin(b)}Z`, c) }).join('') + flat(oval(138, 118, 30), '#fff6d8', 0.95) + ink('M82 100Q90 64 124 54', 9, '#ffffff', 0.85) }) + ink('M24 226L62 186M54 236L84 206M18 192L46 166', 9, '#ffe9a8', 1),
  'with:eldritch_blast': cord('M20 222L74 176L70 140L122 132L132 92L176 96L236 30', '#7dffb0', 15, 5) + cord('M40 236L104 190L112 164L160 150L178 112L226 88', '#3fae78', 7, 4) + shape(oval(70, 176, 36), '#1f3f36', { shade: 5, inside: flat(oval(70, 176, 20), '#7dffb0') + flat(oval(70, 176, 9), '#f0fff6') }),
  'with:acid_flask': `<g transform="rotate(28 128 128)">${fit(potion('#8fc83f'), 128, 128, 0.88)}</g>` + [[222, 96, 12], [234, 132, 8], [206, 26, 7]].map(([x, y, r]) => shape(oval(x, y, r), '#8fc83f', { shade: 3, line: 4 })).join(''),
  'with:fire_flask': shape('M78 122Q50 150 56 188Q64 238 128 238T200 188Q206 150 178 122Z', '#c9502c', { shade: 11, inside: flat('M50 176Q90 160 128 178T206 172V240H50Z', '#f0963a') }) + shape(rect(100, 92, 56, 36, 8), PALE, { shade: 6 }) + shape('M128 8C140 38 172 48 164 80Q158 102 128 102T92 80C90 60 110 54 110 34Q120 42 122 54Q134 34 128 8Z', '#f3a13a', { shade: 0.1, hatch: 0, inside: flat('M130 50Q148 66 144 82Q140 96 128 96T112 82Q114 70 124 68Q132 62 130 50Z', '#fff0a8') }),
  'with:wither': fit(cord('M118 236Q146 180 128 132Q116 96 140 74', '#6d6a3c', 8, 4) + move(shape('M0 0Q-44 -10 -54 -52Q-20 -62 4 -34Q20 -66 52 -54Q48 -10 0 0Z', '#7d6a86', { shade: 7, inside: ink('M0 -4Q-20 -20 -40 -42M4 -6Q20 -26 40 -44', 3) }), { x: 144, y: 78, turn: 38, size: 1.35 }) + move(shape('M0 0Q-40 -4 -62 -36Q-22 -50 0 0Z', '#857a45', { shade: 5, inside: ink('M0 0L-46 -32', 3) }), { x: 130, y: 160, turn: -14 }) + move(shape('M0 0Q40 -4 62 -36Q22 -50 0 0Z', '#6f6638', { shade: 5, inside: ink('M0 0L46 -32', 3) }), { x: 134, y: 184, turn: 28 }) + [[70, 214, 20], [196, 222, -30]].map(([x, y, a]) => move(shape('M0 0Q18 -26 44 -10Q26 14 0 0Z', '#7d6a86', { shade: 4 }), { x, y, turn: a, size: 0.8 })).join(''), 140, 112, 0.84),
  'with:life_drain': shape('M112 96Q74 44 38 84Q14 122 52 162L112 218L172 162Q210 122 186 84Q150 44 112 96Z', '#b0304a', { shade: 11, inside: flat('M112 218L172 162Q210 122 186 84Q176 72 164 70Q180 130 112 218Z', '#5c2b52', 0.75) + ink('M112 100L96 126L120 144L104 176', 6) }) + cord('M168 92Q206 84 214 48Q216 22 190 26', '#d9506a', 9, 4) + shape(oval(224, 104, 10), '#d9506a', { shade: 3 }) + shape(oval(238, 66, 7), '#d9506a', { shade: 2 }),
  'with:lands_aid': move(sprig(), { x: 128, y: 150, size: 1.25 }) + [[52, 70, 24], [206, 78, 20], [200, 200, 15]].map(([x, y, r]) => sun(x, y, r)).join(''),
  'with:shield_bash': move(steelShield(), { x: 104, y: 134, turn: -14, size: 1.35 }) + shape(poly([198, 44], [206, 84], [246, 74], [220, 108], [250, 134], [210, 138], [208, 178], [184, 144], [164, 120], [180, 88]), '#f3cf62', { shade: 0.1, hatch: 0, line: 5 }),
  'with:flurry': [[84, 78, 0.5], [172, 96, 0.58], [104, 178, 0.66]].map(([x, y, z]) => move(shape('M58 112Q56 84 78 84H176Q204 86 204 122V156Q200 208 156 210H108Q68 206 60 160Z', '#d9a27a', { shade: 11 }) + [0, 1, 2, 3].map((i) => shape(rect(60 + i * 36, 68, 35, 74, 15), '#e0ac84', { shade: 6 })).join('') + shape('M58 132Q92 116 142 134Q158 142 150 158Q142 170 122 162Q92 154 66 164Z', '#e0ac84', { shade: 6 }), { x: x - 132 * z, y: y - 140 * z, size: z })).join('') + ink('M20 40L38 56M232 40L214 56M228 196L208 184M26 214L46 200', 7, '#ffe08a', 1),
  'with:breath': shape('M28 88Q70 70 108 104Q150 60 236 34Q214 70 240 92Q212 104 236 132Q206 138 232 176Q200 170 214 214Q140 190 108 150Q70 184 28 166Q52 128 28 88Z', '#e2532a', { shade: 0.1, hatch: 0, inside: flat('M70 126Q120 108 206 70Q188 100 206 126Q184 130 196 176Q130 156 70 126Z', '#fbab3a') + flat('M88 126Q130 114 172 104Q164 126 174 148Q130 142 88 126Z', '#fff2b0') }) + shape('M10 78Q44 74 60 102L44 112L60 126L44 138L58 152Q40 178 10 172Z', '#8f3a30', { shade: 7 }) + shape(oval(26, 98, 7), '#ffe08a', { shade: 2, line: 3.4 }),
  'with:guiding_bolt': shape('M52 140L176 22L146 82L244 14L176 112L236 84L118 206Z', '#fbe08c', { shade: 0.1, hatch: 0, inside: flat('M70 150L160 60L138 102L212 46L158 122L196 106L108 190Z', '#fff7d2') }) + sun(84, 174, 66),
}

const hand = (art, o = {}) => move(art, { x: 62, y: 219, turn: -8, size: 0.62, ...o }) + shape(oval(62, 220, 10, 9), GREY, { shade: 4 })
const LAYERS = {
  cloak: cloak(), pack: pack(), body: body(), robe: robe(), leather: leather(), studded: studded(), shirt: chainShirt(), mail: chainMail(), straps: straps(), clasp: clasp(),
  amulet: amuletOn() + gem(144, 142, 8, '#3a7fb5'), symbol: amuletOn(6) + shape(oval(144, 148, 15), GOLD, { shade: 4, inside: sunLines(144, 148) }), crystal: amuletOn(4) + move(shard(), { x: 144, y: 156, size: 0.32 }), mistletoe: amuletOn(2) + move(sprig(), { x: 144, y: 156, size: 0.46 }), belt: beltOn(), mask: mask(),
  greatsword: hand(greatsword(), { size: 0.7 }), greataxe: hand(axe(true), { size: 0.7, turn: -6 }), longsword: hand(longsword(), { size: 0.7 }), flail: hand(flail(), { size: 0.6, turn: -14 }), javelin: hand(javelin(), { size: 0.72 }), spear: hand(spear(), { size: 0.76, turn: -4 }),
  shortsword: hand(shortsword()), scimitar: hand(scimitar(), { flip: -1, size: 0.64 }), sickle: hand(sickle(), { flip: -1, size: 0.56 }), handaxe: hand(axe(false), { flip: -1, size: 0.6 }), shortbow: hand(bow(), { size: 0.72, turn: 0, flip: -1 }), longbow: hand(longbow(), { size: 0.8, turn: 0, flip: -1 }),
  staff: hand(staff(), { size: 0.86, turn: -3 }), mace: hand(mace()), blade: hand(dagger()),
  shield: move(redShield(), { x: 226, y: 202, size: 0.68 }), steel: move(steelShield(), { x: 226, y: 202, size: 0.68 }),
  torch: move(torch(), { x: 226, y: 219, turn: 8, size: 0.6 }) + shape(oval(226, 220, 10, 9), GREY, { shade: 4 }), ring: ringOn(),
}
