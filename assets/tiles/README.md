# Tiles

`draw.lua` draws every map block, bag icon and interface frame with Aseprite 1.3. From the project root:

    Aseprite -b --script assets/tiles/draw.lua

It writes `tiles.aseprite` here, `tiles.png` with `tiles.json` into `src/assets`, and the frames into `src/assets/ui`. Change the script rather than
the image, otherwise the next run overwrites your change. A new texture also needs its name in
`crates/session/src/map.rs`, and a new picture for story items one in `crates/rules/src/character.rs`.

The DM only names a texture. `src/lib/blocks.ts` puts each block together from quarters of `name`, `name:h`, `name:v`,
`name:single` and `name:inner`, depending on the neighbours. `name:1`, `name:2` and so on are details or other versions.
