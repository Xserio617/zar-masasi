//! Attacks, monsters and rest. The numbers come from the System Reference
//! Document 5.2.1. Distances are in tiles of 5 feet.

use serde::{Deserialize, Serialize};

use crate::{Ability, Character, Class, Dice, ItemKind, Life, RollMode, RuleError, heal};

/// What a trained hand gets out of a weapon besides wounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mastery {
    /// Even a miss costs the target something.
    Graze,
    /// After a hit the next attack on the target has advantage.
    Vex,
    /// After a hit the target's next attack has disadvantage.
    Sap,
}

/// One way to hurt somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attack {
    pub name: &'static str,
    pub bonus: i32,
    /// How many dice of how many sides.
    pub dice: (u32, u32),
    pub plus: i32,
    /// More dice of another kind, such as poison.
    pub extra: Option<(u32, u32)>,
    /// How far it goes well and how far at all. Without one it needs reach.
    pub range: Option<(usize, usize)>,
    /// Knocks its target over.
    pub trips: bool,
    pub mastery: Option<Mastery>,
    /// Fine enough for a sneak attack.
    pub fine: bool,
    /// The target dodges with a saving throw instead of being hit.
    pub dc: Option<u8>,
    /// Never misses.
    pub sure: bool,
    /// Costs a spell slot.
    pub slot: bool,
}

impl Attack {
    const fn melee(name: &'static str, bonus: i32, dice: (u32, u32), plus: i32) -> Self {
        Self {
            name,
            bonus,
            dice,
            plus,
            extra: None,
            range: None,
            trips: false,
            mastery: None,
            fine: false,
            dc: None,
            sure: false,
            slot: false,
        }
    }

    const fn ranged(
        name: &'static str,
        bonus: i32,
        dice: (u32, u32),
        plus: i32,
        range: (usize, usize),
    ) -> Self {
        Self { range: Some(range), ..Self::melee(name, bonus, dice, plus) }
    }

    const fn with(self, count: u32, sides: u32) -> Self {
        Self { extra: Some((count, sides)), ..self }
    }

    const fn that_trips(self) -> Self {
        Self { trips: true, ..self }
    }
}

/// An attack that was rolled.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Strike {
    /// The d20s, of the target when it dodges. None when it cannot miss.
    pub rolls: Vec<u32>,
    pub kept: u32,
    pub modifier: i32,
    pub sum: i32,
    /// The armour class, or what the target needs to dodge.
    pub against: u8,
    /// Whether the target rolled to dodge.
    pub dodge: bool,
    pub hit: bool,
    pub crit: bool,
    /// The damage dice, none after a miss.
    pub damage: Vec<u32>,
    pub total: i32,
}

fn pool(d: &mut Dice, (count, sides): (u32, u32), twice: bool) -> Vec<u32> {
    (0..if twice { 2 * count } else { count }).map(|_| d.roll(sides)).collect()
}

/// Rolls an attack against an armour class. A twenty always hits and doubles
/// the dice, a one never hits.
pub fn roll_attack(a: &Attack, ac: u8, mode: RollMode, d: &mut Dice) -> Strike {
    let mut rolls = vec![d.roll(20)];
    if mode != RollMode::Normal {
        rolls.push(d.roll(20));
    }
    let kept = match mode {
        RollMode::Disadvantage => rolls.iter().min(),
        _ => rolls.iter().max(),
    };
    let kept = kept.copied().unwrap_or(1);
    let sum = kept as i32 + a.bonus;
    let crit = kept == 20;
    let hit = crit || (kept != 1 && sum >= i32::from(ac));
    let strike = Strike { rolls, kept, modifier: a.bonus, sum, against: ac, hit, crit, ..Strike::default() };
    if hit { wound(a, strike, d) } else { strike }
}

/// Lets the target dodge, or hits for sure.
pub fn roll_spell(a: &Attack, dexterity: i32, d: &mut Dice) -> Strike {
    let Some(dc) = a.dc else {
        return wound(a, Strike { hit: true, ..Strike::default() }, d);
    };
    let kept = d.roll(20);
    let sum = kept as i32 + dexterity;
    let hit = sum < i32::from(dc);
    let strike = Strike {
        rolls: vec![kept],
        kept,
        modifier: dexterity,
        sum,
        against: dc,
        dodge: true,
        hit,
        ..Strike::default()
    };
    if hit { wound(a, strike, d) } else { strike }
}

fn wound(a: &Attack, mut strike: Strike, d: &mut Dice) -> Strike {
    strike.damage = pool(d, a.dice, strike.crit);
    if let Some(extra) = a.extra {
        strike.damage.extend(pool(d, extra, strike.crit));
    }
    strike.total = (strike.damage.iter().sum::<u32>() as i32 + a.plus).max(1);
    strike
}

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
}

/// How many foes, and foes worth how much experience, one hero can face. The
/// worth is that of a low or moderate encounter for a party of one: against two
/// goblins most new heroes lose.
pub fn foes_allowed(level: u8) -> (usize, u32) {
    let worth = match level {
        0 | 1 => 50,
        2 => 100,
        3 => 225,
        4 => 375,
        _ => 750,
    };
    (usize::from(level).clamp(1, 4) + 1, worth)
}

pub fn fair(level: u8, foes: &[Monster]) -> bool {
    let (count, worth) = foes_allowed(level);
    (1..=count).contains(&foes.len()) && foes.iter().map(|m| m.stats().xp).sum::<u32>() <= worth
}

/// What was used up since the last rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spent {
    pub second_wind: u8,
    pub surge: u8,
    pub slots: u8,
    pub hit_dice: u8,
}

impl Character {
    pub fn slots_left(&self) -> u8 {
        let all = match (self.class, self.level) {
            (Class::Fighter | Class::Rogue, _) => 0,
            (_, 0 | 1) => 2,
            (_, 2) => 3,
            (_, 3) => 6,
            (_, 4) => 7,
            _ => 9,
        };
        all - self.spent.slots.min(all)
    }

    pub fn second_winds_left(&self) -> u8 {
        let all = if self.class != Class::Fighter { 0 } else { 2 + u8::from(self.level > 3) };
        all - self.spent.second_wind.min(all)
    }

    pub fn surges_left(&self) -> u8 {
        u8::from(self.class == Class::Fighter && self.level > 1 && self.spent.surge == 0)
    }

    /// Attacks with one action.
    pub fn strikes(&self) -> u32 {
        1 + u32::from(self.class == Class::Fighter && self.level > 4)
    }

    /// Dice of a sneak attack.
    pub fn sneak(&self) -> u32 {
        if self.class == Class::Rogue { u32::from(self.level).div_ceil(2) } else { 0 }
    }

    fn casting(&self) -> i32 {
        self.modifier(if self.class == Class::Cleric { Ability::Wis } else { Ability::Int })
    }

    fn holds(&self, kind: ItemKind) -> bool {
        self.items.iter().any(|i| i.kind == kind && i.count > 0)
    }

    /// Every way to attack: what the bag holds, magic and bare hands.
    pub fn attacks(&self) -> Vec<Attack> {
        use ItemKind::*;
        let (str, dex) = (self.modifier(Ability::Str), self.modifier(Ability::Dex));
        let trained = self.proficiency();
        let fighter = self.class == Class::Fighter;
        let skilled = fighter || self.class == Class::Rogue;
        let weapon = |kind: ItemKind, sides, count, range, fine: bool, simple: bool, mastery| {
            let able = if matches!(range, Some((16, _))) {
                dex
            } else if fine {
                str.max(dex)
            } else {
                str
            };
            let knows = simple || fighter || (fine && self.class == Class::Rogue);
            let bonus = able + if knows { trained } else { 0 };
            Attack {
                range,
                fine: fine || matches!(range, Some((16, _))),
                mastery: if skilled && knows { mastery } else { None },
                ..Attack::melee(kind.name(), bonus, (count, sides), able)
            }
        };
        let staff = if self.wears(Shield) { 6 } else { 8 };
        let (near, thrown, bow) = (None, Some((4, 12)), Some((16, 64)));
        let mut all: Vec<Attack> = [
            (Greatsword, weapon(Greatsword, 6, 2, near, false, false, Some(Mastery::Graze))),
            (Flail, weapon(Flail, 8, 1, near, false, false, Some(Mastery::Sap))),
            (Shortsword, weapon(Shortsword, 6, 1, near, true, false, Some(Mastery::Vex))),
            (Mace, weapon(Mace, 6, 1, near, false, true, Some(Mastery::Sap))),
            (Quarterstaff, weapon(Quarterstaff, staff, 1, near, false, true, None)),
            (Dagger, weapon(Dagger, 4, 1, thrown, true, true, None)),
            (Javelin, weapon(Javelin, 6, 1, Some((6, 24)), false, true, None)),
            (Shortbow, weapon(Shortbow, 6, 1, bow, false, true, Some(Mastery::Vex))),
        ]
        .into_iter()
        .filter(|(kind, _)| self.holds(*kind) && (*kind != Shortbow || self.holds(Arrows)))
        .map(|(_, a)| a)
        .collect();

        let (spell, strong) = (self.casting(), 1 + u32::from(self.level > 4));
        let slots = self.slots_left() > 0;
        match self.class {
            Class::Wizard => {
                all.push(Attack::ranged("fire_bolt", spell + trained, (strong, 10), 0, (24, 24)));
                if slots {
                    let darts = Attack::ranged("magic_missile", 0, (3, 4), 3, (24, 24));
                    all.push(Attack { sure: true, slot: true, ..darts });
                }
            }
            Class::Cleric => {
                let dc = Some((8 + spell + trained).clamp(1, 30) as u8);
                all.push(Attack { dc, ..Attack::ranged("sacred_flame", 0, (strong, 8), 0, (12, 12)) });
                if slots {
                    let bolt = Attack::ranged("guiding_bolt", spell + trained, (4, 6), 0, (24, 24));
                    all.push(Attack { slot: true, mastery: Some(Mastery::Vex), ..bolt });
                }
            }
            Class::Fighter | Class::Rogue => {}
        }
        if !all.iter().any(|a| a.range.is_none()) {
            all.push(Attack::melee("fists", str + trained, (1, 1), str));
        }
        all
    }
}

fn awake(c: &Character) -> Result<(), RuleError> {
    if c.life == Life::Awake { Ok(()) } else { Err(RuleError::NotAwake) }
}

/// A fighter catches their breath.
pub fn second_wind(c: &mut Character, d: &mut Dice) -> Result<(Vec<u32>, i32), RuleError> {
    awake(c)?;
    if c.second_winds_left() == 0 {
        return Err(RuleError::NothingLeft);
    }
    let roll = d.roll(10);
    let total = roll as i32 + i32::from(c.level);
    heal(c, total)?;
    c.spent.second_wind += 1;
    Ok((vec![roll], total))
}

/// A cleric closes their own wounds.
pub fn cure(c: &mut Character, d: &mut Dice) -> Result<(Vec<u32>, i32), RuleError> {
    awake(c)?;
    if c.class != Class::Cleric || c.slots_left() == 0 {
        return Err(RuleError::NothingLeft);
    }
    let rolls = pool(d, (2, 8), false);
    let total = rolls.iter().sum::<u32>() as i32 + c.casting();
    heal(c, total)?;
    c.spent.slots += 1;
    Ok((rolls, total))
}

/// An hour, or a whole night. Returns the hit points that came back.
pub fn rest(c: &mut Character, long: bool, d: &mut Dice) -> Result<i32, RuleError> {
    awake(c)?;
    let before = c.hp;
    if long {
        c.hp = c.max_hp;
        c.spent = Spent::default();
        return Ok(c.hp - before);
    }
    let gain = c.modifier(Ability::Con);
    while c.hp < c.max_hp && c.spent.hit_dice < c.level {
        c.spent.hit_dice += 1;
        heal(c, (d.roll(c.class.hit_die() as u32) as i32 + gain).max(1))?;
    }
    c.spent.second_wind = c.spent.second_wind.saturating_sub(1);
    c.spent.surge = 0;
    Ok(c.hp - before)
}
