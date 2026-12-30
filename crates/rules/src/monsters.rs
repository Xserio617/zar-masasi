//! Who can stand against a party.

use serde::{Deserialize, Serialize};

use crate::Attack;

pub struct Stats {
    pub ac: u8,
    pub hp: i32,
    /// Tiles in a turn.
    pub speed: usize,
    pub dexterity: i32,
    pub melee: Option<Attack>,
    pub ranged: Option<Attack>,
    /// Attacks in a turn.
    pub strikes: u32,
    /// Better when a friend stands next to the target.
    pub pack: bool,
    /// Runs when it goes badly.
    pub fears: bool,
    pub xp: u32,
}

macro_rules! monsters {
    ($($item:ident = $text:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Monster { $($item),+ }

        impl Monster {
            pub const ALL: &[Self] = &[$(Self::$item),+];

            pub fn name(self) -> &'static str {
                match self { $(Self::$item => $text),+ }
            }
        }
    };
}

monsters!(
    Bandit = "bandit",
    Cultist = "cultist",
    Guard = "guard",
    Noble = "noble",
    Scout = "scout",
    Tough = "tough",
    Spy = "spy",
    BanditCaptain = "bandit_captain",
    GoblinMinion = "goblin_minion",
    Goblin = "goblin",
    GoblinBoss = "goblin_boss",
    Kobold = "kobold",
    GiantRat = "giant_rat",
    Mastiff = "mastiff",
    Wolf = "wolf",
    DireWolf = "dire_wolf",
    Boar = "boar",
    BlackBear = "black_bear",
    BrownBear = "brown_bear",
    GiantSpider = "giant_spider",
    Skeleton = "skeleton",
    Zombie = "zombie",
    Shadow = "shadow",
    Ghoul = "ghoul",
    AnimatedArmor = "animated_armor",
    Ogre = "ogre",
);

impl Monster {
    pub fn stats(self) -> Stats {
        const fn hit(name: &'static str, bonus: i32, count: u32, sides: u32, plus: i32) -> Attack {
            Attack::melee(name, bonus, (count, sides), plus)
        }
        const fn shot(
            name: &'static str,
            bonus: i32,
            sides: u32,
            plus: i32,
            range: (usize, usize),
        ) -> Attack {
            Attack::ranged(name, bonus, (1, sides), plus, range)
        }
        let person = |ac, hp, dexterity, xp, melee| Stats {
            ac,
            hp,
            speed: 6,
            dexterity,
            melee: Some(melee),
            ranged: None,
            strikes: 1,
            pack: false,
            fears: true,
            xp,
        };
        let beast =
            |ac, hp, speed, dexterity, xp, melee| Stats { speed, ..person(ac, hp, dexterity, xp, melee) };
        let thrown = (4, 12);
        match self {
            Self::Bandit => Stats {
                ranged: Some(shot("light_crossbow", 3, 8, 1, (16, 64))),
                ..person(12, 11, 1, 25, hit("scimitar", 3, 1, 6, 1))
            },
            Self::Cultist => Stats { fears: false, ..person(12, 9, 1, 25, hit("sickle", 3, 1, 4, 2)) },
            Self::Guard => Stats {
                ranged: Some(shot("spear", 3, 6, 1, thrown)),
                ..person(16, 11, 1, 25, hit("spear", 3, 1, 6, 1))
            },
            Self::Noble => person(15, 9, 1, 25, hit("rapier", 3, 1, 8, 1)),
            Self::Scout => Stats {
                ranged: Some(shot("longbow", 4, 8, 2, (30, 120))),
                strikes: 2,
                ..person(13, 16, 2, 100, hit("shortsword", 4, 1, 6, 2))
            },
            Self::Tough => Stats {
                ranged: Some(shot("heavy_crossbow", 3, 10, 1, (20, 80))),
                pack: true,
                ..person(12, 32, 1, 100, hit("mace", 4, 1, 6, 2))
            },
            Self::Spy => Stats {
                ranged: Some(shot("hand_crossbow", 4, 6, 2, (6, 24)).with(2, 6)),
                ..person(12, 27, 2, 200, hit("shortsword", 4, 1, 6, 2).with(2, 6))
            },
            Self::BanditCaptain => Stats {
                ranged: Some(shot("pistol", 5, 10, 3, (6, 18))),
                strikes: 2,
                ..person(15, 52, 3, 450, hit("scimitar", 5, 1, 6, 3))
            },
            Self::GoblinMinion => Stats {
                ranged: Some(shot("dagger", 4, 4, 2, thrown)),
                ..person(12, 7, 2, 25, hit("dagger", 4, 1, 4, 2))
            },
            Self::Goblin => Stats {
                ranged: Some(shot("shortbow", 4, 6, 2, (16, 64))),
                ..person(15, 10, 2, 50, hit("scimitar", 4, 1, 6, 2))
            },
            Self::GoblinBoss => Stats {
                ranged: Some(shot("shortbow", 4, 6, 2, (16, 64))),
                strikes: 2,
                ..person(17, 21, 2, 200, hit("scimitar", 4, 1, 6, 2))
            },
            Self::Kobold => Stats {
                ranged: Some(shot("dagger", 4, 4, 2, thrown)),
                pack: true,
                ..person(14, 7, 2, 25, hit("dagger", 4, 1, 4, 2))
            },
            Self::GiantRat => Stats { pack: true, ..beast(13, 7, 6, 3, 25, hit("bite", 5, 1, 4, 3)) },
            Self::Mastiff => beast(12, 5, 8, 2, 25, hit("bite", 3, 1, 6, 1).that_trips()),
            Self::Wolf => {
                Stats { pack: true, ..beast(12, 11, 8, 2, 50, hit("bite", 4, 1, 6, 2).that_trips()) }
            }
            Self::DireWolf => {
                Stats { pack: true, ..beast(14, 22, 10, 2, 200, hit("bite", 5, 1, 10, 3).that_trips()) }
            }
            Self::Boar => beast(11, 13, 8, 0, 50, hit("gore", 3, 1, 6, 1)),
            Self::BlackBear => Stats { strikes: 2, ..beast(11, 19, 6, 1, 100, hit("rend", 4, 1, 6, 2)) },
            Self::BrownBear => Stats { strikes: 2, ..beast(11, 22, 8, 1, 200, hit("claw", 5, 1, 6, 3)) },
            Self::GiantSpider => beast(14, 26, 6, 3, 200, hit("bite", 5, 1, 8, 3).with(2, 6)),
            Self::Skeleton => Stats {
                ranged: Some(shot("shortbow", 5, 6, 3, (16, 64))),
                fears: false,
                ..person(14, 13, 3, 50, hit("shortsword", 5, 1, 6, 3))
            },
            Self::Zombie => {
                Stats { speed: 4, fears: false, ..person(8, 15, -2, 50, hit("slam", 3, 1, 8, 1)) }
            }
            Self::Shadow => {
                Stats { speed: 8, fears: false, ..person(12, 27, 2, 100, hit("draining_swipe", 4, 1, 6, 2)) }
            }
            Self::Ghoul => Stats {
                strikes: 2,
                fears: false,
                ..person(12, 22, 2, 200, hit("bite", 4, 1, 6, 2).with(1, 6))
            },
            Self::AnimatedArmor => Stats {
                speed: 5,
                strikes: 2,
                fears: false,
                ..person(18, 33, 0, 200, hit("slam", 4, 1, 6, 2))
            },
            Self::Ogre => Stats {
                speed: 8,
                ranged: Some(Attack::ranged("javelin", 6, (2, 6), 4, (6, 24))),
                ..person(11, 68, -1, 450, hit("greatclub", 6, 2, 8, 4))
            },
        }
    }

    /// What they add to a saving throw against magic that goes for the mind.
    pub fn wisdom(self) -> i32 {
        match self {
            Self::Mastiff => 3,
            Self::Cultist | Self::Noble | Self::Spy | Self::BanditCaptain => 2,
            Self::Scout | Self::Wolf | Self::DireWolf | Self::BlackBear | Self::BrownBear => 1,
            Self::GoblinMinion | Self::Goblin | Self::Boar | Self::Skeleton => -1,
            Self::Kobold | Self::Ogre => -2,
            Self::AnimatedArmor => -4,
            _ => 0,
        }
    }

    /// What they add against magic that goes for the body.
    pub fn constitution(self) -> i32 {
        match self {
            Self::Zombie | Self::Ogre => 3,
            Self::Tough
            | Self::BanditCaptain
            | Self::DireWolf
            | Self::Boar
            | Self::BlackBear
            | Self::BrownBear
            | Self::Skeleton => 2,
            Self::Bandit
            | Self::Guard
            | Self::Scout
            | Self::Mastiff
            | Self::Wolf
            | Self::GiantSpider
            | Self::Shadow
            | Self::AnimatedArmor => 1,
            Self::Kobold => -1,
            _ => 0,
        }
    }

    pub fn undead(self) -> bool {
        matches!(self, Self::Skeleton | Self::Zombie | Self::Shadow | Self::Ghoul)
    }
}

/// How many foes, and foes worth how much experience, a party can face. The
/// worth is that of a low or moderate encounter: against two goblins most new
/// heroes who are alone lose.
pub fn foes_allowed(level: u8, party: usize) -> (usize, u32) {
    let worth = match level {
        0 | 1 => 50,
        2 => 100,
        3 => 225,
        4 => 375,
        _ => 750,
    };
    let party = party.max(1);
    // Many hands win easily, so a big party meets more than its share.
    let share = 100 + 25 * party.saturating_sub(3).min(2) as u32;
    ((usize::from(level).clamp(1, 4) + party).min(7), worth * party as u32 * share / 100)
}

pub fn fair(level: u8, party: usize, foes: &[Monster]) -> bool {
    let (count, worth) = foes_allowed(level, party);
    (1..=count).contains(&foes.len()) && foes.iter().map(|m| m.stats().xp).sum::<u32>() <= worth
}
