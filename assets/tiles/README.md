# Tiles

`draw.lua` draws every map tile and bag icon with Aseprite 1.3. From the project root:

    Aseprite -b --script assets/tiles/draw.lua

It writes `tiles.aseprite` here and `tiles.png` with `tiles.json` into `src/assets`. Change the script rather than
the image, otherwise the next run overwrites your change. A new texture also needs its name in
`crates/session/src/map.rs`.
