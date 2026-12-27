-- Draws every map block, thing, bag icon and interface frame. Run from the project root:
--   Aseprite -b --script assets/tiles/draw.lua
-- Writes assets/tiles/tiles.aseprite, src/assets/tiles.png, src/assets/tiles.json and src/assets/ui/*.png.
--
-- Names: "water" is the plain texture. "water:h", ":v", ":single" and ":inner" are the same texture with an edge at
-- the top and bottom, at the sides, all around, and at the four corners only; src/lib/blocks.ts puts blocks together
-- from quarters of them. "grass:1" and so on are loose details or other versions.

local T, COLS, ROWS, TALL_FROM = 32, 16, 14, 12

-- Ramps run from dark to light.
local R = {
  stone = { 0x24252e, 0x3c3e4a, 0x575b66, 0x787d85, 0x9ca2a4, 0xc6cac2 },
  warm = { 0x231f22, 0x3d3535, 0x5a4f4a, 0x786a5f, 0x988877, 0xbcaa92 },
  slate = { 0x1c1f2c, 0x30374a, 0x4a546b, 0x68748a, 0x8e9aa8, 0xb9c3c6 },
  cave = { 0x1a1619, 0x2b2427, 0x3f3635, 0x574b46, 0x73645b, 0x92806f },
  wood = { 0x27160f, 0x44281a, 0x673f25, 0x8c5a32, 0xb07c45, 0xd2a266 },
  pale = { 0x4a2f1d, 0x74492a, 0x9b683b, 0xbd8a50, 0xd8ab6d, 0xeccb93 },
  leaf = { 0x142b27, 0x20402f, 0x305b37, 0x487a41, 0x6f9c4c, 0xa3c063 },
  pine = { 0x10262a, 0x193b38, 0x265548, 0x3a7358, 0x5a9468, 0x8dbb80 },
  brass = { 0x4f3118, 0x8a5c24, 0xc08d38, 0xe3b954, 0xffe08a, 0xfff6cf },
  iron = { 0x20222c, 0x3d414f, 0x5f6673, 0x8b949d, 0xbfc8ca, 0xf2f6f0 },
  red = { 0x39121d, 0x641f2d, 0x95323a, 0xbd4c45, 0xdb7a5c, 0xf0ab85 },
  sea = { 0x12283a, 0x1a3d52, 0x25596f, 0x377a8b, 0x63a5ab, 0xaedbd3 },
  violet = { 0x241a3a, 0x3d2c5e, 0x5d4589, 0x8365b0, 0xad92d0, 0xdac8ec },
  paper = { 0x6b5237, 0x9c7f55, 0xc4a878, 0xddc89a, 0xf0e2bd, 0xfbf5df },
  cloth = { 0x3f3527, 0x695a40, 0x94825c, 0xb8a67a, 0xd6c79d, 0xeee3c3 },
  earth = { 0x33221a, 0x4b3323, 0x6a4a30, 0x86623f, 0xa37e54, 0xbf9d70 },
  sand = { 0x7d5f3b, 0xa58150, 0xc7a368, 0xd9ba7e, 0xe6cd97, 0xf3e3b9 },
  snow = { 0x7f9bb0, 0xa3bccb, 0xc3d6df, 0xdce8ec, 0xeef5f5, 0xffffff },
  bog = { 0x1f2a25, 0x2f3c2f, 0x3e4c34, 0x51603b, 0x6d7a45, 0x929a58 },
  fire = { 0x8e2a2a, 0xc9452f, 0xee7d32, 0xfbb040, 0xffe08a, 0xfffbe0 },
}
local INK = 0x15111a
local pi, sin, floor, max, min, abs = math.pi, math.sin, math.floor, math.max, math.min, math.abs

local img, ox, oy, H
local tiles, order, count, tall = {}, {}, 0, 0

local function rgb(c, a) return app.pixelColor.rgba((c >> 16) & 255, (c >> 8) & 255, c & 255, a or 255) end
local function px(x, y, c, a)
  x, y = floor(x), floor(y)
  if x >= 0 and y >= 0 and x < T and y < H then img:drawPixel(ox + x, oy + y, rgb(c, a)) end
end
local function clear(x, y) if x >= 0 and y >= 0 and x < T and y < H then img:drawPixel(ox + x, oy + y, 0) end end
local function filled(x, y)
  return x >= 0 and y >= 0 and x < T and y < H and app.pixelColor.rgbaA(img:getPixel(ox + x, oy + y)) == 255
end
local function rect(x, y, w, h, c) for j = y, y + h - 1 do for i = x, x + w - 1 do px(i, j, c) end end end
local function frame(x, y, w, h, c)
  rect(x, y, w, 1, c); rect(x, y + h - 1, w, 1, c); rect(x, y, 1, h, c); rect(x + w - 1, y, 1, h, c)
end
local function line(x0, y0, x1, y1, c, w)
  local n = max(abs(x1 - x0), abs(y1 - y0), 1)
  for i = 0, n do rect(floor(x0 + (x1 - x0) * i / n + .5), floor(y0 + (y1 - y0) * i / n + .5), w or 1, w or 1, c) end
end
local function rnd(a, b) return math.random(a, b) end
local BAYER = { { 0, .5 }, { .75, .25 } }
--- The colour for brightness v (0 to 1), with a light dither between two steps.
local function tone(ramp, v, x, y, dither)
  local n = v * (#ramp - 1) + 1 + (BAYER[y % 2 + 1][x % 2 + 1] - .375) * (dither or .55)
  return ramp[max(1, min(#ramp, floor(n + .5)))]
end
--- A rounded thing lit from the upper left.
local function ball(cx, cy, rx, ry, ramp, lo, hi)
  lo, hi = lo or .1, hi or .95
  for y = floor(cy - ry), floor(cy + ry) + 1 do for x = floor(cx - rx), floor(cx + rx) + 1 do
    local dx, dy = (x + .5 - cx) / rx, (y + .5 - cy) / ry
    local d = dx * dx + dy * dy
    if d <= 1 then
      local v = (-dx * .5 - dy * .65 + math.sqrt(1 - d) * .75 + .35) / 1.45
      px(x, y, tone(ramp, lo + (hi - lo) * max(0, min(1, v)), x, y))
    end
  end end
end
local function oval(cx, cy, rx, ry, c)
  for y = floor(cy - ry), floor(cy + ry) + 1 do for x = floor(cx - rx), floor(cx + rx) + 1 do
    local dx, dy = (x + .5 - cx) / rx, (y + .5 - cy) / ry
    if dx * dx + dy * dy <= 1 then px(x, y, c) end
  end end
end
--- A block with a lit top edge and left side.
local function box(x, y, w, h, ramp, mid)
  mid = mid or 4
  rect(x, y, w, h, ramp[mid]); rect(x, y, w, 1, ramp[min(6, mid + 2)]); rect(x, y + 1, 1, h - 1, ramp[min(6, mid + 1)])
  rect(x + w - 1, y + 1, 1, h - 1, ramp[mid - 1]); rect(x, y + h - 1, w, 1, ramp[max(1, mid - 2)])
end
--- An upright round thing, such as a post or a barrel.
local function post(x, y, w, h, ramp, lo, hi)
  for i = 0, w - 1 do
    local u = (i + .5) / w
    local v = (lo or .1) + ((hi or .9) - (lo or .1)) * max(0, 1 - abs(u - .32) * 1.55)
    for j = y, y + h - 1 do px(x + i, j, tone(ramp, v, x + i, j, .3)) end
  end
end
local function planks(x, y, w, h, n, ramp, mid)
  for i = 0, n - 1 do
    local a, b = floor(x + w * i / n), floor(x + w * (i + 1) / n)
    rect(a, y, b - a, h, ramp[mid + (i % 2 == 0 and 0 or 0)]); rect(a, y, 1, h, ramp[mid + 1]); rect(b - 1, y, 1, h, ramp[mid - 2])
    for _ = 1, 2 do local gy = y + rnd(1, max(1, h - 5)); rect(a + rnd(2, max(2, b - a - 3)), gy, 1, rnd(2, 4), ramp[mid - 1]) end
  end
end
local function flame(cx, base, w, h)
  for i = 1, 4 do
    local k = ({ 1, .74, .5, .26 })[i]
    for y = 0, floor(h * k) do
      local t = y / (h * k)
      local r = w * k * (1 - t) ^ .7 * (.75 + .5 * sin(t * pi)) * .5
      local sway = sin(t * 5 + w) * t * 1.6
      for x = floor(cx + sway - r), floor(cx + sway + r) do px(x, base - y, R.fire[({ 2, 3, 4, 5 })[i]]) end
    end
  end
end
local function candle(x, y, h) rect(x, y, 2, h, R.paper[5]); rect(x + 1, y, 1, h, R.paper[3]); px(x, y - 1, R.fire[3]); px(x + 1, y - 1, R.fire[4]); px(x, y - 2, R.fire[5]); px(x, y - 3, R.fire[4]) end

local function add(name, draw, high)
  H = high and 64 or 32
  local n = high and tall or count
  if high then tall = tall + 1 else count = count + 1 end
  local row = n // COLS
  assert(high and TALL_FROM + row * 2 + 1 < ROWS or not high and row < TALL_FROM, "no room for " .. name)
  ox, oy = (n % COLS) * T, (high and TALL_FROM + row * 2 or row) * T
  tiles[name] = { ox, oy, H }
  order[#order + 1] = name
  local seed = 7
  for i = 1, #name do seed = (seed * 31 + name:byte(i)) % 1000003 end
  math.randomseed(seed)
  draw()
end
local function outline(c)
  local edge = {}
  for y = 0, H - 1 do for x = 0, T - 1 do if not filled(x, y) then
    if filled(x - 1, y) or filled(x + 1, y) or filled(x, y - 1) or filled(x, y + 1) then edge[#edge + 1] = { x, y } end
  end end end
  for _, p in ipairs(edge) do px(p[1], p[2], c or INK) end
end
--- Things on the map get an outline and a soft shadow on the ground. The shadow is { x, y, width, height }.
local function thing(name, draw, shadow, high)
  add(name, function()
    draw()
    outline()
    if not shadow then return end
    for y = 0, H - 1 do for x = 0, T - 1 do if not filled(x, y) then
      local dx, dy = (x + .5 - shadow[1]) / shadow[3], (y + .5 - shadow[2]) / shadow[4]
      local d = dx * dx + dy * dy
      if d <= 1 then px(x, y, INK, d < .55 and 105 or 60) end
    end end end
  end, high)
end
local function icon(name, draw) add(name, function() draw(); outline() end) end

local sprite = Sprite(T * COLS, T * ROWS, ColorMode.RGB)
sprite.filename = "assets/tiles/tiles.aseprite"
img = Image(sprite.spec)

-- Edges ----------------------------------------------------------------

local function wave(t, a)
  local u = (t % T) * 2 * pi / T
  return a * (.55 * sin(2 * u + 1) + .45 * sin(5 * u + 2.1) + .3 * sin(9 * u))
end
--- How far a pixel is from the edge of the texture, how much that edge faces up, and how much down.
local function edge(kind, x, y, round, ragged)
  local best, up, down = 99, 0, 0
  local function try(d, nx, ny)
    if d < best then
      best, up, down = d, max(0, -ny), max(0, ny)
      best = best + (ny * ny * wave(x, ragged) + (1 - ny * ny) * wave(y, ragged))
    end
  end
  local l, r, t, b = x + .5, T - x - .5, y + .5, T - y - .5
  if kind == "inner" then
    for _, c in ipairs { { l, t, 1, -1 }, { r, t, -1, -1 }, { l, b, 1, 1 }, { r, b, -1, 1 } } do
      local d = math.sqrt(c[1] ^ 2 + c[2] ^ 2)
      try(d, 0, c[4] * c[2] / d)
    end
  elseif kind == "single" then
    local a, v = min(l, r), min(t, b)
    local s = t < b and -1 or 1
    if a < round and v < round then
      local d = math.sqrt((round - a) ^ 2 + (round - v) ^ 2)
      try(round - d, 0, s * (round - v) / max(d, .01))
    elseif v < a then try(v, 0, s) else try(a, 1, 0) end
  elseif kind == "h" then try(min(t, b), 0, t < b and -1 or 1)
  elseif kind == "v" then try(min(l, r), 1, 0) end
  return best, up, down
end
--- Draws the plain texture and its four edged versions. rim gets the pixel, the distance to the edge and the way the
--- edge faces; it returns a colour and opacity, false for nothing, or nil to leave the texture as it is.
local function joined(name, base, round, ragged, rim)
  for _, kind in ipairs { "", "single", "h", "v", "inner" } do
    add(kind == "" and name or name .. ":" .. kind, function()
      local seed = 0
      for i = 1, #name do seed = (seed * 31 + name:byte(i)) % 1000003 end
      math.randomseed(seed)
      base()
      if kind == "" then return end
      for y = 0, T - 1 do for x = 0, T - 1 do
        local d, up, down = edge(kind, x, y, round, ragged)
        local c, a = rim(d, up, down, x, y)
        if c == false then clear(x, y) elseif c then px(x, y, c, a) end
      end end
    end)
  end
end
local function speckle(n, list) for _ = 1, n do px(rnd(0, 31), rnd(0, 31), list[rnd(1, #list)]) end end
--- Soft patches that wrap around, so that a texture meets itself without a seam.
local function patches(n, r, c)
  for _ = 1, n do
    local cx, cy, a = rnd(0, 31), rnd(0, 31), rnd(max(2, r // 2), r)
    for y = -a, a do for x = -a, a do
      if x * x + y * y * 2 <= a * a then px((cx + x) % T, (cy + y) % T, c) end
    end end
  end
end
local function blades(x, y, ramp, n)
  for i = 0, (n or 3) - 1 do
    local h = ({ 3, 5, 4, 2 })[i % 4 + 1]
    line(x + i * 2, y, x + i * 2 + (i - 1), y - h, ramp[i % 2 == 0 and 3 or 5])
    px(x + i * 2, y, ramp[2])
  end
end
local function pebble(x, y, w, ramp) ball(x, y, w, w * .7, ramp, .25, .95); rect(floor(x - w * .7), floor(y + w * .7), floor(w * 1.5), 1, INK) end

-- Ground ---------------------------------------------------------------

joined("grass", function()
  rect(0, 0, T, T, R.leaf[4])
  patches(5, 6, 0x437440); patches(3, 4, 0x4f8145)
  for _ = 1, 9 do local x, y = rnd(1, 29), rnd(3, 30); px(x, y, R.leaf[3]); px(x, y - 1, R.leaf[3]); px(x + 1, y - 2, R.leaf[5]) end
end, 9, 1.7, function(d, up, down)
  if d < 3 then return false end
  if d < 4.1 then return down > .5 and R.leaf[1] or R.leaf[2] end
  if d < 5.2 then return R.leaf[3] end
  if d < 6.4 then return R.leaf[5] end
end)
add("grass:1", function() blades(5, 13, R.leaf); blades(19, 26, R.leaf, 4); blades(22, 10, R.leaf, 2) end)
add("grass:2", function()
  for _, p in ipairs { { 7, 9 }, { 11, 12 }, { 22, 21 } } do
    line(p[1], p[2] + 1, p[1], p[2] + 4, R.leaf[3])
    for _, q in ipairs { { 0, -1 }, { -1, 0 }, { 1, 0 }, { 0, 1 } } do px(p[1] + q[1], p[2] + q[2], R.paper[6]) end
    px(p[1], p[2], R.brass[4])
  end
  blades(20, 27, R.leaf, 3)
end)
add("grass:3", function() pebble(10, 20, 3, R.stone); pebble(15, 22, 2, R.stone); blades(4, 21, R.leaf, 2); blades(22, 12, R.leaf, 3) end)
add("grass:4", function()
  for _, p in ipairs { { 9, 22 }, { 13, 24 }, { 23, 11 } } do
    rect(p[1], p[2], 1, 3, R.paper[4]); rect(p[1] - 1, p[2] - 1, 3, 1, R.red[4]); px(p[1], p[2] - 2, R.red[4]); px(p[1] - 1, p[2] - 1, R.paper[6])
  end
  blades(20, 15, R.leaf, 2)
end)

joined("dirt", function()
  rect(0, 0, T, T, R.earth[4])
  patches(5, 6, 0x7e5b3b); patches(3, 4, 0x8e6945); speckle(18, { R.earth[3], R.earth[5] })
end, 9, 1.8, function(d)
  if d < 2.4 then return false end
  if d < 3.6 then return R.earth[2] end
  if d < 5 then return R.earth[3] end
end)
add("dirt:1", function() pebble(8, 9, 2.6, R.stone); pebble(21, 22, 3, R.stone); pebble(25, 19, 1.8, R.warm) end)
add("dirt:2", function() for i = 0, 2 do line(5 + i * 2, 8 + i * 7, 22 + i * 3, 9 + i * 7, R.earth[3]); line(6 + i * 2, 9 + i * 7, 20 + i * 3, 10 + i * 7, R.earth[5]) end end)
add("dirt:3", function() blades(8, 14, R.leaf, 3); blades(21, 25, R.leaf, 2); pebble(23, 10, 2, R.stone) end)

joined("sand", function()
  rect(0, 0, T, T, R.sand[4])
  for k = 0, 3 do for x = 0, T - 1 do
    local y = 4 + k * 8 + floor(1.5 * sin((x + k * 11) * pi / 8) + .5)
    if (x + k * 5) % 16 < 11 then px(x, y, R.sand[5]); px(x, y + 1, R.sand[3]) end
  end end
  speckle(9, { R.sand[3], R.sand[6] })
end, 9, 1.5, function(d)
  if d < 2.4 then return false end
  if d < 3.5 then return R.sand[2] end
  if d < 5 then return R.sand[5] end
end)
add("sand:1", function()
  ball(11, 20, 4, 3, R.paper, .3, 1); for i = 0, 2 do line(11, 22, 8 + i * 3, 18, R.paper[2]) end
  pebble(23, 10, 2, R.warm)
end)
add("sand:2", function() line(8, 22, 21, 13, R.wood[4], 2); line(15, 17, 14, 11, R.wood[4]); line(8, 24, 21, 15, R.sand[2]) end)

joined("snow", function()
  rect(0, 0, T, T, R.snow[5])
  patches(4, 7, R.snow[4]); patches(3, 5, R.snow[6]); speckle(5, { R.snow[3] })
end, 10, 1.7, function(d, up, down)
  if d < 2.6 then return false end
  if d < (down > .5 and 5.2 or 3.7) then return R.snow[2] end
  if d < (down > .5 and 6.4 or 4.7) then return R.snow[3] end
end)
add("snow:1", function() for _, p in ipairs { { 7, 10 }, { 13, 14 }, { 17, 20 }, { 23, 24 } } do oval(p[1], p[2], 2.2, 1.6, R.snow[2]); rect(p[1] - 1, p[2] + 1, 3, 1, R.snow[6]) end end)
add("snow:2", function() ball(12, 20, 7, 4, R.snow, .4, 1.1); blades(21, 13, R.sand, 3) end)

joined("swamp", function()
  rect(0, 0, T, T, R.bog[3])
  patches(5, 7, 0x374532); patches(3, 5, 0x48573a)
  speckle(10, { R.bog[2], R.bog[4], R.bog[5] })
end, 9, 2, function(d)
  if d < 2.6 then return false end
  if d < 3.8 then return R.bog[1] end
  if d < 5 then return R.bog[2] end
end)
add("swamp:1", function()
  for i, x in ipairs { 6, 9, 13, 24, 27 } do
    local y = i < 4 and 24 or 14
    line(x, y, x, y - 9 - i % 3, R.bog[5]); rect(x, y - 13 - i % 3, 2, 4, R.earth[2]); px(x, y - 13 - i % 3, R.earth[4])
  end
end)
local function puddle(x, y, w) oval(x, y, w, w * .55, 0x24403d); oval(x, y - .4, w - 1.4, w * .55 - 1.2, 0x2e534c); rect(x - 2, floor(y - 1), floor(w * .7), 1, 0x6a9a86) end
add("swamp:3", function() puddle(12, 12, 8); puddle(23, 24, 5) end)
add("swamp:4", function() puddle(17, 20, 10); blades(6, 12, R.bog, 3) end)
add("swamp:2", function() ball(9, 25, 3, 2, R.leaf, .3, 1); ball(24, 9, 3.4, 2.2, R.leaf, .3, 1); px(24, 8, R.red[6]); px(25, 8, R.paper[6]) end)

joined("cave_floor", function()
  rect(0, 0, T, T, R.cave[3])
  patches(5, 7, 0x473d3b); patches(3, 5, 0x383031); speckle(12, { R.cave[2], R.cave[4] })
end, 9, 1.8, function(d)
  if d < 2 then return false end
  if d < 3.2 then return R.cave[1] end
  if d < 4.4 then return R.cave[4] end
end)
add("cave_floor:1", function() line(4, 9, 10, 12, R.cave[1]); line(10, 12, 14, 9, R.cave[1]); line(10, 13, 12, 19, R.cave[1]); line(5, 10, 10, 13, R.cave[4]) end)
add("cave_floor:2", function() pebble(9, 21, 3.4, R.cave); pebble(14, 23, 2, R.cave); pebble(23, 9, 2.6, R.cave) end)
add("cave_floor:3", function()
  for _, p in ipairs { { 10, 22, 5 }, { 14, 24, 3 }, { 22, 12, 4 } } do rect(p[1], p[2] - p[3], 1, p[3], R.paper[4]); rect(p[1] - 2, p[2] - p[3] - 1, 5, 1, R.sea[5]); rect(p[1] - 1, p[2] - p[3] - 2, 3, 1, R.sea[6]) end
end)

add("cobblestone", function()
  rect(0, 0, T, T, R.stone[2])
  for j = 0, 3 do for i = -1, 4 do
    local x, y, m = i * 8 + (j % 2) * 4, j * 8, rnd(0, 2)
    for b = 0, 6 do for a = 0, 7 do
      local corner = (a == 0 or a == 7) and (b == 0 or b == 6)
      if not corner and a < 7 then
        local xx = x + a
        if xx >= 0 and xx < T then px(xx, y + b, tone(R.stone, ({ .5, .58, .43 })[m + 1] + (3 - b) * .04 - (a - 3) * .015, xx, y + b, .3)) end
      end
    end end
    rect(max(0, x + 1), y, x + 1 < 0 and 5 + x + 1 or 5, 1, R.stone[5])
  end end
end)
add("cobblestone:1", function() blades(7, 9, R.leaf, 2); blades(20, 24, R.leaf, 3); px(15, 15, R.leaf[4]); px(16, 15, R.leaf[5]) end)
add("cobblestone:2", function() oval(16, 18, 8, 4, 0x3a5563); oval(16, 17.5, 6.5, 2.8, 0x55798a); rect(12, 16, 5, 1, 0x9cc0c6) end)
add("stone_floor", function()
  rect(0, 0, T, T, R.stone[2])
  for _, s in ipairs { { 0, 0, 15, 15 }, { 16, 0, 15, 15 }, { 0, 16, 15, 15 }, { 16, 16, 15, 15 } } do
    local base = .42 + rnd(0, 3) * .025
    for y = 0, s[4] - 1 do for x = 0, s[3] - 1 do px(s[1] + x, s[2] + y, tone(R.stone, base - y * .003, s[1] + x, s[2] + y, .12)) end end
    rect(s[1], s[2], s[3], 1, R.stone[4]); rect(s[1], s[2], 1, s[4], 0x676c76); rect(s[1], s[2] + s[4] - 1, s[3], 1, 0x494c58)
    for _ = 1, 4 do px(s[1] + rnd(2, 12), s[2] + rnd(2, 12), 0x4c505b) end
  end
end)
add("stone_floor:1", function() line(4, 20, 9, 25, R.stone[2]); line(9, 25, 8, 30, R.stone[2]); line(9, 25, 13, 26, R.stone[2]); line(5, 20, 10, 25, R.stone[4]) end)
add("stone_floor:2", function() line(27, 2, 23, 8, R.stone[2]); line(23, 8, 25, 13, R.stone[2]); rect(1, 13, 3, 2, R.leaf[3]); px(4, 14, R.leaf[4]); px(2, 12, R.leaf[4]) end)
add("castle_floor", function()
  for j = 0, 1 do for i = 0, 1 do
    local light = (i + j) % 2 == 0
    local a, b, hi, lo = light and 0xb3b3a6 or R.slate[3], light and 0xa9a99d or 0x455068, light and 0xd0cfc0 or R.slate[4], light and 0x8a8b84 or R.slate[2]
    rect(i * 16, j * 16, 16, 16, a)
    for _ = 1, 3 do local x, y = i * 16 + rnd(2, 9), j * 16 + rnd(3, 12); line(x, y, x + rnd(2, 4), y - rnd(0, 2), b) end
    rect(i * 16, j * 16, 16, 1, hi); rect(i * 16, j * 16, 1, 16, hi); rect(i * 16, j * 16 + 15, 16, 1, lo); rect(i * 16 + 15, j * 16, 1, 16, lo)
  end end
end)
add("castle_floor:1", function() line(19, 5, 24, 9, R.slate[1]); line(24, 9, 23, 14, R.slate[1]) end)
add("wood_floor", function()
  for j = 0, 3 do
    local y, m = j * 8, ({ .5, .56, .47, .53 })[j + 1]
    for b = 0, 7 do for x = 0, T - 1 do px(x, y + b, tone(R.wood, m - b * .008, x, y + b, .1)) end end
    rect(0, y, T, 1, 0xa06c3c); rect(0, y + 7, T, 1, R.wood[2])
    for _ = 1, 3 do local x = rnd(0, 22); line(x, y + rnd(2, 5), x + rnd(4, 8), y + rnd(2, 5), 0x7a4d2b) end
    local cut = (j * 13 + 6) % 32
    rect(cut, y, 1, 8, R.wood[1]); px(cut - 2, y + 3, R.wood[1]); px((cut + 2) % 32, y + 3, R.wood[1])
  end
end)
add("wood_floor:1", function() oval(18, 12, 2, 1.4, R.wood[2]); px(18, 12, R.wood[1]); line(5, 27, 12, 28, R.wood[2]) end)
add("parquet", function()
  for j = 0, 1 do for i = 0, 1 do
    for k = 0, 3 do
      local c = ({ 0xb8824a, 0xc18c52, 0xad7843, 0xbb8850 })[(k + i + j * 2) % 4 + 1]
      if (i + j) % 2 == 0 then
        rect(i * 16, j * 16 + k * 4, 16, 4, c); rect(i * 16, j * 16 + k * 4, 16, 1, 0xcb9a60); rect(i * 16, j * 16 + k * 4 + 3, 16, 1, 0x8c5c33)
      else
        rect(i * 16 + k * 4, j * 16, 4, 16, c); rect(i * 16 + k * 4, j * 16, 1, 16, 0xcb9a60); rect(i * 16 + k * 4 + 3, j * 16, 1, 16, 0x8c5c33)
      end
    end
  end end
end)
joined("carpet", function()
  rect(0, 0, T, T, R.red[3])
  for j = 0, 1 do for i = 0, 1 do
    local cx, cy = i * 16 + 8, j * 16 + 8
    for a = -6, 6 do for b = -6, 6 do
      local m = abs(a) + abs(b)
      if m == 6 then px(cx + a, cy + b, R.red[2]) elseif m == 3 then px(cx + a, cy + b, R.red[4]) elseif m == 0 then px(cx, cy, R.brass[4]) end
    end end
    px(i * 16, j * 16, R.brass[3]); px(i * 16 + 1, j * 16, R.red[4]); px(i * 16, j * 16 + 1, R.red[4])
  end end
end, 4, 0, function(d, up, down, x, y)
  if d < 1 then return (up + down > .5 and x or y) % 2 == 0 and R.paper[4] or false end
  if d < 2 then return R.red[1] end
  if d < 4 then return (x + y) % 4 < 2 and R.brass[4] or R.brass[3] end
  if d < 5 then return R.red[1] end
  if d < 6 then return R.red[4] end
end)

-- The shore is high at the top edge, where the player looks at the bank.
local function bank(d, up) return d - up * 3.6 end
joined("water", function()
  rect(0, 0, T, T, R.sea[3])
  patches(5, 7, 0x21526a); patches(2, 4, 0x2c6379)
  for _, p in ipairs { { 3, 7 }, { 19, 13 }, { 8, 22 }, { 24, 28 } } do rect(p[1], p[2], 5, 1, R.sea[4]); px(p[1] + 5, p[2] + 1, R.sea[4]); px(p[1] - 1, p[2] + 1, R.sea[4]) end
end, 10, 1.5, function(d, up, down, x, y)
  if d < 1.5 then return false end
  local b = bank(d, up)
  if b < 1.6 then return d < 2.7 and R.earth[5] or tone(R.earth, .42 - (d - 2.7) * .06, x, y, .3) end
  if b < 2.7 then return R.earth[1] end
  if b < 3.9 then return R.sea[6] end
  if b < 5.4 then return R.sea[4] end
  if b < 7.4 then return tone({ R.sea[3], R.sea[4] }, .5, x, y, 1) end
end)
add("water:1", function() for _, p in ipairs { { 6, 10, 9 }, { 15, 20, 11 } } do rect(p[1], p[2], p[3], 1, R.sea[5]); rect(p[1] + 2, p[2], 3, 1, R.sea[6]); rect(p[1] + 3, p[2] + 2, p[3] - 4, 1, R.sea[4]) end end)
add("water:2", function() ball(10, 21, 4, 2.6, R.leaf, .3, 1); line(10, 21, 14, 20, R.sea[3]); ball(20, 12, 3, 2, R.leaf, .3, 1); px(20, 10, R.red[6]); px(21, 11, R.paper[6]); px(19, 11, R.red[6]) end)

joined("lava", function()
  rect(0, 0, T, T, R.fire[2])
  patches(5, 7, R.fire[3]); patches(3, 5, R.fire[4]); patches(1, 3, R.fire[5])
  for _, p in ipairs { { 7, 8, 5, 3 }, { 24, 17, 5, 3.4 }, { 11, 26, 4, 2.6 } } do
    oval(p[1], p[2], p[3], p[4], 0x4a1a22); oval(p[1] - .5, p[2] - .6, p[3] - 1.4, p[4] - 1.2, 0x2a1820); rect(p[1] - 2, floor(p[2] - 1), 3, 1, 0x5c3a3c)
  end
end, 10, 1.6, function(d, up, down, x, y)
  if d < 1.5 then return false end
  local b = bank(d, up)
  if b < 1.6 then return d < 2.7 and R.cave[4] or tone(R.cave, .3, x, y, .3) end
  if b < 2.8 then return R.cave[1] end
  if b < 4 then return R.fire[5] end
  if b < 5.6 then return R.fire[4] end
end)
add("lava:1", function() ball(10, 12, 3, 3, R.fire, .4, 1); ball(21, 22, 2.2, 2.2, R.fire, .4, 1); px(16, 8, R.fire[6]) end)

joined("chasm", function()
  rect(0, 0, T, T, 0x0c0910)
  speckle(8, { 0x15101b, 0x1a1522 })
end, 10, 1.9, function(d, up, down, x, y)
  if d < 1.4 then return false end
  if d < 2.6 then return R.warm[5] end
  local depth = 2.5 + up * 11
  if d < 2.6 + depth then
    local crack = (x * 5 + floor(y / 3) * 7) % 11 == 0
    return tone(R.warm, (crack and .2 or .46) * (1 - (d - 2.6) / depth) + .02, x, y, .5)
  end
end)

-- Walls: the block seen from above, and the face that shows where a room lies below it.

local FACE = 13
local function mortar(ramp, w, h, from, rough)
  rect(0, from, T, T - from, ramp[1])
  local j = 0
  for y = from, T - 1, h do
    for i = -1, T // w do
      local x, m = i * w + (j % 2) * (w // 2), .44 + rnd(-1, 2) * .05
      for b = 0, h - 2 do for a = 0, w - 2 do
        local xx, yy = x + a, y + b
        local corner = rough and (a == 0 or a == w - 2) and (b == 0 or b == h - 2)
        if xx >= 0 and xx < T and yy < T and not corner then
          px(xx, yy, b == 0 and tone(ramp, m + .2, xx, yy, .1) or b == h - 2 and tone(ramp, m - .16, xx, yy, .1) or tone(ramp, m, xx, yy, .12))
        end
      end end
      if x >= 0 and x < T and rnd(1, 3) == 1 then px(x + rnd(2, w - 4), min(31, y + rnd(2, h - 3)), ramp[2]) end
    end
    j = j + 1
  end
end
local function foot() for x = 0, T - 1 do px(x, 30, INK, 70); px(x, 31, INK, 130) end end
local function lip(ramp) rect(0, FACE - 2, T, 1, ramp[6]); rect(0, FACE - 1, T, 1, ramp[4]); rect(0, FACE, T, 1, INK) end
local function rimmed(ramp)
  return function(d)
    if d < 1 then return INK end
    if d < 2 then return ramp[6] end
    if d < 3 then return ramp[5] end
    if d < 4 then return ramp[2] end
  end
end

joined("stone_wall", function()
  rect(0, 0, T, T, R.warm[3])
  for _, s in ipairs { { 0, 0, 11, 9 }, { 12, 0, 19, 6 }, { 12, 7, 9, 10 }, { 22, 7, 9, 10 }, { 0, 10, 11, 10 }, { 12, 18, 13, 6 }, { 0, 21, 11, 10 }, { 12, 25, 19, 6 }, { 26, 18, 5, 6 } } do
    rect(s[1], s[2], s[3], s[4], ({ 0x64574f, 0x5f534c, 0x6a5d54 })[rnd(1, 3)]); rect(s[1], s[2], s[3], 1, 0x75675c)
  end
end, 2, 0, rimmed(R.warm))
add("stone_wall:face", function() mortar(R.warm, 11, 6, FACE + 1, true); lip(R.warm); foot() end)
joined("castle_wall", function()
  rect(0, 0, T, T, R.slate[2])
  for j = 0, 1 do for i = 0, 1 do rect(i * 16, j * 16, 15, 15, (i + j) % 2 == 0 and 0x56617a or 0x505b73); rect(i * 16, j * 16, 15, 1, R.slate[4]); rect(i * 16, j * 16, 1, 15, 0x5f6b82) end end
end, 2, 0, rimmed(R.slate))
add("castle_wall:face", function() mortar(R.slate, 16, 9, FACE + 1); lip(R.slate); foot() end)
joined("wood_wall", function()
  for i = 0, 3 do rect(i * 8, 0, 8, T, i % 2 == 0 and 0x5f3a22 or 0x593620); rect(i * 8, 0, 1, T, 0x74482b); rect(i * 8 + 7, 0, 1, T, R.wood[1]); rect(i * 8 + 3, rnd(2, 20), 1, rnd(4, 8), R.wood[2]) end
end, 2, 0, rimmed(R.wood))
add("wood_wall:face", function()
  for i = 0, 3 do
    post(i * 8, FACE + 1, 7, T - FACE - 1, R.wood, .25, .72); rect(i * 8 + 7, FACE + 1, 1, T - FACE - 1, R.wood[1])
    px(i * 8 + 3, 20 + i % 3 * 2, R.wood[1]); px(i * 8 + 3, 21 + i % 3 * 2, R.wood[1])
  end
  rect(0, 16, T, 3, R.wood[3]); rect(0, 16, T, 1, R.wood[5]); rect(0, 18, T, 1, R.wood[1])
  for i = 0, 3 do px(i * 8 + 3, 17, R.iron[4]) end
  lip(R.wood); foot()
end)
joined("cave_wall", function()
  rect(0, 0, T, T, 0x2d2628)
  patches(5, 7, 0x352c2d); patches(4, 5, 0x262023)
  for _, p in ipairs { { 6, 8 }, { 21, 5 }, { 14, 19 }, { 26, 23 } } do line(p[1], p[2], p[1] + 5, p[2] - 2, R.cave[3]) end
end, 8, 1.6, function(d, up, down)
  if d < 1 then return R.cave[1] end
  if d < 2.4 then return R.cave[6] end
  if d < 4 then return R.cave[4] end
  if d < 5.5 then return R.cave[3] end
end)
add("cave_wall:face", function()
  rect(0, FACE, T, T - FACE, R.cave[2])
  for i, p in ipairs { { 4, 24, 6, 8 }, { 14, 22, 6, 7 }, { 25, 25, 7, 8 }, { 19, 29, 5, 4 }, { 32, 20, 5, 6 }, { 0, 20, 5, 6 }, { 9, 29, 4, 4 } } do ball(p[1], p[2], p[3], p[4], R.cave, .12, i % 2 == 0 and .82 or .72) end
  for x = 0, T - 1 do
    local y = FACE - 1 + floor(wave(x, 1.6) + .5)
    for k = 8, y - 1 do px(x, k, 0x2d2628) end
    px(x, y - 2, R.cave[6]); px(x, y - 1, R.cave[5]); px(x, y, R.cave[1])
  end
  foot()
end)
add("end:w", function() rect(0, 2, 1, 30, INK); rect(1, FACE + 1, 1, 18, 0xffffff); for y = FACE + 1, 31 do clear(1, y); px(1, y, 0xffffff, 40) end end)
add("end:e", function() rect(31, 2, 1, 30, INK); for y = FACE + 1, 31 do px(30, y, INK, 90); px(29, y, INK, 45) end end)
add("shadow:n", function() for y = 0, 8 do for x = 0, T - 1 do px(x, y, INK, y < 3 and 120 or y < 6 and 80 or 40) end end end)
add("shadow:w", function() for x = 0, 6 do for y = 0, T - 1 do px(x, y, INK, x < 2 and 100 or x < 4 and 65 or 32) end end end)

-- What the player knows ends in the dark of the table.
joined("fog", function() end, 14, 1.5, function(d, up, down, x, y)
  local v = 1 - d / 13 + (BAYER[y // 2 % 2 + 1][x // 2 % 2 + 1] - .375) * .22
  if v <= .12 then return nil end
  return 0x0a1612, floor(min(1, v * v * 1.25) * 255)
end)

-- Things ---------------------------------------------------------------

local function door(lock)
  rect(4, 5, 24, 27, R.stone[2]); rect(4, 5, 24, 1, R.stone[5]); rect(4, 6, 2, 26, R.stone[4]); rect(26, 6, 2, 26, R.stone[3])
  clear(4, 5); clear(27, 5)
  planks(7, 8, 18, 24, 3, R.wood, 4); rect(7, 7, 18, 1, INK); rect(6, 7, 1, 25, INK); rect(25, 7, 1, 25, INK)
  for _, y in ipairs { 11, 25 } do rect(7, y, 18, 3, R.iron[2]); rect(7, y, 18, 1, R.iron[4]); for i = 0, 2 do px(9 + i * 6, y + 1, R.iron[5]) end end
  if lock then
    frame(12, 15, 8, 5, R.iron[4]); rect(12, 15, 8, 1, R.iron[6]); box(10, 18, 12, 7, R.brass, 3); rect(15, 20, 2, 3, INK)
  else ball(21.5, 20, 2, 2, R.brass, .3, 1) end
end
thing("door", function() door(false) end)
thing("locked_door", function() door(true) end)
local function door_side(lock)
  rect(5, 0, 22, 3, R.stone[3]); rect(5, 2, 22, 1, R.stone[1]); rect(5, 29, 22, 3, R.stone[4]); rect(5, 29, 22, 1, R.stone[6])
  box(12, 3, 8, 26, R.wood, 4); rect(15, 4, 1, 24, R.wood[2])
  for _, y in ipairs { 7, 22 } do rect(12, y, 8, 3, R.iron[2]); rect(12, y, 8, 1, R.iron[4]) end
  if lock then box(10, 13, 12, 7, R.brass, 3); rect(15, 15, 2, 3, INK) else ball(20.5, 16, 2, 2, R.brass, .3, 1) end
end
thing("door:side", function() door_side(false) end)
thing("locked_door:side", function() door_side(true) end)
thing("stairs", function()
  rect(3, 2, 26, 29, INK)
  for i = 0, 5 do
    local y, v = 2 + i * 5, .88 - i * .13
    for x = 5, 26 do for b = 0, 3 do px(x, y + b, tone(R.stone, b == 0 and v + .15 or v, x, y + b, .15)) end end
  end
  for _, x in ipairs { 2, 27 } do post(x, 1, 3, 30, R.stone, .3, .9); rect(x, 1, 3, 1, R.stone[6]) end
end)

local function crown(blobs, ramp)
  for _, b in ipairs(blobs) do oval(b[1], b[2] + 1.6, b[3], b[4], ramp[1]) end
  for _, b in ipairs(blobs) do ball(b[1], b[2], b[3], b[4], ramp, .12, b[5] or .78) end
  for _, b in ipairs(blobs) do
    for _ = 1, floor(b[3] * 1.6) do
      local x, y = floor(b[1] + (rnd(-70, 45) / 100) * b[3]), floor(b[2] + (rnd(-75, 40) / 100) * b[4])
      px(x, y, ramp[5]); px(x + 1, y, ramp[5]); px(x, y - 1, ramp[6]); px(x + 1, y + 1, ramp[2])
    end
  end
end
local function trunk(w) post(16 - w // 2, 44, w, 15, R.wood, .1, .7); rect(16 - w // 2 - 2, 57, w + 4, 2, R.wood[2]); px(16 - w // 2 - 3, 58, R.wood[2]) end
thing("tree", function()
  trunk(5)
  crown({ { 9, 34, 8, 8 }, { 23, 33, 8.5, 8.5 }, { 16, 39, 9, 7, .62 }, { 11, 23, 8, 8 }, { 21, 22, 8, 8.5 }, { 16, 16, 8, 8, .9 } }, R.leaf)
end, { 17, 57, 13, 5 }, true)
thing("tree:1", function()
  trunk(5)
  crown({ { 10, 37, 9, 7, .64 }, { 23, 36, 8, 8 }, { 15, 28, 11, 9 }, { 20, 22, 8, 7.5, .92 }, { 9, 26, 6, 6 } }, R.leaf)
  for _, p in ipairs { { 9, 33 }, { 22, 30 }, { 15, 23 }, { 25, 38 } } do ball(p[1], p[2], 1.8, 1.8, R.red, .4, 1) end
end, { 17, 57, 13, 5 }, true)
thing("tree:2", function()
  trunk(4)
  for i = 0, 3 do
    local top, w, base = 6 + i * 9, 6 + i * 2.7, 24 + i * 9
    for y = top, base do
      local k = (y - top) / (base - top)
      local r = 1 + w * k + (y % 3 == 0 and 1 or 0)
      for x = floor(16 - r), floor(15 + r) do
        px(x, y, tone(R.pine, .72 - (x - 16 + r) / (2 * r) * .5 - k * .12 + (y % 4 == 0 and .1 or 0), x, y, .5))
      end
    end
    for x = floor(16 - w), floor(15 + w) do px(x, base + 1, R.pine[1]) end
  end
end, { 17, 57, 12, 5 }, true)
thing("bush", function()
  crown({ { 9, 21, 7, 6.5 }, { 23, 21, 7, 6.5 }, { 16, 16, 8, 7.5, .92 }, { 16, 23, 8, 5, .6 } }, R.leaf)
  for _, p in ipairs { { 9, 22 }, { 17, 14 }, { 23, 20 }, { 15, 24 } } do rect(p[1], p[2], 2, 2, R.red[4]); px(p[1], p[2], R.red[6]) end
end, { 17, 27, 13, 4 })
thing("bush:1", function() crown({ { 10, 20, 7.5, 7 }, { 22, 21, 7.5, 6.5, .9 }, { 16, 24, 9, 4.5, .6 } }, R.pine) end, { 17, 27, 13, 4 })
thing("rock", function()
  ball(17, 18, 11, 10, R.stone, .05, .95); ball(9, 23, 6, 5, R.stone, .1, .9)
  line(19, 11, 21, 17, R.stone[2]); line(21, 17, 18, 22, R.stone[2]); line(20, 11, 22, 17, R.stone[5])
  rect(12, 11, 3, 1, R.leaf[4]); rect(11, 12, 5, 1, R.leaf[3]); px(14, 10, R.leaf[5])
end, { 17, 26, 14, 4 })
thing("rock:1", function() ball(12, 19, 9, 9, R.stone, .05, .95); ball(23, 22, 7, 6, R.stone, .1, .85); line(12, 12, 14, 19, R.stone[2]); line(14, 19, 12, 24, R.stone[2]) end, { 17, 26, 14, 4 })
thing("rubble", function()
  for _, p in ipairs { { 22, 9, 5, 4 }, { 8, 12, 5, 4 }, { 15, 17, 6, 5 }, { 7, 23, 5, 4 }, { 24, 21, 6, 5 }, { 16, 26, 4, 3 } } do ball(p[1], p[2], p[3], p[4], R.warm, .15, 1) end
  box(17, 12, 8, 5, R.warm, 4); box(3, 17, 8, 5, R.warm, 3)
end, { 16, 21, 15, 8 })

-- The front edge of a joined table shows its thickness.
joined("table", function()
  for j = 0, 3 do
    local y = j * 8
    rect(0, y, T, 8, ({ 0x96623a, 0x8f5c35, 0x996640, 0x925f38 })[j + 1]); rect(0, y, T, 1, 0xa8744a); rect(0, y + 7, T, 1, 0x6d4327)
    for _ = 1, 2 do local x = rnd(0, 22); rect(x, y + rnd(2, 5), rnd(4, 8), 1, 0x7f5030) end
  end
end, 4, 0, function(d, up, down, x, y)
  if d < 2 then return false end
  if d < 3 then return INK end
  if down > .6 then
    if d < 4 then return R.wood[1] elseif d < 6.5 then return R.wood[2] elseif d < 7.5 then return R.wood[6] end
  elseif d < 4 then return R.wood[6] elseif d < 5 then return R.wood[3] end
end)
add("table:1", function()
  ball(12, 14, 5, 4, R.paper, .5, 1); oval(12, 14, 3, 2.2, R.paper[4]); ball(12, 13.6, 2.4, 1.6, R.earth, .4, 1)
  post(21, 10, 4, 7, R.iron, .3, 1); oval(23, 10.5, 2, 1, R.earth[2])
end)
add("table:2", function() candle(15, 11, 6); rect(12, 17, 8, 1, R.brass[4]); rect(13, 18, 6, 1, R.brass[2]); rect(20, 13, 5, 4, R.paper[5]); rect(21, 14, 3, 1, R.paper[2]) end)
add("table:3", function() post(9, 9, 5, 7, R.wood, .4, 1); rect(9, 11, 5, 1, R.iron[3]); rect(9, 8, 5, 1, R.paper[6]); post(20, 11, 4, 8, R.leaf, .1, .8); rect(21, 8, 2, 3, R.leaf[3]) end)
thing("chair", function()
  post(9, 5, 2, 22, R.wood, .3, .8); post(21, 5, 2, 22, R.wood, .3, .8)
  box(9, 5, 14, 4, R.wood, 4); rect(13, 9, 2, 7, R.wood[3]); rect(17, 9, 2, 7, R.wood[3])
  box(8, 15, 16, 7, R.wood, 5); rect(8, 21, 16, 2, R.wood[2]); post(8, 23, 3, 5, R.wood, .2, .6); post(21, 23, 3, 5, R.wood, .2, .6)
end, { 17, 27, 10, 3 })
thing("bed", function()
  box(4, 1, 24, 30, R.wood, 3); box(4, 1, 24, 4, R.wood, 4); rect(6, 5, 20, 22, R.paper[5])
  box(8, 6, 16, 7, R.snow, 4); rect(9, 11, 14, 1, R.snow[2]); rect(6, 13, 20, 1, R.paper[3])
  for y = 14, 27 do for x = 6, 25 do px(x, y, tone(R.red, .52 + sin((x + y * .4) * .8) * .09 - (x - 6) * .008, x, y, .4)) end end
  rect(6, 14, 20, 3, R.red[5]); rect(6, 17, 20, 1, R.red[1]); for i = 0, 4 do px(8 + i * 4, 15, R.brass[5]) end
  box(4, 28, 24, 3, R.wood, 4)
end, { 17, 28, 14, 4 })
thing("bed:long", function()
  box(3, 6, 26, 56, R.wood, 3); box(3, 6, 26, 6, R.wood, 4); rect(5, 12, 22, 46, R.paper[5])
  box(7, 13, 18, 11, R.snow, 4); rect(8, 21, 16, 2, R.snow[2]); rect(5, 25, 22, 1, R.paper[3])
  for y = 26, 57 do for x = 5, 26 do px(x, y, tone(R.red, .52 + sin((x + y * .4) * .8) * .09 - (x - 5) * .008, x, y, .4)) end end
  rect(5, 26, 22, 5, R.red[5]); rect(5, 31, 22, 1, R.red[1]); for i = 0, 5 do px(7 + i * 4, 28, R.brass[5]) end
  box(3, 57, 26, 5, R.wood, 4)
end, { 17, 59, 15, 4 }, true)
thing("chest", function()
  box(4, 16, 24, 12, R.wood, 3); planks(5, 17, 22, 10, 4, R.wood, 3)
  for y = 7, 15 do local k = y == 7 and 2 or y == 8 and 1 or 0; for x = 4 + k, 27 - k do px(x, y, tone(R.wood, .85 - (y - 7) * .06, x, y, .3)) end end
  rect(4, 16, 24, 1, INK)
  for _, x in ipairs { 7, 22 } do rect(x, 7, 3, 21, R.brass[3]); rect(x, 7, 1, 21, R.brass[5]); rect(x + 2, 8, 1, 20, R.brass[1]) end
  rect(4, 26, 24, 2, R.brass[2]); rect(4, 26, 24, 1, R.brass[4]); box(13, 13, 6, 7, R.brass, 4); rect(15, 16, 2, 2, INK)
end, { 17, 27, 14, 4 })
thing("barrel", function()
  post(6, 9, 20, 16, R.wood, .1, .85); post(8, 5, 16, 24, R.wood, .1, .85)
  for _, x in ipairs { 11, 15, 20 } do rect(x, 7, 1, 20, R.wood[2]) end
  for _, y in ipairs { 10, 21 } do post(6, y, 20, 3, R.iron, .1, 1); rect(6, y + 2, 20, 1, R.iron[1]) end
  oval(16, 6, 8, 3.2, R.wood[1]); oval(16, 5.6, 7, 2.4, R.wood[5]); line(11, 5, 21, 5, R.wood[4]); line(12, 7, 20, 7, R.wood[4])
end, { 17, 27, 11, 4 })
thing("crate", function()
  box(4, 5, 24, 7, R.wood, 5); rect(5, 8, 22, 1, R.wood[3]); rect(4, 11, 24, 1, INK)
  box(4, 12, 24, 16, R.wood, 3); planks(6, 14, 20, 12, 4, R.wood, 3)
  line(7, 24, 23, 14, R.wood[5], 2); line(7, 26, 24, 16, R.wood[1])
  frame(4, 12, 24, 16, R.wood[4]); frame(5, 13, 22, 14, R.wood[5]); rect(4, 27, 24, 1, R.wood[1])
  for _, p in ipairs { { 5, 13 }, { 26, 13 }, { 5, 26 }, { 26, 26 } } do px(p[1], p[2], R.iron[5]) end
end, { 17, 27, 14, 4 })
local BOOKS = { R.red, R.sea, R.leaf, R.brass, R.violet, R.warm }
thing("bookshelf", function()
  box(2, 18, 28, 6, R.wood, 5); rect(2, 23, 28, 1, INK); box(2, 24, 28, 38, R.wood, 3)
  for s = 0, 3 do
    local y, x = 26 + s * 9, 4
    rect(4, y, 24, 7, R.wood[1])
    while x < 26 do
      local w, h, ramp = rnd(2, 3), rnd(5, 7), BOOKS[rnd(1, #BOOKS)]
      if rnd(1, 9) == 1 then x = x + 2 else
        rect(x, y + 7 - h, min(w, 28 - x), h, ramp[4]); rect(x, y + 7 - h, 1, h, ramp[5]); px(x + 1, y + 9 - h, R.paper[5]); x = x + w
      end
    end
    rect(4, y + 7, 24, 1, R.wood[5]); rect(4, y + 8, 24, 1, R.wood[2])
  end
end, { 17, 60, 15, 4 }, true)
thing("fireplace", function()
  box(8, 4, 16, 18, R.warm, 4)
  for j = 0, 2 do rect(8, 9 + j * 5, 16, 1, R.warm[2]); rect(12 + (j % 2) * 5, 5 + j * 5, 1, 4, R.warm[2]) end
  box(2, 22, 28, 40, R.warm, 4)
  for j = 0, 6 do rect(2, 27 + j * 5, 28, 1, R.warm[2]); for i = 0, 3 do rect(2 + i * 8 + (j % 2) * 4, 28 + j * 5, 1, 4, R.warm[2]) end end
  box(1, 27, 30, 5, R.wood, 4); rect(1, 32, 30, 1, INK)
  candle(5, 21, 6); ball(24, 24, 2.4, 3, R.sea, .3, 1)
  rect(7, 38, 18, 24, INK); rect(8, 36, 16, 2, INK); rect(10, 35, 12, 1, INK)
  rect(8, 56, 16, 5, 0x3a1518); line(9, 58, 22, 56, R.wood[3], 3); line(9, 56, 22, 58, R.wood[4], 3)
  flame(16, 57, 13, 17); rect(2, 61, 28, 2, R.warm[5])
end, { 17, 61, 15, 3 }, true)
thing("campfire", function()
  for a = 0, 9 do ball(16 + 11.5 * math.cos(a * pi / 5), 22 + 6.5 * sin(a * pi / 5), 3, 2.6, R.stone, .15, .95) end
  oval(16, 22, 8, 4, 0x3a1518); line(8, 24, 21, 19, R.wood[3], 3); line(9, 19, 22, 24, R.wood[4], 3)
  flame(16, 23, 12, 19); px(22, 6, R.fire[3]); px(10, 8, R.fire[4]); px(20, 3, R.fire[4])
end, { 16, 24, 15, 7 })
thing("well", function()
  ball(16, 50, 13, 10, R.stone, .1, .9); oval(16, 47, 13, 8, R.stone[6]); oval(16, 47.5, 12, 7, R.stone[4]); oval(16, 47.5, 9, 5, INK); oval(16, 49, 7, 3, R.sea[3]); rect(12, 49, 4, 1, R.sea[5])
  for i = 0, 5 do rect(5 + i * 4, 54 + ({ 0, 2, 3, 3, 2, 0 })[i + 1], 1, 3, R.stone[2]) end
  post(3, 24, 3, 24, R.wood, .2, .8); post(26, 24, 3, 24, R.wood, .2, .8); rect(6, 33, 20, 2, R.wood[3]); rect(6, 33, 20, 1, R.wood[5])
  line(16, 35, 16, 43, R.cloth[5]); post(14, 42, 5, 5, R.wood, .3, .9)
  for y = 14, 26 do local r = 3 + (y - 14); for x = 16 - r, 15 + r do px(x, y, (y - 14) % 4 == 3 and R.red[1] or tone(R.red, .62 - (x - 16 + r) / (2 * r) * .35, x, y, .3)) end end
end, { 17, 58, 14, 4 }, true)
thing("statue", function()
  box(5, 52, 22, 9, R.stone, 3); box(3, 59, 26, 3, R.stone, 4); box(8, 48, 16, 5, R.stone, 4)
  post(10, 28, 12, 20, R.stone, .15, .95); for i = 0, 2 do line(12 + i * 3, 36, 11 + i * 4, 47, R.stone[2]) end
  ball(16, 28, 7, 4, R.stone, .3, 1); post(8, 28, 3, 10, R.stone, .3, .9); post(21, 28, 3, 9, R.stone, .2, .7)
  ball(16, 20.5, 4.5, 5.5, R.stone, .25, 1); ball(16, 17.5, 5.4, 4, R.stone, .3, 1); rect(12, 20, 8, 1, R.stone[2]); rect(15, 21, 2, 4, R.stone[2]); rect(15, 13, 2, 3, R.stone[5])
  post(24, 14, 2, 38, R.stone, .5, 1); rect(22, 38, 6, 2, R.stone[4]); rect(24, 12, 2, 2, R.stone[6])
  rect(6, 53, 3, 1, R.leaf[4]); rect(5, 54, 2, 3, R.leaf[3]); rect(8, 48, 4, 1, R.leaf[4])
end, { 17, 60, 15, 4 }, true)
thing("altar", function()
  box(5, 14, 22, 15, R.stone, 3); for _, x in ipairs { 7, 23 } do rect(x, 15, 1, 13, R.stone[2]) end
  box(2, 8, 28, 7, R.stone, 5); rect(2, 28, 28, 2, R.stone[4])
  for y = 8, 26 do for x = 11, 20 do px(x, y, tone(R.red, .55 - (y > 14 and .08 or 0), x, y, .2)) end end
  rect(11, 8, 1, 19, R.brass[4]); rect(20, 8, 1, 19, R.brass[4]); rect(11, 26, 10, 1, R.brass[4]); rect(15, 17, 2, 7, R.brass[5]); rect(13, 19, 6, 2, R.brass[5])
  candle(5, 5, 5); candle(25, 5, 5); ball(16, 8, 3, 2, R.brass, .3, 1)
end, { 17, 28, 15, 4 })
thing("lantern", function()
  post(14, 30, 4, 30, R.iron, .1, .8); box(10, 58, 12, 4, R.stone, 4); rect(13, 34, 6, 1, R.iron[4])
  box(10, 15, 12, 15, R.brass, 2); rect(12, 17, 8, 11, R.fire[5]); rect(13, 19, 6, 8, R.fire[6]); rect(15, 17, 1, 11, R.brass[2]); rect(12, 22, 8, 1, R.brass[2])
  rect(9, 14, 14, 2, R.brass[3]); rect(9, 14, 14, 1, R.brass[5]); rect(11, 12, 10, 2, R.brass[3]); rect(14, 10, 4, 2, R.brass[4])
end, { 17, 60, 9, 3 }, true)
thing("tent", function()
  for y = 18, 60 do
    local w = floor((y - 16) * .34)
    for x = 16 - w, 15 + w do
      local left = x < 16
      px(x, y, tone(R.cloth, (left and .8 or .5) - ((x + y) % 9 == 0 and .15 or 0) - (y - 18) * .003, x, y, .25))
    end
    if y > 34 then local o = floor((y - 33) * .19); for x = 16 - o, 15 + o do px(x, y, INK) end; px(16 - o - 1, y, R.cloth[6]); px(16 + o, y, R.cloth[2]) end
    if y == 50 then for x = 16 - w, 15 + w do if abs(x - 15.5) > (y - 33) * .19 + 1 then rect(x, y, 1, 2, R.red[3]) end end end
  end
  rect(15, 9, 2, 10, R.wood[4]); rect(17, 9, 7, 4, R.red[4]); rect(17, 9, 7, 1, R.red[5]); clear(23, 11)
end, { 16, 60, 16, 4 }, true)
thing("trapdoor", function()
  box(3, 4, 26, 25, R.stone, 3); rect(5, 6, 22, 21, INK); planks(6, 7, 20, 19, 4, R.wood, 4)
  for _, y in ipairs { 10, 21 } do rect(6, y, 20, 2, R.iron[2]); rect(6, y, 20, 1, R.iron[4]) end
  frame(18, 14, 6, 6, R.iron[5]); frame(19, 15, 4, 4, R.iron[2])
end)

-- Bag: things the rules know -------------------------------------------

icon("chain_mail", function()
  for y = 5, 28 do
    local l, r = 9, 22
    if y < 15 then l, r = 4, 27 end
    if y == 5 then l, r = 7, 24 end
    for x = l, r do
      if not (y > 9 and y < 15 and (x == 9 or x == 22)) then
        local v = .62 - (x - 4) * .016 - (y - 5) * .006
        px(x, y, tone(R.iron, ((x + y % 2 * 2) % 4 == 0 and y % 2 == 0) and v - .32 or ((x + y % 2 * 2) % 4 == 1 and v + .22 or v), x, y, .1))
      end
    end
  end
  for x = 13, 18 do rect(x, 5, 1, (x == 13 or x == 18) and 2 or 4, INK) end
  rect(9, 20, 14, 3, R.wood[3]); rect(9, 20, 14, 1, R.wood[5]); box(14, 19, 5, 5, R.brass, 4); rect(16, 21, 1, 1, INK)
  for x = 9, 22, 3 do clear(x, 28) end
  rect(4, 14, 5, 1, R.brass[3]); rect(23, 14, 5, 1, R.brass[3])
end)
local function blade(x, y, n, w)
  for i = 0, n do
    for k = 0, w - 1 do px(x + i + k, y - i, ({ R.iron[6], R.iron[5], R.iron[3], R.iron[4], R.iron[2] })[k + 1]); px(x + i + k, y - i - 1, ({ R.iron[6], R.iron[5], R.iron[3], R.iron[4], R.iron[2] })[k + 1]) end
  end
end
icon("greatsword", function()
  blade(9, 21, 15, 4); px(26, 5, R.iron[6]); px(27, 4, R.iron[6]); px(26, 4, R.iron[6]); px(28, 3, R.iron[6]); px(27, 3, R.iron[6])
  line(4, 16, 14, 26, R.brass[2], 3); line(4, 16, 14, 26, R.brass[4], 2); ball(5, 17, 2, 2, R.brass, .3, 1); ball(15, 27, 2, 2, R.brass, .3, 1)
  line(4, 26, 8, 22, R.red[3], 2); px(5, 26, R.red[5]); px(7, 24, R.red[5]); ball(4, 28, 2.4, 2.4, R.brass, .2, 1)
end)
icon("flail", function()
  line(4, 26, 15, 15, R.wood[3], 3); line(4, 26, 15, 15, R.wood[5]); box(14, 12, 5, 5, R.iron, 3); rect(4, 26, 4, 3, R.brass[3]); px(4, 26, R.brass[5])
  for i, p in ipairs { { 18, 9 }, { 20, 6 }, { 23, 6 }, { 25, 9 } } do frame(p[1], p[2], 3, 3, R.iron[i % 2 == 0 and 5 or 4]) end
  for _, p in ipairs { { 24, 11 }, { 24, 26 }, { 17, 18 }, { 31, 18 }, { 20, 14 }, { 28, 14 }, { 20, 23 }, { 28, 23 } } do ball(p[1], p[2], 1.4, 1.4, R.iron, .5, 1) end
  ball(24, 19, 6, 6, R.iron, .05, 1)
end)
icon("javelin", function()
  for k = 0, 2 do
    local x, y = k * 4, k * 3
    line(2 + x, 24 + y, 18 + x, 8 + y, R.wood[2], 2); line(2 + x, 23 + y, 18 + x, 7 + y, R.wood[5])
    for i = 0, 4 do px(19 + x + i, 6 + y - i, R.iron[6]); px(20 + x + i, 6 + y - i, R.iron[4]); px(19 + x + i, 5 + y - i, R.iron[5]) end
    rect(16 + x, 9 + y, 2, 2, R.red[4]); px(16 + x, 9 + y, R.red[6])
  end
end)
icon("dungeoneers_pack", function()
  ball(16, 7, 10, 4, R.leaf, .15, .95); oval(7.5, 7, 2, 3.4, R.leaf[6]); oval(7.5, 7, 1, 2, R.leaf[2])
  for y = 10, 28 do for x = (y > 26 and 7 or 6), (y > 26 and 24 or 25) do px(x, y, tone(R.wood, .74 - (x - 6) * .016 - (y - 10) * .01, x, y, .3)) end end
  for y = 10, 18 do for x = 7, 24 do if y < 18 or (x > 8 and x < 23) then px(x, y, tone(R.wood, .55 - (x - 6) * .014, x, y, .3)) end end end
  rect(8, 18, 16, 1, R.wood[1]); rect(15, 10, 3, 11, R.wood[1]); box(14, 18, 5, 4, R.brass, 4); rect(16, 20, 1, 1, INK)
  box(9, 22, 14, 5, R.wood, 4); rect(9, 24, 14, 1, R.wood[2]); post(25, 12, 3, 13, R.wood, .4, 1); flame(27, 11, 4, 6)
  for i = 0, 2 do frame(2, 14 + i * 3, 4, 4, R.cloth[5]) end
end)
local function coin(x, y, r)
  oval(x, y + 2, r, r * .6, R.brass[1]); oval(x, y + 1, r, r * .6, R.brass[2]); ball(x, y, r, r * .6, R.brass, .45, .95)
  oval(x, y, r * .55, r * .3, R.brass[3]); rect(floor(x - 1), floor(y - 1), 2, 1, R.brass[6])
end
icon("gold", function() for _, p in ipairs { { 22, 24 }, { 9, 25 }, { 22, 21 }, { 15, 21 }, { 22, 18 }, { 9, 21 }, { 14, 15 }, { 22, 14 } } do coin(p[1], p[2], 6) end; px(18, 6, R.brass[6]); rect(18, 5, 1, 3, R.brass[6]); rect(17, 6, 3, 1, R.brass[6]) end)

icon("ui:heart", function()
  ball(11, 12, 6.5, 6.5, R.red, .3, 1); ball(21, 12, 6.5, 6.5, R.red, .2, .8)
  for y = 13, 27 do local w = (27 - y) * .82 + .6; for x = floor(16 - w), floor(15 + w) do if not filled(x, y) or y > 14 then px(x, y, tone(R.red, .66 - (x - 6) * .014 - (y - 13) * .012, x, y, .3)) end end end
  rect(8, 8, 3, 2, R.red[6]); px(7, 10, R.red[6])
end)

icon("ui:laurel", function()
  for k = 0, 1 do
    local side = k == 0 and -1 or 1
    for i = 0, 7 do
      local t = .35 + i * .3
      local x, y = 16 + side * 10.5 * sin(t), 17 + 10.5 * math.cos(t)
      ball(x + side * 1.4, y, 2.6, 1.9, R.leaf, .35, 1); ball(x - side * 1.6, y - 1, 1.8, 1.5, R.leaf, .2, .8)
    end
  end
  line(9, 16, 14, 21, R.brass[5], 3); line(14, 21, 23, 11, R.brass[5], 3); line(9, 18, 14, 23, R.brass[3]); line(15, 23, 24, 13, R.brass[3])
end)
icon("ui:star", function()
  for y = 0, 31 do for x = 0, 31 do
    local dx, dy = x + .5 - 16, y + .5 - 17
    local a, d = math.atan(dx, -dy), math.sqrt(dx * dx + dy * dy)
    local u = abs(((a / (2 * pi) * 5 + .5) % 1) - .5) * 2
    if d <= 14 - u * 8 then px(x, y, tone(R.brass, .85 - (dx + dy) * .02 - u * .12, x, y, .3)) end
  end end
end)

-- Bag: pictures the DM picks for story items ---------------------------

icon("thing_bundle", function()
  ball(16, 21, 11, 8.5, R.sea, .1, .9); line(10, 18, 13, 27, R.sea[2]); line(22, 17, 19, 27, R.sea[2]); line(15, 17, 16, 26, R.sea[2])
  line(12, 12, 7, 6, R.sea[4], 4); line(17, 12, 22, 5, R.sea[4], 4); line(7, 6, 12, 12, R.sea[6]); line(25, 6, 20, 13, R.sea[2])
  box(11, 11, 11, 4, R.brass, 4)
end)
icon("thing_key", function()
  for a = 0, 47 do local t = a * pi / 24; for r = 4, 6 do px(10 + r * math.cos(t), 10 + r * sin(t), tone(R.brass, .75 - (math.cos(t) + sin(t)) * .22, r, a, .1)) end end
  line(14, 14, 26, 26, R.brass[2], 3); line(14, 14, 26, 26, R.brass[5], 2); line(22, 26, 24, 24, R.brass[4], 3); line(18, 23, 20, 21, R.brass[3], 3); rect(9, 9, 2, 2, INK); clear(9, 9); clear(10, 9); clear(9, 10); clear(10, 10)
end)
icon("thing_letter", function()
  box(4, 8, 24, 17, R.paper, 5); line(5, 9, 16, 18, R.paper[2]); line(16, 18, 27, 9, R.paper[2]); line(5, 24, 12, 16, R.paper[3]); line(27, 24, 20, 16, R.paper[3])
  ball(16, 18, 4, 4, R.red, .2, 1); px(16, 18, R.red[2]); px(15, 17, R.red[2]); px(17, 17, R.red[2]); px(16, 16, R.red[2])
end)
icon("thing_scroll", function()
  for y = 7, 26 do for x = 7, 24 do px(x, y, tone(R.paper, .8 - (x - 7) * .01, x, y, .3)) end end
  for i = 0, 4 do rect(10, 11 + i * 3, ({ 12, 10, 12, 8, 6 })[i + 1], 1, R.paper[2]) end
  for _, y in ipairs { 4, 25 } do for x = 4, 27 do for b = 0, 3 do px(x, y + b, tone(R.paper, .95 - b * .2, x, y + b, .2)) end end; rect(4, y, 1, 4, R.paper[1]); rect(27, y, 1, 4, R.paper[1]) end
  ball(21, 22, 2.4, 2.4, R.red, .3, 1)
end)
icon("thing_book", function()
  rect(8, 23, 19, 4, R.paper[5]); rect(8, 24, 19, 1, R.paper[3]); rect(8, 26, 19, 1, R.paper[3])
  for y = 4, 22 do for x = 6, 25 do px(x, y, tone(R.violet, .58 - (x - 6) * .008 - (y - 4) * .006, x, y, .3)) end end
  rect(6, 4, 3, 23, R.violet[2]); rect(6, 4, 1, 23, R.violet[4]); rect(8, 27, 18, 1, R.violet[2]); frame(10, 6, 14, 15, R.brass[3])
  for a = -4, 4 do for b = -4, 4 do if abs(a) + abs(b) <= 4 then px(17 + a, 13 + b, tone(R.brass, .7 - (a + b) * .06, a + 8, b + 8, .2)) end end end; px(17, 13, R.red[4])
end)
icon("thing_map", function()
  for x = 4, 27 do
    local k, s = (x - 4) // 8, ((x - 4) // 8) % 2 == 0 and 0 or 2
    for y = 6 + s, 25 + s do px(x, y, tone(R.paper, k % 2 == 0 and .8 or .62, x, y, .25)) end
  end
  for i = 0, 5 do px(7 + i * 2, 20 - floor(sin(i) * 2), R.earth[2]) end; line(20, 13, 24, 17, R.red[3], 2); line(24, 13, 20, 17, R.red[3], 2)
  ball(9, 12, 3, 2, R.leaf, .4, .9); rect(14, 23, 6, 1, R.sea[4])
end)
icon("thing_potion", function()
  ball(16, 20, 9, 8.5, R.sea, .3, 1); for y = 18, 27 do for x = 8, 24 do local dx, dy = (x + .5 - 16) / 7.6, (y + .5 - 20) / 7.2; if dx * dx + dy * dy <= 1 then px(x, y, tone(R.red, .72 - (x - 8) * .025, x, y, .4)) end end end
  post(13, 7, 6, 6, R.sea, .4, 1); box(12, 11, 8, 2, R.brass, 4); box(13, 3, 6, 5, R.wood, 5); rect(10, 16, 2, 4, R.snow[6]); px(12, 14, R.snow[6]); px(17, 22, R.red[6]); px(20, 20, R.red[6])
end)
local function ring(cx, cy, r, w, ramp)
  for y = 0, 31 do for x = 0, 31 do local dx, dy = x + .5 - cx, y + .5 - cy; local d = math.sqrt(dx * dx + dy * dy); if d <= r and d > r - w then px(x, y, tone(ramp, .62 - (dx + dy) / r * .28, x, y, .3)) end end end
end
local function gem(cx, cy, r, ramp)
  for b = -r, r do for a = -r, r do if abs(a) + abs(b) <= r then px(cx + a, cy + b, a + b < -r / 2 and ramp[6] or a < 0 and (b < 0 and ramp[5] or ramp[3]) or (b < 0 and ramp[4] or ramp[2])) end end end
end
icon("thing_ring", function() ring(16, 19, 9.5, 3, R.brass); box(12, 7, 9, 4, R.brass, 4); gem(16, 6, 4, R.red) end)
icon("thing_amulet", function() ring(16, 10, 10, 1.6, R.iron); rect(0, 0, 32, 3, INK); for y = 0, 2 do for x = 0, 31 do clear(x, y) end end; ball(16, 22, 7, 7, R.brass, .25, 1); gem(16, 22, 4, R.sea) end)
icon("thing_gem", function()
  for y = 6, 27 do
    local w = y < 12 and 6 + (y - 6) or 12 - (y - 12) * .8
    for x = floor(16 - w), floor(15 + w) do
      local u = (x - 16 + w) / (2 * w)
      px(x, y, y < 12 and R.violet[u < .25 and 5 or u < .75 and 6 or 4] or R.violet[u < .28 and 4 or u < .7 and 5 or 3])
    end
  end
  line(6, 12, 25, 12, R.violet[6]); px(12, 8, 0xffffff); px(13, 8, 0xffffff); line(12, 13, 15, 26, R.violet[4]); line(20, 13, 16, 26, R.violet[3])
end)
icon("thing_coin", function() ball(16, 17, 11, 11, R.brass, .2, 1); ring(16, 17, 9, 1.4, { R.brass[1], R.brass[2], R.brass[2], R.brass[3], R.brass[3], R.brass[4] }); rect(12, 11, 8, 3, R.brass[2]); rect(14, 14, 4, 7, R.brass[2]); rect(12, 20, 8, 2, R.brass[2]); rect(12, 10, 8, 1, R.brass[6]) end)
icon("thing_pouch", function()
  ball(16, 21, 10, 8, R.wood, .15, .9); for i = 0, 3 do line(11 + i * 3, 13, 9 + i * 5, 7, R.wood[4], 2) end; line(9, 6, 24, 6, R.wood[6]); rect(11, 12, 11, 2, R.red[4]); line(21, 13, 25, 18, R.red[4]); px(25, 19, R.brass[5]); coin(12, 27, 3.5)
end)
icon("thing_blade", function() blade(13, 17, 11, 3); px(26, 4, R.iron[6]); line(9, 14, 17, 22, R.brass[2], 3); line(9, 14, 17, 22, R.brass[5]); line(6, 25, 11, 20, R.wood[3], 3); px(8, 23, R.wood[5]); ball(6, 26, 2.2, 2.2, R.brass, .3, 1) end)
icon("thing_shield", function()
  for y = 4, 28 do
    local w = y < 16 and 11 or 11 * math.sqrt(max(0, 1 - ((y - 16) / 13) ^ 2))
    for x = floor(16 - w), floor(15 + w) do
      local e = x < 16 - w + 2 or x > 13 + w or y < 6 or y > 26
      px(x, y, e and tone(R.iron, .85 - (x - 5) * .02, x, y, .2) or tone((x < 16) == (y < 15) and R.red or R.sea, .62 - (x - 5) * .01, x, y, .2))
    end
  end
  ball(16, 15, 3.4, 3.4, R.brass, .3, 1)
end)
icon("thing_torch", function() line(8, 27, 16, 16, R.wood[3], 3); line(8, 26, 16, 15, R.wood[5]); line(15, 17, 19, 12, R.cloth[3], 4); line(16, 14, 20, 16, R.cloth[1]); flame(20, 14, 10, 13) end)
icon("thing_rope", function()
  for y = 5, 28 do for x = 3, 28 do
    local dx, dy = (x + .5 - 16) / 12.5, (y + .5 - 17) / 10.5
    local d = math.sqrt(dx * dx + dy * dy)
    if d <= 1 and d > .32 then
      local turn, across = math.atan(dy, dx), (d - .32) / .68 * 3 % 1
      local twist = (turn * 9 + across * 2.4) % 1.6 < .8
      px(x, y, across < .16 and R.cloth[1] or tone(R.cloth, (twist and .82 or .58) - (dx + dy) * .12, x, y, .2))
    end
  end end
  line(22, 25, 29, 27, R.cloth[5], 2); line(22, 27, 29, 29, R.cloth[2]); rect(28, 26, 2, 3, R.red[4])
end)
icon("thing_tool", function() line(7, 26, 19, 11, R.wood[3], 3); line(7, 25, 19, 10, R.wood[5]); for i = 0, 10 do rect(12 + i, 5 + i, 6, 2, tone(R.iron, .8 - i * .05, i, 0, .2)) end; rect(12, 5, 5, 1, R.iron[6]) end)
icon("thing_food", function()
  ball(15, 20, 11, 7.5, R.pale, .2, 1); for i = 0, 2 do line(9 + i * 5, 14 + i % 2, 12 + i * 5, 18, R.pale[6], 2); line(9 + i * 5, 16 + i % 2, 12 + i * 5, 20, R.pale[2]) end
  ball(24, 24, 4.5, 4.5, R.red, .3, 1); line(24, 20, 25, 17, R.wood[3]); rect(25, 17, 3, 2, R.leaf[5])
end)
icon("thing_drink", function() post(8, 9, 14, 18, R.wood, .3, 1); for _, x in ipairs { 12, 17 } do rect(x, 10, 1, 16, R.wood[2]) end; for _, y in ipairs { 12, 22 } do post(8, y, 14, 2, R.iron, .3, 1) end; for a = 0, 4 do rect(22 + (a > 0 and a < 4 and 4 or 2), 12 + a * 2, 2, 3, R.wood[4]) end; rect(22, 12, 5, 2, R.wood[4]); rect(22, 21, 5, 2, R.wood[3]); for i = 0, 3 do ball(9.5 + i * 4, 8, 3, 3, R.paper, .6, 1) end end)
icon("thing_herb", function()
  line(16, 28, 16, 10, R.leaf[3], 2)
  for i, p in ipairs { { 10, 21 }, { 22, 19 }, { 10, 13 }, { 22, 11 }, { 16, 7 } } do line(16, p[2] + 5, p[1], p[2], R.leaf[3]); ball(p[1], p[2], 4.5, 3.2, R.leaf, .3, 1); px(p[1], p[2], R.leaf[2]) end
  rect(13, 24, 7, 3, R.red[4]); rect(13, 24, 7, 1, R.red[5])
end)
icon("thing_bone", function()
  ball(16, 13, 9.5, 9, R.paper, .3, 1); box(11, 20, 11, 7, R.paper, 5); for i = 0, 2 do rect(13 + i * 3, 22, 1, 5, R.paper[1]) end
  oval(12, 14, 2.8, 3, INK); oval(20, 14, 2.8, 3, INK); px(12, 14, R.red[4]); px(20, 14, R.red[4]); line(16, 17, 15, 19, INK); line(16, 17, 17, 19, INK)
end)
icon("thing_cloth", function()
  for y = 6, 27 do for x = 6, 25 do px(x, y, tone(R.leaf, .6 + sin((x + sin(y * .4) * 2) * .9) * .18, x, y, .5)) end end
  rect(6, 6, 20, 2, R.brass[4]); rect(6, 24, 20, 2, R.brass[4]); for x = 6, 25, 2 do clear(x, 27) end
end)
icon("thing_mask", function()
  for y = 6, 27 do local w = y < 17 and 11 or 11 - (y - 17) * .85; for x = floor(16 - w), floor(15 + w) do px(x, y, tone(R.paper, .92 - (x - 5) * .022 - (y - 6) * .006, x, y, .3)) end end
  line(8, 14, 13, 16, INK, 2); line(18, 16, 23, 14, INK, 2); line(12, 22, 16, 24, R.red[3]); line(16, 24, 20, 22, R.red[3]); rect(15, 6, 2, 6, R.red[4]); gem(16, 8, 2, R.brass); line(16, 16, 15, 20, R.paper[2])
end)
icon("thing_idol", function()
  box(8, 25, 16, 4, R.stone, 3); ball(16, 20, 7, 7, R.sea, .1, .95); ball(16, 10, 6.5, 6, R.sea, .15, 1); ball(9, 8, 2.4, 3, R.sea, .3, 1); ball(23, 8, 2.4, 3, R.sea, .3, 1)
  rect(12, 9, 3, 2, R.fire[5]); rect(18, 9, 3, 2, R.fire[5]); rect(13, 13, 7, 1, INK); gem(16, 20, 3, R.brass)
end)
icon("thing_box", function() box(5, 14, 22, 13, R.violet, 3); box(4, 9, 24, 6, R.violet, 4); rect(4, 14, 24, 1, INK); for _, x in ipairs { 4, 25 } do rect(x, 9, 3, 18, R.brass[3]); rect(x, 9, 1, 18, R.brass[5]) end; rect(4, 25, 24, 2, R.brass[3]); box(13, 12, 6, 6, R.brass, 4); gem(16, 15, 2, R.red) end)

-- Bag: what the other classes start with ----------------------------------

local function vest(ramp, y1, l, r, paint) -- something worn on the body, with short sleeves
  for y = 5, y1 do
    local a, b = l, r
    if y < 13 then a, b = 5, 26 end
    if y == 5 then a, b = 8, 23 end
    for x = a, b do if not (y > 9 and y < 13 and (x == l or x == r)) then px(x, y, paint and paint(x, y) or tone(ramp, .78 - (x - 5) * .018 - (y - 5) * .008, x, y, .3)) end end
  end
end
icon("leather_armor", function()
  vest(R.wood, 27, 9, 22); for x = 13, 18 do rect(x, 5, 1, (x == 13 or x == 18) and 2 or 4, INK) end
  line(15, 9, 15, 19, R.wood[1]); for y = 10, 18, 2 do px(14, y, R.cloth[5]); px(16, y + 1, R.cloth[5]) end
  for y = 9, 17, 4 do for _, x in ipairs { 11, 20 } do px(x, y, R.brass[6]); px(x, y + 1, R.brass[3]) end end
  for _, x in ipairs { 7, 24 } do px(x, 8, R.brass[6]); px(x, 9, R.brass[3]) end
  rect(9, 20, 14, 2, R.wood[2]); rect(9, 20, 14, 1, R.wood[3]); box(14, 19, 4, 4, R.brass, 4)
  for x = 12, 20, 4 do line(x, 23, x, 27, R.wood[1]) end; for x = 12, 20, 4 do clear(x, 27) end
end)
icon("chain_shirt", function()
  vest(R.iron, 23, 9, 22, function(x, y)
    local ringed, v = (x + y % 2 * 2) % 4, .66 - (x - 5) * .016
    return tone(R.iron, (ringed == 0 and y % 2 == 0) and v - .32 or ringed == 1 and v + .22 or v, x, y, .1)
  end)
  for x = 12, 19 do rect(x, 5, 1, (x == 12 or x == 19) and 2 or 4, INK) end; rect(12, 9, 8, 1, R.wood[4])
  rect(5, 12, 4, 1, R.wood[4]); rect(23, 12, 4, 1, R.wood[4]); for x = 10, 22, 3 do clear(x, 23) end
end)
icon("robe", function()
  for y = 5, 28 do
    local w = y < 15 and 6 or 6 + (y - 15) * .32
    for x = floor(16 - w), floor(15 + w) do px(x, y, tone(R.sea, .7 - (x - 6) * .02 + sin(x * 1.1 + y * .05) * .13, x, y, .25)) end
  end
  for y = 6, 20 do local d = (y - 6) * .42; for x = 0, y > 15 and 5 or 4 do
    px(floor(9 - d) + x - 1, y, tone(R.sea, .75 - x * .06, x, y, .3)); px(floor(22 + d) - x + 1, y, tone(R.sea, .5 - (4 - x) * .05, x, y, .3))
  end end
  rect(1, 20, 6, 1, R.brass[5]); rect(25, 20, 6, 1, R.brass[4]); rect(15, 7, 2, 22, R.brass[4]); rect(15, 7, 1, 22, R.brass[6])
  rect(11, 4, 10, 3, R.brass[4]); rect(11, 4, 10, 1, R.brass[6]); rect(14, 4, 4, 3, INK); rect(10, 16, 12, 2, R.wood[4]); line(18, 18, 19, 23, R.wood[5])
end)
icon("shield", function()
  for y = 4, 28 do
    local w = y < 15 and 11 or 11 * math.sqrt(max(0, 1 - ((y - 15) / 14) ^ 2))
    for x = floor(16 - w), floor(15 + w) do
      local rim = y < 6 or x < 16 - w + 2 or x > 14 + w - 1 or y > 26
      px(x, y, rim and tone(R.brass, .8 - (x - 5) * .02, x, y, .2) or tone(R.iron, .8 - (x - 5) * .022 - (y - 4) * .008, x, y, .25))
    end
  end
  rect(15, 6, 2, 20, R.iron[3]); rect(15, 6, 1, 20, R.iron[6]); ball(16, 14, 4, 4, R.brass, .25, 1)
  for _, p in ipairs { { 8, 8 }, { 22, 8 }, { 9, 19 }, { 21, 19 } } do px(p[1], p[2], R.brass[6]); px(p[1], p[2] + 1, R.brass[2]) end
end)
icon("shortsword", function()
  blade(11, 19, 12, 3); px(25, 6, R.iron[6]); px(26, 5, R.iron[6]); px(26, 6, R.iron[5])
  line(7, 16, 15, 24, R.brass[2], 3); line(7, 16, 15, 24, R.brass[5]); line(5, 26, 10, 21, R.wood[3], 3); px(7, 24, R.wood[6]); px(9, 22, R.wood[6]); ball(5, 27, 2.2, 2.2, R.brass, .3, 1)
end)
icon("dagger", function()
  blade(14, 16, 6, 3); px(22, 9, R.iron[6]); px(23, 8, R.iron[6]); px(23, 9, R.iron[4])
  line(11, 14, 17, 20, R.iron[2], 3); line(11, 14, 17, 20, R.iron[5]); line(7, 24, 13, 18, R.red[2], 3); for i = 0, 2 do px(8 + i * 2, 23 - i * 2, R.red[5]) end; ball(7, 25, 2, 2, R.iron, .4, 1)
end)
icon("shortbow", function()
  for i = 0, 60 do
    local t = i / 60; local u = t * 2 - 1
    local x, y = 5 + 21 * t, 26 - 21 * t; local d = (1 - u * u) * 7.5
    x, y = floor(x - d * .72), floor(y - d * .72)
    rect(x, y, 3, 2, R.wood[3]); px(x, y, R.wood[6]); px(x + 1, y, R.wood[5])
  end
  line(6, 27, 27, 6, R.cloth[6]); ball(11, 11, 2.6, 2.6, R.red, .2, .9)
  for _, p in ipairs { { 5, 26 }, { 26, 5 } } do rect(p[1], p[2], 3, 3, R.brass[4]); px(p[1], p[2], R.brass[6]) end
end)
icon("arrows", function()
  for i, x in ipairs { 11, 15, 19 } do
    local y = i == 2 and 2 or 4
    rect(x, y, 2, 12, R.wood[5]); for k = 0, 5 do rect(x - 1, y + k, 1, 1, i == 2 and R.red[5] or R.cloth[6]); rect(x + 2, y + k, 1, 1, i == 2 and R.red[3] or R.cloth[4]) end; rect(x, y, 2, 6, i == 2 and R.red[4] or R.cloth[5])
  end
  for y = 12, 29 do local w = 7 - (y - 12) * .12; for x = floor(16 - w), floor(15 + w) do px(x, y, tone(R.wood, .74 - (x - 9) * .035, x, y, .3)) end end
  rect(8, 12, 16, 3, R.brass[3]); rect(8, 12, 16, 1, R.brass[5]); rect(10, 25, 12, 2, R.brass[3]); rect(10, 25, 12, 1, R.brass[5]); line(12, 17, 19, 23, R.wood[2]); line(19, 17, 12, 23, R.wood[2])
end)
icon("quarterstaff", function()
  line(5, 27, 22, 10, R.wood[2], 3); line(5, 26, 22, 9, R.wood[4], 2); line(5, 26, 22, 9, R.wood[6])
  line(10, 21, 13, 24, R.wood[1]); rect(4, 26, 4, 3, R.iron[4]); px(4, 26, R.iron[6]); line(18, 10, 23, 15, R.brass[2], 2); line(18, 10, 23, 15, R.brass[5])
  ball(24.5, 7.5, 4.6, 4.6, R.sea, .35, 1); rect(22, 5, 2, 2, R.snow[6])
end)
icon("mace", function()
  line(5, 27, 18, 14, R.wood[2], 3); line(5, 26, 18, 13, R.wood[5]); ball(5.5, 27, 2, 2, R.brass, .3, 1); for i = 0, 2 do px(8 + i * 2, 24 - i * 2, R.red[4]) end
  for _, p in ipairs { { 16, 6 }, { 26, 16 }, { 22, 3 }, { 29, 10 }, { 15, 12 }, { 20, 17 } } do line(22, 10, p[1], p[2], R.iron[3], 3); line(22, 10, p[1], p[2], R.iron[5]) end
  ball(22, 10, 5, 5, R.iron, .2, 1)
end)
icon("thieves_tools", function()
  for y = 12, 27 do for x = 3, 28 do px(x, y, tone(R.wood, .72 - (x - 3) * .013 - (y - 12) * .01, x, y, .3)) end end
  rect(3, 19, 26, 1, R.wood[1]); rect(3, 20, 26, 1, R.wood[5])
  for i, x in ipairs { 6, 11, 16, 21, 25 } do
    local top = ({ 5, 7, 4, 7, 6 })[i]
    rect(x, top, 2, 15 - top + 4, R.iron[4]); rect(x, top, 1, 15 - top + 4, R.iron[6])
    if i == 1 or i == 4 then rect(x + 1, top, 3, 2, R.iron[5]) elseif i == 3 then frame(x - 1, top - 1, 4, 4, R.iron[5]) elseif i == 2 then px(x + 2, top + 1, R.iron[5]); px(x + 2, top + 3, R.iron[5]) end
    px(x, 22, R.brass[5]); px(x + 1, 22, R.brass[3])
  end
  rect(3, 25, 26, 1, R.red[4])
end)
icon("holy_symbol", function()
  for i = 0, 20 do local t = i / 20; px(floor(5 + t * 10), floor(3 + t * 8), R.brass[i % 2 == 0 and 6 or 3]); px(floor(26 - t * 10), floor(3 + t * 8), R.brass[i % 2 == 0 and 5 or 2]) end
  for i = 0, 7 do local a = i * math.pi / 4; local far = i % 2 == 0 and 10 or 8; line(floor(16 + math.cos(a) * 5), floor(19 + sin(a) * 5), floor(16 + math.cos(a) * far), floor(19 + sin(a) * far), R.brass[i > 1 and i < 6 and 5 or 3], 2) end
  ball(16.5, 19.5, 6, 6, R.brass, .3, 1); ball(16.5, 19.5, 2.6, 2.6, R.snow, .5, 1)
end)
icon("spellbook", function()
  rect(8, 7, 19, 21, R.paper[4]); for y = 24, 27 do rect(8, y, 19, 1, R.paper[y % 2 == 0 and 5 or 3]) end; for x = 24, 26 do rect(x, 7, 1, 21, R.paper[x % 2 == 0 and 5 or 3]) end
  for y = 4, 24 do for x = 5, 24 do px(x, y, tone(R.violet, .78 - (x - 5) * .018 - (y - 4) * .01, x, y, .3)) end end
  rect(5, 4, 3, 21, R.violet[2]); rect(5, 4, 1, 24, R.violet[4]); rect(5, 25, 3, 3, R.violet[2])
  for _, p in ipairs { { 21, 4 }, { 21, 21 } } do rect(p[1], p[2], 4, 4, R.brass[4]); rect(p[1], p[2], 4, 1, R.brass[6]) end
  frame(10, 9, 11, 11, R.brass[4]); line(15, 7, 15, 21, R.brass[3]); line(8, 14, 22, 14, R.brass[3]); gem(15.5, 14.5, 3.4, R.sea); box(23, 13, 5, 4, R.brass, 4)
end)
local function backpack(ramp, strap) -- the body of a pack with its flap
  for y = 10, 28 do for x = (y > 26 and 7 or 6), (y > 26 and 24 or 25) do px(x, y, tone(ramp, .74 - (x - 6) * .016 - (y - 10) * .01, x, y, .3)) end end
  for y = 10, 17 do for x = 7, 24 do px(x, y, tone(ramp, .52 - (x - 6) * .012, x, y, .3)) end end
  rect(7, 18, 18, 1, ramp[1]); for _, x in ipairs { 10, 19 } do rect(x, 10, 3, 11, strap[3]); rect(x, 10, 1, 11, strap[5]); box(x - 1, 19, 5, 3, R.brass, 4) end
end
icon("burglars_pack", function()
  for i = 0, 2 do ring(16, 8 - i, 8 - i * 1.5, 2, R.cloth) end; backpack(R.slate, R.wood)
  rect(26, 12, 2, 3, R.iron[4]); box(25, 15, 5, 8, R.iron, 3); rect(26, 17, 3, 4, R.fire[4]); px(27, 18, R.fire[5]); line(2, 27, 5, 12, R.iron[5], 2); rect(2, 11, 4, 2, R.iron[4])
end)
icon("scholars_pack", function()
  for i, x in ipairs { 8, 14, 20 } do local y = ({ 4, 2, 5 })[i]; post(x, y, 5, 12, R.paper, .4, 1); oval(x + 2.5, y + .5, 2.5, 1.4, R.paper[6]); px(x + 2, y, R.paper[2]); rect(x, y + 4, 5, 1, R.red[4]) end
  backpack(R.wood, R.red); line(28, 11, 26, 24, R.cloth[6], 2); line(29, 9, 28, 14, R.sea[5])
end)
icon("priests_pack", function()
  for y = 4, 10 do for x = 5, 26 do px(x, y, tone(R.red, .8 - (y - 4) * .08, x, y, .3)) end end; for _, x in ipairs { 5, 26 } do ball(x, 7, 2.6, 3.6, R.red, .2, 1); px(x, 7, R.red[1]) end
  backpack(R.cloth, R.wood); ball(16, 24.5, 3, 3, R.brass, .3, 1); rect(15, 23, 2, 4, R.snow[6]); rect(14, 24, 4, 1, R.snow[6]); candle(28, 15, 12); candle(2, 17, 10)
end)

-- Write ----------------------------------------------------------------

sprite.cels[1].image = img
sprite.layers[1].name = "tiles"
sprite.gridBounds = Rectangle(0, 0, T, T)
for name, at in pairs(tiles) do sprite:newSlice(Rectangle(at[1], at[2], T, at[3])).name = name end
sprite:saveAs("assets/tiles/tiles.aseprite")
sprite:saveCopyAs("src/assets/tiles.png")
local out = io.open("src/assets/tiles.json", "wb")
out:write("{\n")
for i, name in ipairs(order) do
  local at = tiles[name]
  out:write(string.format('  "%s": [%d, %d, %d]%s\n', name, at[1], at[2], at[3], i < #order and "," or ""))
end
out:write("}\n")
out:close()

-- Interface: frames that are stretched from their corners, 16 pixels wide, 5 for each corner.

app.fs.makeAllDirectories("src/assets/ui")
local function piece(name, size, draw)
  T, H, ox, oy = size, size, 0, 0
  local s = Sprite(size, size, ColorMode.RGB)
  img = Image(s.spec)
  math.randomseed(5)
  draw(size)
  s.cels[1].image = img
  s:saveCopyAs("src/assets/ui/" .. name .. ".png")
  s:close()
end
local function rings(size, list) for i, c in ipairs(list) do if c then frame(i - 1, i - 1, size - 2 * (i - 1), size - 2 * (i - 1), c) end end end
local function cut(size, n) for i = 0, n - 1 do for j = 0, n - 1 - i do for _, p in ipairs { { i, j }, { size - 1 - i, j }, { i, size - 1 - j }, { size - 1 - i, size - 1 - j } } do clear(p[1], p[2]) end end end end
local function studs(size, at, c, d) for _, p in ipairs { { at, at }, { size - 1 - at, at }, { at, size - 1 - at }, { size - 1 - at, size - 1 - at } } do px(p[1], p[2], c); if d then px(p[1], p[2] + 1, d) end end end

--- A carved wooden rim with brass corners, empty in the middle.
piece("rim", 24, function(n)
  rings(n, { INK, R.wood[5], R.wood[4], R.wood[3], R.wood[2], INK })
  for i = 1, 4 do rect(i, n - 1 - i, n - 2 * i, 1, R.wood[i == 1 and 2 or 3]); rect(n - 1 - i, i, 1, n - 2 * i, R.wood[i == 1 and 2 or 3]) end
  for _, c in ipairs { { 0, 0 }, { 1, 0 }, { 0, 1 }, { 1, 1 } } do
    for i = 0, 6 do for j = 0, 6 do if (i < 5 or j < 5) and i + j < 10 and (i < 5 and j < 5 or i + j < 9) then
      local x, y = c[1] == 0 and i or n - 1 - i, c[2] == 0 and j or n - 1 - j
      px(x, y, (i == 0 or j == 0) and INK or (i == 1 or j == 1) and R.brass[c[2] == 0 and 5 or 3] or R.brass[c[2] == 0 and 3 or 2])
    end end end
  end
  studs(n, 3, R.brass[6], R.brass[1])
end)
--- A hollow in wood that holds one item.
local function slot(name, a, b, base)
  piece(name, 16, function(n)
    rect(0, 0, n, n, base); rings(n, { a, b, INK }); rect(3, 3, n - 6, 2, 0x140b07); rect(3, 5, 1, n - 8, 0x140b07)
    rect(2, n - 2, n - 4, 1, a == INK and R.wood[4] or R.brass[5]); cut(n, 2)
  end)
end
slot("slot", INK, R.wood[3], 0x25150e)
slot("slot-on", R.brass[2], R.brass[4], 0x3d2817)
local function plate(name, ramp, m)
  piece(name, 16, function(n)
    rect(0, 0, n, n, ramp[m]); rings(n, { INK }); rect(1, 1, n - 2, 1, ramp[m + 1]); rect(1, 1, 1, n - 3, ramp[m + 1]); rect(1, n - 3, n - 2, 2, ramp[m - 2]); rect(n - 2, 2, 1, n - 4, ramp[m - 1])
    cut(n, 2); for _, p in ipairs { { 1, 1 }, { n - 2, 1 }, { 1, n - 2 }, { n - 2, n - 2 } } do px(p[1], p[2], INK) end
  end)
end
plate("brass", R.brass, 4)
plate("felt", { 0x081511, 0x0d211b, 0x17392f, 0x1f4c3f, 0x2f6655, 0x47836f }, 4)
plate("off", { 0x081511, 0x0d1d18, 0x142b24, 0x1a352c, 0x23443a, 0x2c5246 }, 4)
--- The sunken box text is typed into, and the tray dice fall into.
piece("inset", 16, function(n) rect(0, 0, n, n, 0x0a1914); rings(n, { INK, 0x2b5548 }); rect(2, 2, n - 4, 2, 0x060f0c); rect(2, 2, 1, n - 4, 0x060f0c); cut(n, 2); studs(n, 1, INK) end)
piece("tray", 24, function(n)
  rect(0, 0, n, n, 0x341d13); rings(n, { INK, R.wood[5], R.wood[3], INK }); rect(4, 4, n - 8, 3, 0x1f100a); rect(4, 7, 2, n - 11, 0x271510); cut(n, 2); studs(n, 1, INK); studs(n, 2, R.brass[4])
end)
piece("arrow", 16, function() for i = 0, 4 do rect(3 + i, 5 + i, 10 - i * 2, 1, i == 0 and R.brass[5] or R.brass[4]); px(3 + i, 6 + i, INK); px(12 - i, 6 + i, INK) end end)
--- The cloth of the table.
piece("cloth", 64, function(n)
  rect(0, 0, n, n, 0x10271f)
  for y = 0, n - 1 do for x = 0, n - 1 do
    local r = rnd(1, 100)
    if (x + y) % 4 == 0 and r < 60 then px(x, y, 0x122b22) elseif (x - y) % 4 == 0 and r < 40 then px(x, y, 0x0e231c) elseif r < 3 then px(x, y, 0x16342a) end
  end end
end)

-- The hero in the bag -----------------------------------------------------
-- One picture 48 wide and 64 high for the body and for each thing that shows on it, side by side. The order is the
-- one in src/lib/Hero.svelte. The right hand is on the left of the picture.

local LAYERS = {}
local function layer(draw) LAYERS[#LAYERS + 1] = draw end
local SKIN = { 0x3b4148, 0x59616a, 0x7b848d, 0x9aa3ab, 0xb9c1c7, 0xd8dee2 } -- the grey of the dummy
local function limb(x0, y0, x1, y1, r0, r1, ramp, lo, hi)
  local n = max(abs(x1 - x0), abs(y1 - y0))
  for i = 0, n do local k = i / n; ball(x0 + (x1 - x0) * k, y0 + (y1 - y0) * k, r0 + (r1 - r0) * k, r0 + (r1 - r0) * k, ramp, lo, hi) end
end
--- Rows of a body, each from one x to another, shaded from the left.
local function shape(rows, ramp, v, slope)
  for _, r in ipairs(rows) do for y = r[1], r[2] do for x = r[3], r[4] do
    px(x, y, tone(ramp, v - (x - r[3]) / max(1, r[4] - r[3]) * slope - (y - rows[1][1]) * .004, x, y, .3))
  end end end
end

layer(function() -- a cloak, behind everything
  for y = 21, 57 do local w = 8 + (y - 21) * .27 + (y < 24 and y - 23 or 0); for x = floor(24 - w), floor(23 + w) do px(x, y, tone(R.leaf, .5 - abs(x - 20) * .012 + sin(x * 1.1) * .1, x, y, .3)) end end
  outline()
end)
layer(function() -- a pack, behind the body
  shape({ { 20, 21, 14, 33 }, { 22, 39, 12, 35 } }, R.wood, .7, .4); shape({ { 15, 19, 12, 35 } }, R.leaf, .8, .5); rect(16, 15, 2, 5, R.leaf[2]); rect(30, 15, 2, 5, R.leaf[2]); outline()
end)
layer(function() -- the dummy: grey, with joints and without a face, so it can be anybody
  limb(20.5, 40, 19.5, 50, 3.4, 2.7, SKIN, .15, .95); limb(27.5, 40, 28.5, 50, 3.4, 2.7, SKIN, .05, .8)
  limb(19.5, 53, 19, 59, 2.7, 2.2, SKIN, .15, .95); limb(28.5, 53, 29, 59, 2.7, 2.2, SKIN, .05, .8)
  ball(17.8, 60.4, 4, 2, SKIN, .1, .9); ball(30.2, 60.4, 4, 2, SKIN, .05, .8)
  limb(15, 26, 13.4, 31, 3, 2.4, SKIN, .2, 1); limb(33, 26, 34.6, 31, 3, 2.4, SKIN, .1, .85)
  limb(13, 34, 12, 38, 2.3, 2, SKIN, .2, 1); limb(35, 34, 36, 38, 2.3, 2, SKIN, .1, .85)
  ball(11.5, 41.5, 2.4, 2.6, SKIN, .3, 1); ball(36.5, 41.5, 2.4, 2.6, SKIN, .2, .9)
  shape({ { 22, 22, 18, 29 }, { 23, 24, 16, 31 }, { 25, 29, 16, 31 }, { 30, 32, 17, 30 }, { 33, 35, 18, 29 }, { 36, 41, 17, 30 } }, SKIN, .92, .55)
  rect(22, 19, 4, 4, SKIN[2]); rect(22, 19, 1, 4, SKIN[3])
  ball(24, 12, 6.4, 8, SKIN, .2, 1)
  -- Joints, and the seam where the halves of the body meet.
  for _, p in ipairs { { 19.5, 51.5 }, { 28.5, 51.5 }, { 13, 32.5 }, { 35, 32.5 } } do ball(p[1], p[2], 1.9, 1.9, SKIN, 0, .5) end
  rect(18, 34, 12, 1, SKIN[2]); line(24, 24, 24, 33, SKIN[3]); line(24, 6, 24, 18, SKIN[4])
  outline()
end)
local function mail(y0, y1, l, r) for y = y0, y1 do for x = l, r do
  local ringed = (x + y % 2 * 2) % 4
  px(x, y, tone(R.iron, .68 - (x - 14) * .016 + ((ringed == 0 and y % 2 == 0) and -.32 or ringed == 1 and .2 or 0), x, y, .1))
end end end
local function belt() rect(16, 37, 16, 2, R.wood[3]); rect(16, 37, 16, 1, R.wood[5]); box(22, 36, 4, 4, R.brass, 4) end
layer(function() -- a robe down to the ground
  for y = 22, 59 do local w = y < 36 and 8 or 8 + (y - 36) * .16; for x = floor(24 - w), floor(23 + w) do px(x, y, tone(R.sea, .62 - (x - 14) * .018 + sin(x * .9 + y * .04) * .12, x, y, .25)) end end
  limb(15, 25, 12.5, 37, 3.4, 4.2, R.sea, .15, .8); limb(33, 25, 35.5, 37, 3.4, 4.2, R.sea, .05, .65)
  rect(23, 22, 2, 38, R.brass[4]); rect(20, 21, 8, 2, R.brass[5]); rect(16, 36, 16, 2, R.wood[4]); line(26, 38, 27, 46, R.wood[4]); outline()
end)
layer(function() -- leather armour
  shape({ { 22, 22, 17, 30 }, { 23, 24, 14, 33 }, { 25, 36, 16, 31 }, { 39, 44, 16, 31 } }, R.wood, .85, .5)
  ball(14.5, 25, 3.6, 3, R.wood, .3, 1); ball(33.5, 25, 3.6, 3, R.wood, .2, .85)
  for y = 27, 35, 4 do for x = 18, 30, 4 do px(x, y, R.brass[5]) end end; line(24, 24, 24, 35, R.wood[1]); for x = 19, 29, 5 do line(x, 39, x, 44, R.wood[1]) end
  rect(21, 22, 6, 1, INK); belt(); outline()
end)
layer(function() -- a chain shirt
  mail(22, 22, 17, 30); mail(23, 24, 14, 33); mail(25, 28, 13, 34); mail(29, 40, 16, 31); for x = 16, 31, 3 do clear(x, 40) end
  rect(21, 22, 6, 1, INK); belt(); outline()
end)
layer(function() -- chain mail
  mail(22, 22, 17, 30); mail(23, 24, 14, 33); mail(25, 31, 12, 35); mail(32, 47, 16, 31)
  for y = 27, 31 do px(16, y, INK); px(31, y, INK) end
  rect(12, 31, 4, 1, R.brass[3]); rect(32, 31, 4, 1, R.brass[3]); for x = 16, 31, 3 do clear(x, 47) end; rect(21, 22, 6, 2, INK); rect(23, 42, 2, 6, INK)
  rect(16, 37, 16, 3, R.wood[3]); rect(16, 37, 16, 1, R.wood[5]); box(22, 36, 4, 5, R.brass, 4); outline()
end)
layer(function() for i = 0, 10 do px(16 + i * .35, 23 + i, R.wood[4]); px(17 + i * .35, 23 + i, R.wood[2]); px(31 - i * .35, 23 + i, R.wood[4]); px(30 - i * .35, 23 + i, R.wood[2]) end end) -- straps
layer(function() rect(17, 22, 14, 2, R.leaf[4]); rect(17, 22, 14, 1, R.leaf[5]); ball(24, 24, 2.4, 2.4, R.brass, .4, 1); outline() end) -- clasp of the cloak
layer(function() line(20, 23, 24, 30, R.brass[4]); line(28, 23, 24, 30, R.brass[3]); ball(24.5, 31.5, 2.6, 2.6, R.sea, .4, 1); px(23, 30, R.sea[6]); end) -- an amulet
layer(function() line(20, 23, 24, 29, R.brass[5]); line(28, 23, 24, 29, R.brass[4]); rect(20, 31, 9, 1, R.brass[4]); rect(24, 27, 1, 9, R.brass[4]); ball(24.5, 31.5, 3, 3, R.brass, .4, 1); px(24, 31, R.snow[6]) end) -- a holy symbol
layer(function() box(28, 40, 6, 7, R.wood, 4); rect(28, 42, 6, 1, R.wood[2]); px(31, 43, R.brass[5]); outline() end) -- something on the belt
layer(function() -- a mask
  for y = 9, 16 do for x = 17, 30 do local dx, dy = (x + .5 - 24) / 7.2, (y + .5 - 11.5) / 5; if dx * dx + dy * dy <= 1 then px(x, y, tone(R.paper, .92 - (x - 17) * .03, x, y, .3)) end end end
  rect(19, 12, 3, 2, INK); rect(26, 12, 3, 2, INK); rect(23, 8, 2, 4, R.red[4]); outline()
end)
layer(function() -- a greatsword, held in front with its point up
  for y = 1, 36 do local w = y < 4 and y - 1 or 3; rect(11 - w // 2, y, w, 1, R.iron[5]); px(11 - w // 2, y, R.iron[6]); if w == 3 then px(12, y, R.iron[3]) end end
  px(11, 1, R.iron[6]); box(6, 36, 11, 3, R.brass, 4); rect(10, 39, 3, 9, R.red[3]); rect(10, 39, 1, 9, R.red[5]); ball(11.5, 49, 2.2, 2.2, R.brass, .3, 1); outline()
  ball(11.5, 42, 2.8, 2.2, SKIN, .3, 1)
end)
layer(function() -- a flail
  rect(10, 26, 3, 22, R.wood[3]); rect(10, 26, 1, 22, R.wood[5]); box(9, 24, 5, 3, R.iron, 4); for i = 0, 2 do px(10 - i, 22 - i, R.iron[5]); px(9 - i, 23 - i, R.iron[3]) end
  for _, p in ipairs { { 6, 10 }, { 6, 21 }, { .8, 15.5 }, { 11.4, 15.5 } } do ball(p[1], p[2], 1.3, 1.3, R.iron, .5, 1) end; ball(6, 15.5, 4.4, 4.4, R.iron, .1, 1); outline(); ball(11.5, 42, 2.8, 2.2, SKIN, .3, 1)
end)
layer(function() -- a javelin
  rect(10, 8, 2, 52, R.wood[4]); rect(10, 8, 1, 52, R.wood[6]); for y = 1, 8 do local w = min(y, 9 - y, 3); rect(11 - w, y, w * 2, 1, R.iron[4]); rect(11 - w, y, w, 1, R.iron[6]) end
  rect(9, 9, 4, 2, R.red[4]); outline(); ball(11.5, 42, 2.8, 2.2, SKIN, .3, 1)
end)
layer(function() -- a shortsword
  for y = 14, 36 do local w = y < 16 and 1 or 3; rect(11, y, w, 1, R.iron[5]); px(11, y, R.iron[6]) end; box(7, 36, 9, 2, R.brass, 4); rect(11, 38, 2, 8, R.wood[3]); ball(11.8, 47, 1.7, 1.7, R.brass, .3, 1); outline(); ball(11.5, 42, 2.8, 2.2, SKIN, .3, 1)
end)
layer(function() -- a shortbow
  for y = 22, 60 do local t = (y - 41) / 19; local x = 10 - (1 - t * t) * 7 + 3; rect(floor(x) - 1, y, 2, 1, R.wood[4]); px(floor(x) - 1, y, R.wood[6]); px(12, y, R.cloth[6]) end
  rect(4, 38, 4, 7, R.wood[2]); outline(); ball(7, 42, 2.8, 2.2, SKIN, .3, 1)
end)
layer(function() -- a quarterstaff
  rect(10, 9, 3, 52, R.wood[4]); rect(10, 9, 1, 52, R.wood[6]); rect(12, 9, 1, 52, R.wood[2]); box(9, 10, 5, 3, R.brass, 4); box(9, 58, 5, 3, R.iron, 4); ball(11.5, 6.5, 3.4, 4, R.sea, .4, 1); px(10, 5, R.snow[6]); outline(); ball(11.5, 42, 2.8, 2.2, SKIN, .3, 1)
end)
layer(function() -- a mace
  rect(10, 26, 3, 22, R.wood[3]); rect(10, 26, 1, 22, R.wood[5]); ball(11.5, 21, 3.6, 5, R.iron, .2, 1); for _, x in ipairs { 6, 15 } do rect(x, 18, 2, 7, R.iron[5]) end; rect(11, 14, 1, 13, R.iron[6]); outline(); ball(11.5, 42, 2.8, 2.2, SKIN, .3, 1)
end)
layer(function() -- a dagger
  for y = 26, 37 do local w = y < 28 and 1 or 3; rect(11, y, w, 1, R.iron[5]); px(11, y, R.iron[6]) end; box(8, 37, 8, 2, R.brass, 4); rect(11, 39, 2, 7, R.wood[3]); outline(); ball(11.5, 42, 2.8, 2.2, SKIN, .3, 1)
end)
layer(function() -- a shield
  for y = 27, 50 do local w = y < 38 and 8 or 8 - ((y - 38) / 12.5) ^ 2 * 8; for x = floor(37 - w), floor(36 + w) do px(x, y, tone((x < 37) == (y < 37) and R.red or R.sea, .66 - (x - 29) * .014, x, y, .3)) end end
  rect(29, 27, 16, 1, R.brass[5]); rect(36, 27, 2, 22, R.brass[4]); rect(30, 36, 14, 2, R.brass[4]); ball(37, 37, 3, 3, R.brass, .3, 1); outline()
end)
layer(function() -- a shield of steel
  for y = 27, 50 do local w = y < 38 and 8 or 8 - ((y - 38) / 12.5) ^ 2 * 8; for x = floor(37 - w), floor(36 + w) do
    local rim = y < 29 or x < 38 - w or x > 35 + w or y > 48
    px(x, y, tone(rim and R.brass or R.iron, .8 - (x - 29) * .022, x, y, .25))
  end end
  rect(36, 29, 2, 19, R.iron[6]); ball(37, 37, 3, 3, R.brass, .3, 1); outline()
end)
layer(function() rect(35, 30, 3, 17, R.wood[3]); rect(35, 30, 1, 17, R.wood[5]); box(34, 27, 5, 4, R.iron, 3); outline(); flame(36.5, 27, 9, 15); ball(36.5, 42, 2.8, 2.2, SKIN, .3, 1) end) -- a torch
layer(function() rect(35, 42, 3, 1, R.brass[5]); px(36, 41, R.red[5]) end) -- a ring

T, H, oy = 48, 64, 0
local hero = Sprite(T * #LAYERS, H, ColorMode.RGB)
img = Image(hero.spec)
math.randomseed(5)
for i, draw in ipairs(LAYERS) do ox = (i - 1) * T; draw() end
hero.cels[1].image = img
hero:saveCopyAs("src/assets/hero.png")
hero:close()
