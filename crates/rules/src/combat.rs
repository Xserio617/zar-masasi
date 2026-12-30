//! Attacks and how they are rolled. The numbers come from the System Reference
//! Document 5.2.1. Distances are in tiles of 5 feet.

use serde::{Deserialize, Serialize};

use crate::{Ability, Character, Class, Dice, ItemKind, RollMode, Slot, Species};

/// What a trained hand gets out of a weapon besides wounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mastery {
    /// Even a miss costs the target something.
    Graze,
    /// After a hit the next attack on the target has advantage.
    Vex,
    /// After a hit the target's next attack has disadvantage.
    Sap,
    /// After a hit the blade goes on into somebody next to the target.
    Cleave,
    /// The second light weapon strikes without a bonus action.
    Nick,
    /// After a hit the target walks slower.
    Slow,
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
    /// And more again, such as a rune on the blade.
    pub more: Option<(u32, u32)>,
    /// How far it goes well and how far at all. Without one it needs reach.
    pub range: Option<(usize, usize)>,
    /// Knocks its target over.
    pub trips: bool,
    pub mastery: Option<Mastery>,
    /// Fine enough for a sneak attack.
    pub fine: bool,
    /// Light enough for a second one in the other hand.
    pub light: bool,
    /// Good in the hand, and `range` is how far it can be thrown.
    pub thrown: bool,
    /// Moved by Strength.
    pub strong: bool,
    /// The target dodges with a saving throw instead of being hit.
    pub dc: Option<u8>,
    /// It goes for the mind: the saving throw is one of Wisdom, not Dexterity.
    pub wisdom: bool,
    /// It goes for the body: the saving throw is one of Constitution.
    pub body: bool,
    /// Half of the damage gets through a saving throw or a miss.
    pub half: bool,
    /// Bursts after the attack, hit or miss: the dice and what dodges them.
    pub burst: Option<((u32, u32), u8)>,
    /// How often it strikes at once.
    pub beams: u32,
    /// How many dice may be added, one for every die that shows its most.
    pub explodes: u32,
    /// Goes for everybody in front of the attacker.
    pub cone: bool,
    /// Goes for everybody this close to the target. Zero is the target alone.
    pub area: usize,
    /// Heals the friend who needs it most, and spares all friends.
    pub mends: bool,
    /// Half of the harm heals whoever attacks.
    pub drains: bool,
    /// What a target that is hit has to roll to keep its balance.
    pub topples: Option<u8>,
    /// A nineteen is a critical hit as well.
    pub keen: bool,
    /// Never misses.
    pub sure: bool,
    /// Costs a spell slot.
    pub slot: bool,
    /// Whoever attacks rolls a one again.
    pub lucky: bool,
}

impl Attack {
    pub(crate) const fn melee(name: &'static str, bonus: i32, dice: (u32, u32), plus: i32) -> Self {
        Self {
            name,
            bonus,
            dice,
            plus,
            extra: None,
            more: None,
            range: None,
            trips: false,
            mastery: None,
            fine: false,
            light: false,
            thrown: false,
            strong: false,
            dc: None,
            wisdom: false,
            body: false,
            half: false,
            burst: None,
            beams: 1,
            explodes: 0,
            cone: false,
            area: 0,
            mends: false,
            drains: false,
            topples: None,
            keen: false,
            sure: false,
            slot: false,
            lucky: false,
        }
    }

    pub(crate) const fn ranged(
        name: &'static str,
        bonus: i32,
        dice: (u32, u32),
        plus: i32,
        range: (usize, usize),
    ) -> Self {
        Self { range: Some(range), ..Self::melee(name, bonus, dice, plus) }
    }

    pub(crate) const fn with(self, count: u32, sides: u32) -> Self {
        Self { extra: Some((count, sides)), ..self }
    }

    pub(crate) const fn that_trips(self) -> Self {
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

pub(crate) fn pool(d: &mut Dice, (count, sides): (u32, u32), twice: bool) -> Vec<u32> {
    (0..if twice { 2 * count } else { count }).map(|_| d.roll(sides)).collect()
}

/// Rolls an attack against an armour class. A twenty always hits and doubles
/// the dice, a one never hits.
pub fn roll_attack(a: &Attack, ac: u8, mode: RollMode, d: &mut Dice) -> Strike {
    let mut d20 = || match d.roll(20) {
        1 if a.lucky => d.roll(20),
        roll => roll,
    };
    let mut rolls = vec![d20()];
    if mode != RollMode::Normal {
        rolls.push(d20());
    }
    let kept = match mode {
        RollMode::Disadvantage => rolls.iter().min(),
        _ => rolls.iter().max(),
    };
    let kept = kept.copied().unwrap_or(1);
    let sum = kept as i32 + a.bonus;
    let hit = kept == 20 || (kept != 1 && sum >= i32::from(ac));
    let crit = hit && kept >= if a.keen { 19 } else { 20 };
    let strike = Strike { rolls, kept, modifier: a.bonus, sum, against: ac, hit, crit, ..Strike::default() };
    if hit {
        wound(a, strike, d)
    } else if a.half {
        halved(a, strike, d)
    } else {
        strike
    }
}

fn halved(a: &Attack, strike: Strike, d: &mut Dice) -> Strike {
    let strike = wound(a, strike, d);
    Strike { total: strike.total / 2, ..strike }
}

/// Lets the target dodge with what it adds to the saving throw, or hits for
/// sure.
pub fn roll_spell(a: &Attack, modifier: i32, d: &mut Dice) -> Strike {
    let Some(dc) = a.dc else {
        return wound(a, Strike { hit: true, ..Strike::default() }, d);
    };
    let kept = d.roll(20);
    let sum = kept as i32 + modifier;
    let hit = sum < i32::from(dc);
    let strike =
        Strike { rolls: vec![kept], kept, modifier, sum, against: dc, dodge: true, hit, ..Strike::default() };
    if hit {
        wound(a, strike, d)
    } else if a.half {
        halved(a, strike, d)
    } else {
        strike
    }
}

/// Adds the die of a bard to an attack that missed. A one still never hits.
pub fn inspired(a: &Attack, miss: Strike, sides: u32, d: &mut Dice) -> Strike {
    let more = d.roll(sides) as i32;
    let (modifier, sum) = (miss.modifier + more, miss.sum + more);
    let hit = miss.kept != 1 && sum >= i32::from(miss.against);
    let strike = Strike { modifier, sum, hit, ..miss };
    if hit { wound(a, strike, d) } else { strike }
}

fn wound(a: &Attack, mut strike: Strike, d: &mut Dice) -> Strike {
    strike.damage = pool(d, a.dice, strike.crit);
    let mut at = 0;
    let most = strike.damage.len() + a.explodes as usize;
    while strike.damage.len() < most && at < strike.damage.len() {
        if strike.damage[at] == a.dice.1 {
            strike.damage.push(d.roll(a.dice.1));
        }
        at += 1;
    }
    for extra in a.extra.into_iter().chain(a.more) {
        strike.damage.extend(pool(d, extra, strike.crit));
    }
    strike.total = (strike.damage.iter().sum::<u32>() as i32 + a.plus).max(1);
    strike
}

impl Attack {
    /// Whether it is made with a weapon or bare hands and not with magic.
    pub fn armed(&self) -> bool {
        matches!(self.name, "fists" | "flurry" | "shield_bash")
            || ItemKind::ALL.iter().any(|k| k.name() == self.name)
    }

    /// Whether it needs reach or somebody holds on to it.
    pub fn close(&self) -> bool {
        self.range.is_none()
    }
}

impl Character {
    /// Attacks with one action.
    pub fn strikes(&self) -> u32 {
        use Class::*;
        let trained =
            matches!(self.class, Fighter | Barbarian | Monk | Paladin | Ranger | Runeblade | Shieldbearer);
        1 + u32::from(trained && self.level > 4)
    }

    /// Dice of a sneak attack.
    pub fn sneak(&self) -> u32 {
        if self.class == Class::Rogue { u32::from(self.level).div_ceil(2) } else { 0 }
    }

    /// Tiles in a turn.
    pub fn speed(&self) -> usize {
        let long_legs = usize::from(self.species == Species::Goliath);
        let quick = match self.class {
            Class::Monk => self.level > 1,
            Class::Barbarian => self.level > 4 && !self.wears(ItemKind::ChainMail),
            _ => false,
        };
        6 + long_legs + if quick { 2 } else { 0 }
    }

    pub(crate) fn casting(&self) -> i32 {
        use Class::*;
        self.modifier(match self.class {
            Cleric | Druid | Ranger | Witch => Ability::Wis,
            Bard | Paladin | Sorcerer | Warlock => Ability::Cha,
            _ => Ability::Int,
        })
    }

    fn holds(&self, kind: ItemKind) -> bool {
        self.items.iter().any(|i| i.kind == kind && i.count > 0)
    }

    /// An attack with something from the bag.
    fn weapon(&self, kind: ItemKind) -> Option<Attack> {
        use Class::*;
        let w = kind.weapon()?;
        let (str, dex) = (self.modifier(Ability::Str), self.modifier(Ability::Dex));
        let monk = self.class == Monk && !w.bow && (w.simple || w.light);
        // Shillelagh, a cantrip that druids are taken to have up in every fight.
        let blessed = self.class == Druid && kind == ItemKind::Quarterstaff;
        let able = if blessed {
            self.casting()
        } else if w.bow {
            dex
        } else if w.fine || monk {
            str.max(dex)
        } else {
            str
        };
        let masters = matches!(self.class, Fighter | Rogue | Barbarian | Paladin | Ranger);
        let knows = w.simple
            || match self.class {
                Fighter | Barbarian | Paladin | Ranger | Runeblade | Shieldbearer => true,
                Rogue => w.fine || w.light,
                Monk => w.light,
                _ => false,
            };
        let free = !self.worn.iter().any(|worn| worn.slot == Slot::OffHand);
        let sides = if free { w.dice.1.max(w.both_hands) } else { w.dice.1 };
        let sides = if monk { sides.max(self.fist()) } else { sides };
        let sides = if blessed { 8 + 2 * u32::from(self.level > 4) } else { sides };
        let bonus = able + if knows { self.proficiency() } else { 0 };
        Some(Attack {
            range: w.range,
            fine: w.fine || w.bow,
            light: w.light,
            thrown: w.range.is_some() && !w.bow,
            strong: !w.bow && !blessed && able == str,
            mastery: w.mastery.filter(|_| masters && knows),
            ..Attack::melee(kind.name(), bonus, (w.dice.0, sides), able)
        })
    }

    /// The sides of the die a monk strikes with.
    fn fist(&self) -> u32 {
        if self.level > 4 { 8 } else { 6 }
    }

    /// Every way to attack: what the bag holds, magic and bare hands.
    pub fn attacks(&self) -> Vec<Attack> {
        let usable = |k: &ItemKind| {
            self.holds(*k) && (!k.weapon().is_some_and(|w| w.bow) || self.holds(ItemKind::Arrows))
        };
        let mut all: Vec<Attack> =
            ItemKind::ALL.into_iter().filter(usable).filter_map(|k| self.weapon(k)).collect();
        self.add_magic(&mut all);
        self.add_gifts(&mut all);

        let (str, dex) = (self.modifier(Ability::Str), self.modifier(Ability::Dex));
        let trained = self.proficiency();
        if self.class == Class::Monk {
            let able = str.max(dex);
            let fists = Attack::melee("fists", able + trained, (1, self.fist()), able);
            all.push(fists);
            if self.focus_left() > 0 {
                let dc = (8 + trained + self.modifier(Ability::Wis)).clamp(1, 30) as u8;
                let topples = self.on_path(Class::Monk).then_some(dc);
                all.push(Attack { name: "flurry", beams: 2, topples, ..fists });
            }
        } else if !all.iter().any(|a| a.close() || a.thrown) {
            let fists = Attack::melee("fists", str + trained, (1, 1), str);
            all.push(Attack { strong: true, ..fists });
        }
        if self.class == Class::Shieldbearer && self.wears(ItemKind::Shield) {
            let bash = Attack::melee("shield_bash", str + trained, (1, 4), str);
            let topples = Some((8 + trained + str).clamp(1, 30) as u8);
            let mastery = self.on_path(Class::Shieldbearer).then_some(Mastery::Sap);
            all.push(Attack { strong: true, topples, mastery, ..bash });
        }
        let lucky = self.species == Species::Halfling;
        let champion = self.on_path(Class::Fighter);
        all.into_iter().map(|a| Attack { lucky, keen: champion && a.armed(), ..a }).collect()
    }

    fn add_magic(&self, all: &mut Vec<Attack>) {
        let (spell, grown) = (self.casting(), 1 + u32::from(self.level > 4));
        let bonus = spell + self.proficiency();
        let dc = (8 + bonus).clamp(1, 30) as u8;
        let cantrip = |name, sides, far| Attack::ranged(name, bonus, (grown, sides), 0, (far, far));
        let slot =
            |name, dice, far| Attack { slot: true, ..Attack::ranged(name, bonus, dice, 0, (far, far)) };
        let saved = |a: Attack| Attack { bonus: 0, dc: Some(dc), ..a };
        let (small, big) = match self.class {
            Class::Wizard => {
                let darts = Attack { sure: true, bonus: 0, plus: 3, ..slot("magic_missile", (3, 4), 24) };
                (Attack { half: self.on_path(Class::Wizard), ..cantrip("fire_bolt", 10, 24) }, darts)
            }
            Class::Cleric => {
                let bolt = Attack { mastery: Some(Mastery::Vex), ..slot("guiding_bolt", (4, 6), 24) };
                (saved(cantrip("sacred_flame", 8, 12)), bolt)
            }
            Class::Bard => {
                let mock = saved(cantrip("vicious_mockery", 6, 12));
                let whispers = saved(slot("dissonant_whispers", (3, 6), 12));
                (
                    Attack { wisdom: true, mastery: Some(Mastery::Sap), ..mock },
                    Attack { wisdom: true, half: true, ..whispers },
                )
            }
            Class::Druid => {
                let knife = Attack { burst: Some(((2, 6), dc)), ..slot("ice_knife", (1, 10), 12) };
                if self.on_path(Class::Druid) && self.channels_left() > 0 {
                    let thorns = saved(Attack::ranged("lands_aid", 0, (2, 6), 0, (12, 12)));
                    all.push(Attack { body: true, half: true, area: 2, mends: true, ..thorns });
                }
                (cantrip("starry_wisp", 8, 12), knife)
            }
            Class::Sorcerer => {
                let burst = Attack { explodes: spell.max(0) as u32, ..cantrip("sorcerous_burst", 8, 24) };
                (burst, slot("chromatic_orb", (3, 8), 18))
            }
            Class::Warlock => {
                let blast = Attack { dice: (1, 10), beams: grown, ..cantrip("eldritch_blast", 10, 24) };
                return all.push(blast);
            }
            Class::Alchemist => {
                let plus = if self.on_path(Class::Alchemist) { spell.max(0) } else { 0 };
                let fire = Attack { half: true, area: 1, ..saved(slot("fire_flask", (3, 8), 12)) };
                (Attack { plus, half: true, ..saved(cantrip("acid_flask", 8, 6)) }, Attack { plus, ..fire })
            }
            Class::Witch => {
                let drain = Attack { half: true, drains: true, ..saved(slot("life_drain", (3, 6), 12)) };
                (Attack { body: true, ..saved(cantrip("wither", 10, 12)) }, Attack { body: true, ..drain })
            }
            _ => return,
        };
        all.push(small);
        if self.slots_left() > 0 {
            all.push(big);
        }
    }

    /// What the species can do.
    fn add_gifts(&self, all: &mut Vec<Attack>) {
        let grown = 1 + u32::from(self.level > 4);
        let trained = self.proficiency();
        match self.species {
            Species::Tiefling if self.class != Class::Wizard => {
                let best = [Ability::Int, Ability::Wis, Ability::Cha].map(|a| self.modifier(a));
                let best = best.into_iter().max().unwrap_or(0);
                all.push(Attack::ranged("fire_bolt", best + trained, (grown, 10), 0, (24, 24)));
            }
            Species::Dragonborn if self.breaths_left() > 0 => {
                let dc = (8 + self.modifier(Ability::Con) + trained).clamp(1, 30) as u8;
                let breath = Attack::ranged("breath", 0, (grown, 10), 0, (3, 3));
                all.push(Attack { dc: Some(dc), half: true, cone: true, ..breath });
            }
            _ => {}
        }
    }
}
