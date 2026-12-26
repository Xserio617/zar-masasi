//! The tile map. The DM only names textures; what can be walked on or seen
//! through is decided here.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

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
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PersonView {
    pub name: String,
    pub x: usize,
    pub y: usize,
    pub alive: bool,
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
    /// Tiles the player can walk to right now.
    pub reach: Vec<Spot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MoveError {
    #[error("there is no map")]
    NoMap,
    #[error("the character cannot move")]
    CannotMove,
    #[error("there is no way there")]
    NoPath,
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

    fn occupied(&self, s: Spot) -> bool {
        self.people.iter().any(|p| p.at == s)
    }

    /// Everyone must stand on their own walkable tile.
    pub(crate) fn check_places(&self) -> Result<(), String> {
        let all = std::iter::once(("the player", self.player))
            .chain(self.people.iter().map(|p| (p.name.as_str(), p.at)));
        let mut taken = vec![];
        for (name, at) in all {
            let Spot { x, y } = at;
            if !self.contains(at) {
                return Err(format!("({x}, {y}) for {name} is outside the map"));
            }
            if !self.cell(at).walkable() {
                return Err(format!("{name} cannot stand at ({x}, {y}), that tile is not walkable"));
            }
            if taken.contains(&at) {
                return Err(format!("two people cannot stand at ({x}, {y})"));
            }
            taken.push(at);
        }
        Ok(())
    }

    fn neighbours(&self, s: Spot) -> impl Iterator<Item = Spot> + '_ {
        (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter_map(move |(dx, dy)| {
            let to = Spot { x: s.x.checked_add_signed(dx)?, y: s.y.checked_add_signed(dy)? };
            (to != s && self.contains(to)).then_some(to)
        })
    }

    fn in_sight(&self, s: Spot) -> bool {
        between(self.player, s).all(|b| !self.cell(b).blocks_sight())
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

    /// Where each reachable tile is entered from, over seen tiles only.
    fn routes(&self) -> Vec<Option<Spot>> {
        let mut from = vec![None; self.cells.len()];
        let mut queue = VecDeque::from([self.player]);
        while let Some(s) = queue.pop_front() {
            for to in self.neighbours(s) {
                let i = self.index(to);
                let free = self.seen[i] && self.cells[i].walkable() && !self.occupied(to);
                let corner = to.x != s.x
                    && to.y != s.y
                    && (self.cell(Spot { x: to.x, y: s.y }).is_wall()
                        || self.cell(Spot { x: s.x, y: to.y }).is_wall());
                if to != self.player && from[i].is_none() && free && !corner {
                    from[i] = Some(s);
                    queue.push_back(to);
                }
            }
        }
        from
    }

    pub(crate) fn walk(&mut self, to: Spot) -> Result<(), MoveError> {
        if !self.contains(to) {
            return Err(MoveError::NoPath);
        }
        let from = self.routes();
        let mut path = vec![to];
        let mut at = from[self.index(to)].ok_or(MoveError::NoPath)?;
        while at != self.player {
            path.push(at);
            at = from[self.index(at)].ok_or(MoveError::NoPath)?;
        }
        for step in path.into_iter().rev() {
            self.player = step;
            self.look();
        }
        Ok(())
    }

    pub(crate) fn view(&self, alive: impl Fn(&str) -> bool) -> MapView {
        let routes = self.routes();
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
                .map(|p| PersonView { name: p.name.clone(), x: p.at.x, y: p.at.y, alive: alive(&p.name) })
                .collect(),
            reach: self.spots().zip(routes).filter_map(|(s, from)| from.map(|_| s)).collect(),
        }
    }
}
