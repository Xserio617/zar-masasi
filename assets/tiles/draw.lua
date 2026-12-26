-- Draws every map tile and bag icon. Run from the project root:
--   Aseprite -b --script assets/tiles/draw.lua
-- Writes assets/tiles/tiles.aseprite, src/assets/tiles.png and src/assets/tiles.json.

local T, COLS = 32, 8
local C = {
  ink = 0x1a1418, night = 0x2b2633, stone1 = 0x46454f, stone2 = 0x64656d, stone3 = 0x868a8c, stone4 = 0xb0b5ae,
  bone = 0xf1ead6, soil1 = 0x4a3424, soil2 = 0x6b4b30, soil3 = 0x8a6540, sand1 = 0xb99359, sand2 = 0xd6b577, sand3 = 0xe9d09a,
  wood1 = 0x40261a, wood2 = 0x6e4226, wood3 = 0x935d33, wood4 = 0xb98147, wood5 = 0xd8a868,
  leaf1 = 0x24452f, leaf2 = 0x35633a, leaf3 = 0x4f8245, leaf4 = 0x7ba553, moss = 0x4a5a35, mud = 0x3b4430,
  sea1 = 0x1d4257, sea2 = 0x2a617a, sea3 = 0x4a8f9f, sea4 = 0x9ad0cd,
  red1 = 0x6b2430, red2 = 0xa2383d, red3 = 0xd2614f, fire = 0xf08a35, brass1 = 0x96682a, brass = 0xd9ab4a, light = 0xffe08a,
  ice1 = 0xb7cbd6, ice2 = 0xd8e5ea, ice3 = 0xf5fafa,
}

local img, ox, oy, solid
local tiles, order = {}, {}

local function rgb(c, a) return app.pixelColor.rgba((c >> 16) & 255, (c >> 8) & 255, c & 255, a or 255) end
local function px(x, y, c, a)
  x, y = math.floor(x), math.floor(y)
  if x >= 0 and y >= 0 and x < T and y < T then img:drawPixel(ox + x, oy + y, rgb(c, a)) end
end
local function clear(x, y) img:drawPixel(ox + x, oy + y, 0) end
local function filled(x, y)
  return x >= 0 and y >= 0 and x < T and y < T and app.pixelColor.rgbaA(img:getPixel(ox + x, oy + y)) == 255
end
local function rect(x, y, w, h, c) for j = y, y + h - 1 do for i = x, x + w - 1 do px(i, j, c) end end end
local function frame(x, y, w, h, c)
  rect(x, y, w, 1, c); rect(x, y + h - 1, w, 1, c); rect(x, y, 1, h, c); rect(x + w - 1, y, 1, h, c)
end
local function oval(cx, cy, rx, ry, c)
  for y = 0, T - 1 do for x = 0, T - 1 do
    local dx, dy = (x + .5 - cx) / rx, (y + .5 - cy) / ry
    if dx * dx + dy * dy <= 1 then px(x, y, c) end
  end end
end
local function line(x0, y0, x1, y1, c, w)
  local n = math.max(math.abs(x1 - x0), math.abs(y1 - y0), 1)
  for i = 0, n do rect(math.floor(x0 + (x1 - x0) * i / n + .5), math.floor(y0 + (y1 - y0) * i / n + .5), w or 1, w or 1, c) end
end
local function dots(n, list) for _ = 1, n do px(math.random(0, 31), math.random(0, 31), list[math.random(#list)]) end end
-- Soft patches that wrap around the edges, so neighbours fit together.
local function patches(n, r, c)
  for _ = 1, n do
    local cx, cy, a = math.random(0, 31), math.random(0, 31), math.random(r // 2, r)
    for y = -a, a do for x = -a, a do
      if x * x + y * y * 2 <= a * a then px((cx + x) % T, (cy + y) % T, c) end
    end end
  end
end

local function add(name, draw)
  local n = #order
  ox, oy = (n % COLS) * T, (n // COLS) * T
  tiles[name] = { ox, oy }
  order[#order + 1] = name
  math.randomseed(977 + n * 31)
  draw()
end
-- Objects get a dark outline and a shadow to the lower right.
local function object(name, draw, flat)
  add(name, function()
    draw()
    local edge, shade = {}, {}
    for y = 0, T - 1 do for x = 0, T - 1 do if not filled(x, y) then
      if filled(x - 1, y) or filled(x + 1, y) or filled(x, y - 1) or filled(x, y + 1) then edge[#edge + 1] = { x, y } end
    end end end
    for _, p in ipairs(edge) do px(p[1], p[2], C.ink) end
    if flat then return end
    for y = 0, T - 1 do for x = 0, T - 1 do
      if not filled(x, y) and (filled(x - 1, y - 2) or filled(x - 2, y - 1) or filled(x - 1, y - 1)) then shade[#shade + 1] = { x, y } end
    end end
    for _, p in ipairs(shade) do px(p[1], p[2], C.ink, 110) end
  end)
end

local sprite = Sprite(T * COLS, T * 6, ColorMode.RGB)
sprite.filename = "assets/tiles/tiles.aseprite"
img = Image(sprite.spec)

-- Ground ---------------------------------------------------------------

add("grass", function()
  rect(0, 0, T, T, C.leaf3)
  patches(4, 7, 0x487a41)
  for _ = 1, 15 do
    local x, y = math.random(1, 29), math.random(2, 30)
    px(x, y, C.leaf2); px(x, y - 1, C.leaf2); px(x + 1, y - 2, C.leaf4)
  end
  px(8, 21, C.sand3); px(23, 9, C.sand3)
end)
add("dirt", function()
  rect(0, 0, T, T, C.soil3)
  patches(5, 7, 0x7f5c3a); dots(26, { C.soil2, 0x9c764d })
  for _, p in ipairs { { 6, 7 }, { 22, 13 }, { 12, 25 } } do rect(p[1], p[2], 3, 2, C.stone3); rect(p[1], p[2] + 2, 3, 1, C.soil1) end
end)
add("sand", function()
  rect(0, 0, T, T, C.sand2)
  for k = 0, 3 do for x = 0, T - 1 do
    local y = 4 + k * 8 + math.floor(1.6 * math.sin((x + k * 11) * math.pi / 8) + .5)
    px(x, y, C.sand3); px(x, y + 1, 0xc9a566)
  end end
  dots(12, { C.sand1, C.sand3 })
end)
add("snow", function()
  rect(0, 0, T, T, C.ice2)
  patches(4, 8, C.ice3); patches(2, 5, 0xc9dae2); dots(8, { C.ice1 })
end)
add("swamp", function()
  rect(0, 0, T, T, C.moss)
  patches(4, 8, C.mud); patches(2, 6, 0x2c4a45)
  for _, p in ipairs { { 5, 12 }, { 21, 8 }, { 15, 27 }, { 27, 24 } } do
    rect(p[1], p[2] - 6, 1, 7, C.leaf4); rect(p[1] + 2, p[2] - 4, 1, 5, C.leaf3); px(p[1], p[2] - 7, C.soil3)
  end
  px(11, 18, C.sea3); px(12, 18, C.sea3); px(25, 15, C.sea3)
end)
add("cobblestone", function()
  rect(0, 0, T, T, C.stone1)
  for j = 0, 3 do for i = -1, 4 do
    local x, y, c = i * 8 + (j % 2) * 4, j * 8, ({ C.stone2, C.stone3, 0x757a7c })[math.random(3)]
    rect(x + 1, y, 6, 7, c); rect(x, y + 1, 8, 5, c); rect(x + 1, y, 6, 1, C.stone4); rect(x + 1, y + 6, 6, 1, 0x55565f)
    rect(x + 7, y + 1, 1, 5, C.stone1)
  end end
end)
add("stone_floor", function()
  rect(0, 0, T, T, C.stone1)
  for j = 0, 1 do for i = 0, 1 do
    local x, y, c = i * 16, j * 16, (i + j) % 2 == 0 and C.stone2 or 0x6d6f76
    rect(x, y, 15, 15, c); rect(x, y, 15, 1, C.stone3); rect(x, y, 1, 15, 0x787b80)
  end end
  line(4, 20, 9, 25, C.stone1); line(9, 25, 8, 29, C.stone1); line(26, 3, 23, 9, C.stone1)
end)
add("castle_floor", function()
  for j = 0, 3 do for i = 0, 3 do
    local light = (i + j) % 2 == 0
    rect(i * 8, j * 8, 8, 8, light and C.stone4 or C.stone2)
    rect(i * 8, j * 8, 8, 1, light and C.bone or C.stone3); rect(i * 8, j * 8 + 7, 8, 1, light and C.stone3 or C.stone1)
  end end
end)
add("cave_floor", function()
  rect(0, 0, T, T, 0x4d4543)
  patches(5, 8, 0x5b524e); patches(3, 5, 0x413a3b); dots(16, { C.stone1, 0x6d625b })
  line(3, 9, 10, 12, C.night); line(10, 12, 14, 10, C.night)
end)
add("wood_floor", function()
  for j = 0, 3 do
    local y = j * 8
    rect(0, y, T, 8, j % 2 == 0 and C.wood3 or 0x8a562f); rect(0, y, T, 1, C.wood4); rect(0, y + 7, T, 1, C.wood1)
    local cut = (j * 13 + 6) % 32
    rect(cut, y, 1, 7, C.wood1); px(cut - 2, y + 3, C.ink); px(cut + 2, y + 3, C.ink)
    line((cut + 10) % 24, y + 4, (cut + 10) % 24 + 7, y + 4, C.wood2)
  end
end)
add("parquet", function()
  for j = 0, 1 do for i = 0, 1 do
    for k = 0, 3 do
      local c = ({ C.wood4, 0xc68f52, 0xad7540, C.wood5 })[(k + i + j * 2) % 4 + 1]
      if (i + j) % 2 == 0 then rect(i * 16, j * 16 + k * 4, 16, 4, c); rect(i * 16, j * 16 + k * 4 + 3, 16, 1, C.wood2)
      else rect(i * 16 + k * 4, j * 16, 4, 16, c); rect(i * 16 + k * 4 + 3, j * 16, 1, 16, C.wood2) end
    end
  end end
end)
add("carpet", function()
  rect(0, 0, T, T, C.red2)
  for j = 0, 3 do for i = 0, 3 do
    local x, y = i * 8 + 4, j * 8 + 4
    for a = -3, 3 do for b = -3, 3 do if math.abs(a) + math.abs(b) == 3 then px(x + a, y + b, C.red1) end end end
    px(x, y, C.brass); px(x - 4, y - 4, C.red3)
  end end
end)
add("water", function()
  rect(0, 0, T, T, C.sea2)
  patches(4, 8, 0x255870)
  for _, p in ipairs { { 3, 5 }, { 18, 10 }, { 7, 17 }, { 22, 23 }, { 4, 28 } } do
    line(p[1], p[2] + 1, p[1] + 2, p[2], C.sea3); line(p[1] + 2, p[2], p[1] + 5, p[2], C.sea4); line(p[1] + 5, p[2], p[1] + 8, p[2] + 1, C.sea3)
  end
end)
add("lava", function()
  rect(0, 0, T, T, C.red3)
  patches(5, 7, C.fire); patches(2, 4, C.light)
  for _, p in ipairs { { 2, 4, 9, 5 }, { 19, 13, 10, 6 }, { 6, 23, 8, 5 } } do
    rect(p[1] + 1, p[2], p[3] - 2, p[4], C.red1); rect(p[1], p[2] + 1, p[3], p[4] - 2, C.red1); rect(p[1] + 2, p[2] + 1, p[3] - 4, 1, C.stone1)
  end
end)
add("chasm", function()
  rect(0, 0, T, T, 0x0e0b12)
  dots(18, { 0x17131d, 0x1f1a28 }); patches(2, 6, 0x15111b)
end)

local function courses(base, light, dark, gap, w, h)
  rect(0, 0, T, T, gap)
  for j = 0, T // h - 1 do for i = -1, T // w do
    local x, y = i * w + (j % 2) * (w // 2), j * h
    local c = base[math.random(#base)]
    rect(x, y, w - 1, h - 1, c); rect(x, y, w - 1, 1, light); rect(x, y + h - 2, w - 1, 1, dark)
  end end
end
add("wood_wall", function()
  rect(0, 0, T, T, C.wood1)
  for i = 0, 3 do
    local x = i * 8
    rect(x, 0, 7, T, C.wood2); rect(x + 1, 0, 2, T, C.wood3); rect(x + 6, 0, 1, T, 0x57331f)
    px(x + 4, (i * 11 + 5) % 32, C.wood1); px(x + 4, (i * 11 + 6) % 32, C.wood1)
  end
  rect(0, 4, T, 3, C.wood1); rect(0, 4, T, 1, C.wood3); rect(0, 25, T, 3, C.wood1); rect(0, 25, T, 1, C.wood3)
end)
add("stone_wall", function() courses({ 0x6a615a, 0x5d554f, 0x746a61 }, 0x8f8478, 0x494340, 0x2e2a2b, 16, 8) end)
add("castle_wall", function()
  courses({ C.stone2, 0x6d6f76 }, C.stone4, C.stone1, C.night, 16, 16)
  for _, x in ipairs { 2, 18 } do px(x, 3, C.stone4); px(x + 11, 12, C.stone1) end
end)
add("cave_wall", function()
  rect(0, 0, T, T, 0x2a2527)
  for _, p in ipairs { { 7, 7, 8 }, { 23, 6, 9 }, { 15, 18, 9 }, { 3, 24, 7 }, { 28, 23, 7 }, { 17, 30, 7 } } do
    oval(p[1], p[2], p[3], p[3] * .8, 0x3d3637); oval(p[1] - 1, p[2] - 1, p[3] - 2, p[3] * .8 - 2, 0x544a48); oval(p[1] - 2, p[2] - 3, p[3] - 5, 2, 0x71655f)
  end
end)

-- Objects --------------------------------------------------------------

local function door(lock)
  rect(0, 0, T, T, C.stone1); rect(0, 0, 4, T, C.stone2); rect(28, 0, 4, T, C.stone2); rect(4, 0, 24, 3, C.stone3)
  rect(5, 3, 22, 29, C.wood3)
  for i = 0, 3 do rect(5 + i * 6, 3, 1, 29, C.wood1); rect(6 + i * 6, 3, 1, 29, C.wood4) end
  rect(5, 8, 22, 3, C.stone1); rect(5, 8, 22, 1, C.stone3); rect(5, 23, 22, 3, C.stone1); rect(5, 23, 22, 1, C.stone3)
  if lock then
    frame(12, 12, 8, 6, C.stone4); rect(10, 15, 12, 9, C.brass); rect(10, 15, 12, 1, C.light); rect(10, 23, 12, 1, C.brass1); rect(15, 18, 2, 4, C.ink)
  else
    oval(22, 17, 2.5, 2.5, C.brass); px(21, 16, C.light)
  end
end
object("door", function() door(false) end, true)
object("locked_door", function() door(true) end, true)
object("stairs", function()
  for i = 0, 5 do
    local y = 2 + i * 5
    rect(4, y, 24, 5, ({ C.stone4, C.stone3, 0x757a7c, C.stone2, 0x55565f, C.stone1 })[i + 1]); rect(4, y + 4, 24, 1, C.night)
  end
  rect(2, 1, 2, 31, C.stone2); rect(28, 1, 2, 31, C.stone2)
end, true)
object("tree", function()
  rect(14, 22, 5, 8, C.wood2); rect(14, 22, 2, 8, C.wood3); rect(12, 29, 9, 1, C.wood1)
  oval(16, 13, 13, 11, C.leaf1); oval(15, 12, 11.5, 9.5, C.leaf2)
  oval(11, 10, 6, 5, C.leaf3); oval(20, 13, 5, 4, C.leaf3); oval(13, 17, 4, 3, C.leaf3); oval(10, 8, 3, 2, C.leaf4); oval(20, 12, 2, 1.5, C.leaf4)
end)
object("bush", function()
  oval(10, 20, 7, 7, C.leaf2); oval(21, 20, 8, 7, C.leaf2); oval(16, 15, 8, 7, C.leaf2)
  oval(14, 13, 5, 4, C.leaf3); oval(8, 19, 4, 3, C.leaf3); oval(21, 18, 4, 3, C.leaf3); oval(13, 12, 2, 1.5, C.leaf4)
  for _, p in ipairs { { 11, 22 }, { 18, 16 }, { 23, 22 }, { 17, 23 } } do rect(p[1], p[2], 2, 2, C.red3) end
end)
object("rock", function()
  oval(16, 19, 12, 9, C.stone1); oval(15, 17, 11, 8, C.stone2); oval(13, 15, 8, 5, C.stone3); oval(11, 13, 4, 2, C.stone4)
  line(19, 14, 22, 20, C.stone1); line(22, 20, 20, 24, C.stone1)
end)
object("rubble", function()
  for _, p in ipairs { { 3, 20, 9, 7 }, { 14, 23, 8, 6 }, { 22, 17, 7, 7 }, { 11, 12, 9, 8 }, { 5, 9, 5, 4 }, { 23, 7, 4, 4 } } do
    rect(p[1], p[2], p[3], p[4], C.stone2); rect(p[1], p[2], p[3], 2, C.stone4); rect(p[1], p[2] + p[4] - 1, p[3], 1, C.stone1); clear(p[1], p[2]); clear(p[1] + p[3] - 1, p[2])
  end
end)
object("table", function()
  rect(2, 5, 28, 20, C.wood3); rect(2, 5, 28, 2, C.wood5); rect(2, 11, 28, 1, C.wood2); rect(2, 18, 28, 1, C.wood2); rect(2, 23, 28, 2, C.wood2)
  rect(4, 25, 4, 4, C.wood2); rect(24, 25, 4, 4, C.wood2)
  oval(22, 13, 4, 3, C.bone); oval(22, 13, 2.5, 1.7, C.stone4)
  rect(8, 9, 2, 5, C.bone); px(8, 8, C.fire); px(9, 8, C.light); rect(7, 14, 4, 1, C.brass)
end)
object("chair", function()
  rect(9, 4, 14, 12, C.wood2); rect(9, 4, 14, 2, C.wood4); rect(12, 8, 2, 7, C.wood1); rect(18, 8, 2, 7, C.wood1)
  rect(8, 15, 16, 8, C.wood3); rect(8, 15, 16, 2, C.wood5); rect(8, 23, 3, 6, C.wood2); rect(21, 23, 3, 6, C.wood2)
end)
object("bed", function()
  rect(5, 2, 22, 28, C.wood2); rect(5, 2, 22, 2, C.wood4); rect(7, 5, 18, 22, C.bone)
  rect(9, 6, 14, 6, C.ice3); rect(9, 11, 14, 1, C.stone4)
  rect(7, 14, 18, 14, C.red2); rect(7, 14, 18, 3, C.red3); rect(7, 20, 18, 1, C.red1); rect(7, 25, 18, 1, C.red1)
end)
object("chest", function()
  rect(4, 9, 24, 18, C.wood2); rect(4, 9, 24, 8, C.wood3); rect(5, 8, 22, 1, C.wood4); rect(4, 11, 24, 1, C.wood4); rect(4, 17, 24, 1, C.wood1)
  rect(7, 8, 3, 19, C.brass); rect(22, 8, 3, 19, C.brass); rect(9, 8, 1, 19, C.brass1); rect(24, 8, 1, 19, C.brass1)
  rect(14, 15, 5, 6, C.brass); rect(14, 15, 5, 1, C.light); rect(16, 17, 1, 3, C.ink)
end)
object("barrel", function()
  rect(8, 4, 16, 25, C.wood3); rect(6, 8, 20, 17, C.wood3); rect(9, 5, 3, 23, C.wood4); rect(20, 5, 3, 23, C.wood2); rect(15, 5, 1, 23, C.wood2)
  rect(6, 9, 20, 3, C.stone1); rect(6, 9, 20, 1, C.stone3); rect(6, 21, 20, 3, C.stone1); rect(6, 21, 20, 1, C.stone3)
  oval(16, 5, 8, 3, C.wood2); oval(16, 5, 6, 2, C.wood4)
end)
object("crate", function()
  rect(4, 5, 24, 23, C.wood3)
  for i = 0, 3 do rect(4, 9 + i * 5, 24, 1, C.wood2) end
  line(8, 23, 22, 9, C.wood4, 3); line(10, 25, 24, 11, C.wood2)
  frame(4, 5, 24, 23, C.wood4); frame(5, 6, 22, 21, C.wood4); frame(6, 7, 20, 19, C.wood1); rect(4, 27, 24, 1, C.wood2)
end)
object("bookshelf", function()
  rect(2, 2, 28, 28, C.wood2); rect(2, 2, 28, 2, C.wood4)
  local book = { C.red2, C.sea2, C.leaf3, C.brass, C.red1, C.stone3, C.sea3 }
  for s = 0, 2 do
    local y, x = 5 + s * 8, 4
    rect(4, y, 24, 7, C.ink)
    while x < 26 do
      local w, h = math.random(2, 3), math.random(5, 7)
      rect(x, y + 7 - h, w, h, book[math.random(#book)]); px(x, y + 9 - h, C.bone); x = x + w + (math.random() < .15 and 2 or 0)
    end
    rect(28, y, 1, 7, C.wood2); rect(4, y + 7, 24, 1, C.wood4)
  end
end)
object("fireplace", function()
  rect(1, 2, 30, 28, C.stone2)
  for j = 0, 3 do rect(1, 2 + j * 7, 30, 1, C.stone1); rect((j % 2) * 7 + 5, 2 + j * 7, 1, 7, C.stone1); rect((j % 2) * 7 + 19, 2 + j * 7, 1, 7, C.stone1) end
  rect(0, 2, 32, 4, C.stone4); rect(0, 5, 32, 1, C.stone1)
  rect(7, 11, 18, 19, C.ink); rect(9, 26, 14, 3, C.wood2); rect(9, 26, 14, 1, C.wood4)
  oval(16, 22, 6, 6, C.red3); oval(16, 22, 4, 5, C.fire); oval(16, 24, 2.5, 3, C.light); rect(15, 13, 2, 5, C.fire)
end)
object("campfire", function()
  for a = 0, 7 do local x, y = 16 + 11 * math.cos(a * math.pi / 4), 20 + 8 * math.sin(a * math.pi / 4); oval(x, y, 3, 2.5, C.stone2); oval(x - .5, y - 1, 2, 1, C.stone4) end
  line(9, 24, 21, 18, C.wood2, 3); line(9, 18, 21, 24, C.wood3, 3)
  oval(16, 16, 5, 7, C.red3); oval(16, 17, 3.5, 6, C.fire); oval(16, 19, 2, 3.5, C.light); rect(15, 5, 2, 5, C.fire); px(20, 8, C.fire); px(11, 7, C.light)
end)
object("well", function()
  oval(16, 19, 13, 10, C.stone2); oval(16, 17, 13, 9, C.stone3); oval(16, 17, 9, 6, C.ink); oval(16, 19, 7, 3.5, C.sea2); rect(12, 19, 4, 1, C.sea4)
  for i = 0, 5 do rect(4 + i * 5, 24, 1, 3, C.stone1) end
  rect(3, 2, 2, 16, C.wood3); rect(27, 2, 2, 16, C.wood3); rect(2, 2, 28, 3, C.wood2); rect(2, 2, 28, 1, C.wood4); rect(16, 5, 1, 9, C.sand2); rect(14, 13, 5, 4, C.wood4)
end)
object("statue", function()
  rect(6, 25, 20, 5, C.stone2); rect(6, 25, 20, 1, C.stone4); rect(9, 22, 14, 3, C.stone3)
  rect(11, 11, 10, 11, C.stone3); rect(11, 11, 3, 11, C.stone4); rect(18, 13, 3, 9, C.stone2); rect(9, 12, 2, 7, C.stone3); rect(21, 12, 2, 5, C.stone2)
  oval(16, 7, 4, 4.5, C.stone3); rect(13, 4, 2, 4, C.stone4); rect(14, 7, 1, 1, C.stone1); rect(17, 7, 1, 1, C.stone1); rect(24, 5, 1, 17, C.stone4); rect(22, 16, 5, 1, C.stone4)
end)
object("altar", function()
  rect(3, 10, 26, 6, C.stone4); rect(3, 10, 26, 1, C.bone); rect(3, 15, 26, 1, C.stone2); rect(5, 16, 22, 12, C.stone2); rect(3, 28, 26, 2, C.stone3)
  rect(12, 10, 8, 16, C.red2); rect(12, 10, 1, 16, C.brass); rect(19, 10, 1, 16, C.brass); rect(12, 25, 8, 1, C.brass); rect(15, 17, 2, 6, C.brass); rect(14, 19, 4, 1, C.brass)
  for _, x in ipairs { 5, 25 } do rect(x, 5, 2, 5, C.bone); px(x, 3, C.fire); px(x + 1, 3, C.light); px(x, 4, C.light); px(x + 1, 4, C.fire) end
end)
object("lantern", function()
  rect(14, 12, 4, 17, C.stone1); rect(14, 12, 1, 17, C.stone3); rect(11, 28, 10, 2, C.stone2)
  rect(11, 3, 10, 10, C.brass1); rect(12, 5, 8, 7, C.light); rect(14, 6, 4, 5, C.ice3); rect(15, 5, 1, 7, C.brass1); rect(12, 2, 8, 1, C.brass); rect(14, 1, 4, 1, C.brass)
end)
object("tent", function()
  for y = 3, 28 do
    local w = math.floor((y - 2) * .54)
    rect(16 - w, y, w, 1, C.sand2); rect(16, y, w, 1, C.sand1)
    if y > 12 then local o = math.floor((y - 12) * .3); rect(16 - o, y, o * 2 + 1, 1, C.ink) end
    if y % 6 == 0 then rect(16 - w, y, math.max(0, w - 5), 1, C.sand3) end
  end
  rect(16, 1, 1, 4, C.wood2); rect(17, 1, 4, 2, C.red2)
end)
object("trapdoor", function()
  rect(4, 5, 24, 23, C.wood2)
  for i = 0, 3 do rect(5 + i * 6, 6, 5, 21, i % 2 == 0 and C.wood3 or 0x8a562f); rect(5 + i * 6, 6, 5, 1, C.wood4) end
  rect(4, 9, 24, 2, C.stone1); rect(4, 22, 24, 2, C.stone1); frame(18, 14, 6, 6, C.stone4)
end, true)

-- Bag ------------------------------------------------------------------

object("chain_mail", function()
  rect(9, 5, 14, 23, C.stone3); rect(4, 6, 6, 9, C.stone3); rect(22, 6, 6, 9, C.stone3)
  for y = 5, 27 do for x = 4, 27 do if filled(x, y) and (x + (y // 2) * 2) % 4 < 1 + y % 2 then px(x, y, C.stone1) end end end
  for y = 6, 26, 2 do px(10, y, C.stone4); px(12, y, C.stone4) end
  rect(13, 5, 6, 3, C.ink); rect(9, 19, 14, 2, C.wood2); rect(15, 19, 3, 2, C.brass)
end)
object("greatsword", function()
  for i = 0, 18 do rect(9 + i, 20 - i, 3, 3, C.stone3) end
  for i = 0, 18 do px(9 + i, 20 - i, C.bone); px(10 + i, 20 - i, C.stone4); px(11 + i, 22 - i, C.stone1) end
  line(6, 17, 14, 25, C.brass, 2); line(3, 27, 7, 23, C.wood3, 2); oval(3.5, 28, 2, 2, C.brass)
end)
object("flail", function()
  line(4, 27, 15, 16, C.wood3, 3); line(4, 27, 15, 16, C.wood4); rect(14, 14, 4, 4, C.stone3)
  for _, p in ipairs { { 17, 11 }, { 18, 8 }, { 21, 7 } } do rect(p[1], p[2], 2, 2, C.stone4) end
  oval(23, 14, 5.5, 5.5, C.stone2); oval(22, 13, 3, 3, C.stone3); px(21, 12, C.bone)
  for _, p in ipairs { { 23, 7 }, { 23, 20 }, { 16, 14 }, { 29, 14 } } do rect(p[1], p[2], 1, 2, C.stone4) end
end)
object("javelin", function()
  for k = 0, 2 do
    local x = k * 5
    line(3 + x, 25 + k, 17 + x, 11 + k, C.wood4, 2); line(17 + x, 11 + k, 21 + x, 7 + k, C.stone4, 2); px(22 + x, 6 + k, C.bone); rect(15 + x, 12 + k, 2, 2, C.red2)
  end
end)
object("dungeoneers_pack", function()
  rect(7, 9, 18, 19, C.wood3); rect(6, 12, 20, 14, C.wood3); rect(7, 9, 18, 8, C.wood2); rect(7, 9, 18, 1, C.wood4)
  rect(10, 9, 2, 19, C.wood1); rect(20, 9, 2, 19, C.wood1); rect(9, 16, 4, 3, C.brass); rect(19, 16, 4, 3, C.brass)
  oval(16, 6, 9, 3.5, C.leaf3); oval(9, 6, 2, 3, C.leaf4); rect(13, 21, 6, 5, C.wood4)
end)
object("gold", function()
  for _, p in ipairs { { 11, 23 }, { 21, 22 }, { 15, 17 }, { 20, 11 } } do
    oval(p[1], p[2] + 2, 7, 4, C.brass1); oval(p[1], p[2], 7, 4, C.brass); oval(p[1], p[2], 4.5, 2.3, C.light); rect(p[1] - 1, p[2] - 1, 2, 2, C.brass1)
  end
end)

-- Any thing the story hands out: a tied cloth bundle.
object("story_item", function()
  oval(16, 21, 11, 8, C.sea2); oval(15, 20, 9.5, 6.5, C.sea3); line(9, 18, 12, 25, C.sea2); line(22, 17, 20, 25, C.sea2)
  line(12, 13, 7, 7, C.sea3, 4); line(18, 13, 22, 6, C.sea3, 4); line(8, 8, 12, 13, C.sea4); line(24, 7, 20, 13, C.sea2)
  rect(12, 12, 9, 4, C.brass); rect(12, 12, 9, 1, C.light); rect(12, 15, 9, 1, C.brass1)
end)

sprite.cels[1].image = img
sprite.layers[1].name = "tiles"
sprite.gridBounds = Rectangle(0, 0, T, T)
for name, at in pairs(tiles) do sprite:newSlice(Rectangle(at[1], at[2], T, T)).name = name end
sprite:saveAs("assets/tiles/tiles.aseprite")
sprite:saveCopyAs("src/assets/tiles.png")
local out = io.open("src/assets/tiles.json", "w")
out:write("{\n")
for i, name in ipairs(order) do out:write(string.format('  "%s": [%d, %d]%s\n', name, tiles[name][1], tiles[name][2], i < #order and "," or "")) end
out:write("}\n")
out:close()
