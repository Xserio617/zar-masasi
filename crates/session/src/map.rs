//! The tile map. The DM only names textures; what can be walked on or seen
//! through is decided here.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use zar_rules::Monster;

use crate::{
    Lang,
    state::same_name,
    words::{self, say},
};

pub(crate) const MAX_WIDTH: usize = 20;
pub(crate) const MAX_HEIGHT: usize = 14;

macro_rules! textures {
    ($name:ident: $($item:ident = $text:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($item),+ }

        impl $name {
            pub const ALL: &[Self] = &[$(Self::$item),+];

            pub fn name(self) -> &'static str {
                match self { $(Self::$item => $text),+ }
            }
        }
    };
}

textures!(Ground:
    Grass = "grass", Dirt = "dirt", Sand = "sand", Snow = "snow", Swamp = "swamp",
    Cobblestone = "cobblestone", StoneFloor = "stone_floor", CastleFloor = "castle_floor",
    CaveFloor = "cave_floor", WoodFloor = "wood_floor", Parquet = "parquet", Carpet = "carpet",
    Water = "water", Lava = "lava", Chasm = "chasm",
    WoodWall = "wood_wall", StoneWall = "stone_wall", CastleWall = "castle_wall", CaveWall = "cave_wall",
);

textures!(Object:
    Door = "door", LockedDoor = "locked_door", Stairs = "stairs", Tree = "tree", Bush = "bush", Rock = "rock",
    Rubble = "rubble", Table = "table", Chair = "chair", Bed = "bed", Chest = "chest", Barrel = "barrel",
    Crate = "crate", Bookshelf = "bookshelf", Fireplace = "fireplace", Campfire = "campfire", Well = "well",
    Statue = "statue", Altar = "altar", Lantern = "lantern", Tent = "tent", Trapdoor = "trapdoor",
);

impl Ground {
    fn is_wall(self) -> bool {
        matches!(self, Self::WoodWall | Self::StoneWall | Self::CastleWall | Self::CaveWall)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub ground: Ground,
    pub object: Option<Object>,
}

impl Cell {
    fn is_wall(self) -> bool {
        self.ground.is_wall() && !self.is_opening()
    }

    /// Something that makes a way through a wall.
    fn is_opening(self) -> bool {
        matches!(self.object, Some(Object::Door | Object::LockedDoor | Object::Stairs))
    }

    fn walkable(self) -> bool {
        use Object::*;
        match self.object {
            Some(Door | Stairs | Trapdoor) => true,
            Some(Bush | Chair | Rubble) | None => {
                !self.ground.is_wall() && !matches!(self.ground, Ground::Water | Ground::Lava | Ground::Chasm)
            }
            Some(_) => false,
        }
    }

    fn blocks_sight(self) -> bool {
        self.is_wall()
            || matches!(
                self.object,
                Some(Object::Door | Object::LockedDoor | Object::Tree | Object::Bookshelf)
            )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spot {
    pub x: usize,
    pub y: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    #[serde(flatten)]
    pub at: Spot,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Map {
    pub(crate) name: String,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) cells: Vec<Cell>,
    pub(crate) seen: Vec<bool>,
    pub(crate) player: Spot,
    pub(crate) people: Vec<Person>,
    /// The title of the scene it belongs to. Empty in old saves.
    #[serde(default)]
    pub(crate) place: String,
    /// The turn it was drawn in.
    #[serde(default)]
    pub(crate) drawn: u32,
    /// The turn it was last put on the table in.
    #[serde(default)]
    pub(crate) since: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PersonView {
    pub name: String,
    pub x: usize,
    pub y: usize,
    pub alive: bool,
    /// What they are, when they fight the character.
    pub foe: Option<Monster>,
    /// Whether they travel with the character.
    pub friend: bool,
}

/// The part of the map the player may know. Unseen tiles are `None`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MapView {
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Option<Cell>>,
    pub player: Spot,
    pub people: Vec<PersonView>,
}

/// The tiles between two spots, both ends left out.
fn between(a: Spot, b: Spot) -> impl Iterator<Item = Spot> {
    let (ax, ay, bx, by) = (a.x as f32, a.y as f32, b.x as f32, b.y as f32);
    let steps = a.x.abs_diff(b.x).max(a.y.abs_diff(b.y));
    (1..steps).map(move |i| {
        let t = i as f32 / steps as f32;
        Spot { x: (ax + (bx - ax) * t).round() as usize, y: (ay + (by - ay) * t).round() as usize }
    })
}

impl Map {
    pub(crate) fn new(name: String, width: usize, height: usize, ground: Ground) -> Self {
        let size = width * height;
        Self {
            name,
            width,
            height,
            cells: vec![Cell { ground, object: None }; size],
            seen: vec![false; size],
            player: Spot { x: 0, y: 0 },
            people: vec![],
            place: String::new(),
            drawn: 0,
            since: 0,
        }
    }

    pub(crate) fn spots(&self) -> impl Iterator<Item = Spot> + use<> {
        let width = self.width;
        (0..self.cells.len()).map(move |i| Spot { x: i % width, y: i / width })
    }

    pub(crate) fn contains(&self, s: Spot) -> bool {
        s.x < self.width && s.y < self.height
    }

    fn index(&self, s: Spot) -> usize {
        s.y * self.width + s.x
    }

    pub(crate) fn cell(&self, s: Spot) -> Cell {
        self.cells[self.index(s)]
    }

    pub(crate) fn cell_mut(&mut self, s: Spot) -> &mut Cell {
        let i = self.index(s);
        &mut self.cells[i]
    }

    /// Everyone must stand on their own walkable tile.
    pub(crate) fn check_places(&self, lang: Lang) -> Result<(), String> {
        let all = std::iter::once((lang.pick("oyuncu", "the player"), self.player))
            .chain(self.people.iter().map(|p| (p.name.as_str(), p.at)));
        let mut taken = vec![];
        for (name, at) in all {
            let Spot { x, y } = at;
            if !self.contains(at) {
                return Err(say!(
                    lang,
                    "{name} için verilen ({x}, {y}) haritanın dışında",
                    "({x}, {y}) for {name} is outside the map"
                ));
            }
            if !self.cell(at).walkable() {
                return Err(say!(
                    lang,
                    "{name} şurada duramaz: ({x}, {y}). O karede yürünmez",
                    "{name} cannot stand at ({x}, {y}), that tile is not walkable"
                ));
            }
            if taken.contains(&at) {
                return Err(say!(
                    lang,
                    "iki kişi aynı karede duramaz: ({x}, {y})",
                    "two people cannot stand at ({x}, {y})"
                ));
            }
            taken.push(at);
        }
        Ok(())
    }

    /// Straight ones first, so that ways do not zigzag.
    fn neighbours(&self, s: Spot) -> impl Iterator<Item = Spot> + '_ {
        const STEPS: [(isize, isize); 8] =
            [(0, -1), (-1, 0), (1, 0), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)];
        STEPS.into_iter().filter_map(move |(dx, dy)| {
            let to = Spot { x: s.x.checked_add_signed(dx)?, y: s.y.checked_add_signed(dy)? };
            self.contains(to).then_some(to)
        })
    }

    fn in_sight(&self, s: Spot) -> bool {
        self.sees(self.player, s)
    }

    pub(crate) fn sees(&self, from: Spot, to: Spot) -> bool {
        between(from, to).all(|b| !self.cell(b).blocks_sight())
    }

    /// Whether two people on these tiles can strike each other.
    pub(crate) fn adjacent(&self, a: Spot, b: Spot) -> bool {
        a != b && a.x.abs_diff(b.x) < 2 && a.y.abs_diff(b.y) < 2 && self.touches(a, b)
    }

    /// The free tiles somebody gets to in so many steps, the nearest first.
    pub(crate) fn reach(&self, start: Spot, steps: usize) -> Vec<Spot> {
        let taken: Vec<Spot> = self.people.iter().map(|p| p.at).chain([self.player]).collect();
        let mut far = vec![usize::MAX; self.cells.len()];
        far[self.index(start)] = 0;
        let mut found = vec![start];
        let mut next = 0;
        while let Some(&s) = found.get(next) {
            next += 1;
            let gone = far[self.index(s)];
            for to in self.neighbours(s).filter(|_| gone < steps) {
                let i = self.index(to);
                let free = self.cells[i].walkable() && !taken.contains(&to);
                if far[i] == usize::MAX && free && self.touches(s, to) {
                    far[i] = gone + 1;
                    found.push(to);
                }
            }
        }
        found.remove(0);
        found
    }

    /// Where somebody new steps into view, so many tiles away if possible.
    pub(crate) fn entrance(&self, away: std::ops::RangeInclusive<usize>) -> Option<Spot> {
        let far = |s: Spot| self.player.x.abs_diff(s.x).max(self.player.y.abs_diff(s.y));
        let open: Vec<Spot> =
            self.reach(self.player, self.cells.len()).into_iter().filter(|&s| self.in_sight(s)).collect();
        let good = |s: &&Spot| away.contains(&far(**s));
        open.iter().rev().find(good).or_else(|| open.iter().max_by_key(|&&s| far(s))).copied()
    }

    pub(crate) fn look(&mut self) {
        let open: Vec<Spot> = self.spots().filter(|&s| self.in_sight(s)).collect();
        for s in open {
            let i = self.index(s);
            self.seen[i] = true;
            // Lines at a flat angle miss parts of a wall, so take its surface along.
            if !self.cells[i].blocks_sight() {
                let walls: Vec<usize> = self
                    .neighbours(s)
                    .filter(|&n| self.cell(n).blocks_sight())
                    .map(|n| self.index(n))
                    .collect();
                walls.into_iter().for_each(|i| self.seen[i] = true);
            }
        }
    }

    /// Whether one step leads from one tile to the next, not past the corner
    /// of a wall.
    fn touches(&self, a: Spot, b: Spot) -> bool {
        let wall = |x, y| self.cell(Spot { x, y }).is_wall();
        a.x == b.x || a.y == b.y || !(wall(b.x, a.y) || wall(a.x, b.y))
    }

    /// The shortest way from a tile to the first one that will do. Both ends
    /// are part of it. Nobody walks through others.
    pub(crate) fn way(&self, start: Spot, will_do: impl Fn(Spot) -> bool) -> Option<Vec<Spot>> {
        let taken: Vec<Spot> = self.people.iter().map(|p| p.at).chain([self.player]).collect();
        let mut from = vec![None; self.cells.len()];
        let mut queue = VecDeque::from([start]);
        while let Some(s) = queue.pop_front() {
            if will_do(s) && (s == start || !taken.contains(&s)) {
                let mut path = vec![s];
                while let Some(before) =
                    path.last().filter(|&&l| l != start).and_then(|&l| from[self.index(l)])
                {
                    path.push(before);
                }
                path.reverse();
                return Some(path);
            }
            for to in self.neighbours(s) {
                let i = self.index(to);
                let free = self.cells[i].walkable() && !taken.contains(&to);
                if to != start && from[i].is_none() && free && self.touches(s, to) {
                    from[i] = Some(s);
                    queue.push_back(to);
                }
            }
        }
        None
    }

    /// Where a person, an object or a kind of ground is.
    fn targets(&self, name: &str, player: &str) -> Vec<Spot> {
        if same_name(name, player) {
            return vec![self.player];
        }
        if let Some(p) = self.people.iter().find(|p| same_name(&p.name, name)) {
            return vec![p.at];
        }
        let is = |c: Cell| {
            c.object.is_some_and(|o| words::means(name, o.name())) || words::means(name, c.ground.name())
        };
        self.spots().filter(|&s| is(self.cell(s))).collect()
    }

    /// Lets somebody walk up to a person or thing and gives the way they took.
    /// Someone who was not on the map yet comes in next to it.
    pub(crate) fn approach(&mut self, who: &str, to: &str, player: &str) -> Option<Vec<Spot>> {
        let targets = self.targets(to, player);
        let near = |map: &Self, s: Spot| {
            targets.iter().any(|&t| map.neighbours(t).any(|n| n == s) && map.touches(s, t))
        };
        if same_name(who, player) {
            let path = self.way(self.player, |s| near(self, s))?;
            for &step in &path {
                self.player = step;
                self.look();
            }
            return Some(path);
        }
        if let Some(i) = self.people.iter().position(|p| same_name(&p.name, who)) {
            let path = self.way(self.people[i].at, |s| near(self, s))?;
            self.people[i].at = *path.last()?;
            return Some(path);
        }
        let at = targets.iter().find_map(|&t| self.way(t, |s| s != t && self.cell(s).walkable()))?.pop()?;
        self.people.push(Person { name: who.to_owned(), at });
        Some(vec![at])
    }

    pub(crate) fn view(
        &self,
        alive: impl Fn(&str) -> bool,
        foe: impl Fn(&str) -> Option<Monster>,
        friend: impl Fn(&str) -> bool,
    ) -> MapView {
        MapView {
            name: self.name.clone(),
            width: self.width,
            height: self.height,
            cells: self.cells.iter().zip(&self.seen).map(|(c, seen)| seen.then_some(*c)).collect(),
            player: self.player,
            people: self
                .people
                .iter()
                .filter(|p| self.in_sight(p.at))
                .map(|p| PersonView {
                    name: p.name.clone(),
                    x: p.at.x,
                    y: p.at.y,
                    alive: alive(&p.name),
                    foe: foe(&p.name),
                    friend: friend(&p.name),
                })
                .collect(),
        }
    }
}
