//! What happens in a fight, blow by blow. The player moves the hero, the
//! program everybody else.

use zar_rules::{
    Ability, Attack, Character, Class, Dice, Item, ItemKind, Life, Mastery, RollMode, Skill, Strike, cure,
    damage, death_save, gain, heal, healing_word, inspired, lay_on_hands, put_on, roll_attack, roll_spell,
    second_wind,
};

use crate::{
    Aid, Choice, Fate, Fight, FightAction, FightError, FightEvent, FightView, FoeView, FriendView, Map,
    Outcome, Spot, Target,
    fight::{Turn, Who},
    state::same_name,
};

/// How far a word of healing or encouragement carries, and a mark.
const CALL: usize = 12;
const MARK: usize = 18;
/// Rounds companions fight on over a hero who lies there.
const PATIENCE: u32 = 30;

/// What an attack takes from the turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cost {
    Action,
    Strike,
    OffHand,
    /// The other hand strikes along with the first.
    Nick,
    /// A monk's fists.
    Bonus,
}

pub(crate) struct Arena<'a> {
    /// The hero, then the companions in the order of the fight.
    team: &'a mut [Character],
    map: &'a mut Map,
    fight: &'a mut Fight,
    dice: &'a mut Dice,
    /// The friend who acts.
    now: usize,
    pub events: Vec<FightEvent>,
}

fn away(a: Spot, b: Spot) -> usize {
    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
}

fn percent(hp: i32, of: i32) -> u32 {
    (hp.max(0) as u32 * 100).div_ceil(of.max(1) as u32)
}

fn item(name: &str) -> Option<ItemKind> {
    ItemKind::ALL.into_iter().find(|k| k.name() == name)
}

fn mode(better: bool, worse: bool) -> RollMode {
    match (better, worse) {
        (true, false) => RollMode::Advantage,
        (false, true) => RollMode::Disadvantage,
        _ => RollMode::Normal,
    }
}

/// Percent of the rolls that hit.
fn chance(a: &Attack, ac: u8, save: i32, mode: RollMode) -> u32 {
    if a.sure {
        return 100;
    }
    if let Some(dc) = a.dc {
        return (i32::from(dc) - save - 1).clamp(0, 20) as u32 * 5;
    }
    let hits = (21 - (i32::from(ac) - a.bonus)).clamp(1, 19) as u32;
    match mode {
        RollMode::Normal => hits * 5,
        RollMode::Advantage => 100 - (20 - hits).pow(2) / 4,
        RollMode::Disadvantage => hits.pow(2) / 4,
    }
}

/// Whether something lies in a cone that opens towards a target. It is as wide
/// as it is long.
fn in_cone(from: Spot, towards: Spot, length: usize, s: Spot) -> bool {
    let vector = |to: Spot| (to.x as f64 - from.x as f64, to.y as f64 - from.y as f64);
    let ((ax, ay), (bx, by)) = (vector(towards), vector(s));
    let sizes = ax.hypot(ay) * bx.hypot(by);
    s != from && away(from, s) <= length && ax * bx + ay * by >= 0.89 * sizes
}

impl<'a> Arena<'a> {
    pub fn new(
        team: &'a mut [Character],
        map: &'a mut Map,
        fight: &'a mut Fight,
        dice: &'a mut Dice,
    ) -> Self {
        Self { team, map, fight, dice, now: 0, events: vec![] }
    }

    fn over(&self) -> bool {
        self.fight.result.is_some()
    }

    /// Whoever acts, and how it stands with them.
    fn c(&self) -> &Character {
        &self.team[self.now]
    }

    fn turn(&self) -> &Turn {
        self.fight.turn(self.now)
    }

    fn turn_mut(&mut self) -> &mut Turn {
        self.fight.turn_mut(self.now)
    }

    fn here(&self) -> Spot {
        self.spot(self.now)
    }

    fn person(&self, name: &str) -> Spot {
        self.map.people.iter().find(|p| same_name(&p.name, name)).map_or(self.map.player, |p| p.at)
    }

    fn spot(&self, friend: usize) -> Spot {
        if friend == 0 { self.map.player } else { self.person(&self.team[friend].name) }
    }

    fn at(&self, foe: usize) -> Spot {
        self.person(&self.fight.foes[foe].name)
    }

    fn awake(&self, friend: usize) -> bool {
        self.team[friend].life == Life::Awake
    }

    /// The friends who can still act.
    fn up(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.team.len()).filter(|&i| self.awake(i))
    }

    fn friend(&self, name: &str) -> Option<usize> {
        self.team.iter().position(|c| same_name(&c.name, name.trim()))
    }

    fn touches(&self, friend: usize, foe: usize) -> bool {
        self.map.adjacent(self.spot(friend), self.at(foe))
    }

    /// The attacks of whoever acts, with what lies on their weapon.
    fn ways(&self) -> Vec<Attack> {
        let (c, turn) = (self.c(), self.turn());
        let blessing = if turn.blessed { c.modifier(Ability::Cha).max(1) } else { 0 };
        let rune = turn.runed.then_some((1, 4));
        let ready = |a: Attack| match a.armed() {
            true => Attack { bonus: a.bonus + blessing, more: rune, ..a },
            false => a,
        };
        c.attacks().into_iter().map(ready).collect()
    }

    fn in_reach(&self, foe: usize) -> bool {
        self.touches(self.now, foe)
    }

    fn pressed(&self) -> bool {
        self.fight.standing().any(|i| self.in_reach(i))
    }

    fn did(&mut self, what: &str) {
        let name = self.c().name.clone();
        self.events.push(FightEvent::Did { name, what: what.to_owned() });
    }

    /// What the player chose. When the turn has nothing more to offer, it is
    /// everybody else's.
    pub fn act(&mut self, action: &FightAction) -> Result<(), FightError> {
        let begun = self.fight.round > 0;
        if begun == (*action == FightAction::Begin) {
            return Err(FightError::NotNow);
        }
        match action {
            FightAction::Begin => self.begin(),
            FightAction::End => self.pass_turn(),
            _ => {
                self.perform(action)?;
                if !self.over() && (!self.awake(0) || self.nothing_left()) {
                    self.pass_turn();
                }
            }
        }
        Ok(())
    }

    /// One thing the friend whose turn it is does.
    fn perform(&mut self, action: &FightAction) -> Result<(), FightError> {
        match action {
            FightAction::Attack { with, target } => self.attack(with, target)?,
            FightAction::Approach { target } => {
                let foe = self.fight.find(target).ok_or(FightError::NotNow)?;
                let mut path = self.path_to(foe).ok_or(FightError::NotNow)?;
                path.truncate(self.turn().moves + 1);
                if path.len() < 2 {
                    return Err(FightError::NotNow);
                }
                self.walk(&path);
            }
            FightAction::Dash => {
                if self.c().nimble() && self.turn().bonus {
                    self.spend_bonus()?;
                } else {
                    self.spend_action()?;
                }
                self.turn_mut().moves += self.c().speed();
                self.did("dash");
            }
            FightAction::Dodge => {
                self.spend_action()?;
                self.turn_mut().dodging = true;
                self.did("dodge");
            }
            FightAction::Retreat => self.retreat()?,
            FightAction::SecondWind => {
                if self.c().hp >= self.c().max_hp {
                    return Err(FightError::NotNow);
                }
                self.spend_bonus()?;
                let healed = second_wind(&mut self.team[self.now], self.dice);
                let (rolls, total) = healed.map_err(|_| FightError::NotNow)?;
                self.healed(self.now, "second_wind", rolls, total);
            }
            FightAction::Cure { target } => self.mend("cure", target.as_deref())?,
            FightAction::HealingWord { target } => self.mend("healing_word", target.as_deref())?,
            FightAction::LayOnHands { target } => self.mend("lay_on_hands", target.as_deref())?,
            FightAction::Surge => {
                if self.turn().action || self.c().surges_left() == 0 {
                    return Err(FightError::NotNow);
                }
                self.team[self.now].spent.surge += 1;
                self.turn_mut().action = true;
                self.did("surge");
            }
            FightAction::Inspire { target } => {
                let friend =
                    self.friend(target).filter(|&i| self.can_inspire(i)).ok_or(FightError::NotNow)?;
                self.spend_bonus()?;
                self.team[self.now].spent.inspiration += 1;
                self.fight.turn_mut(friend).inspired = self.c().inspiration();
                self.did("inspire");
            }
            FightAction::Mark { target } => {
                let foe = self.fight.find(target).filter(|&i| self.can_mark(i)).ok_or(FightError::NotNow)?;
                self.spend_bonus()?;
                // A mark whose foe has fallen moves on for nothing.
                if !self.turn().marking {
                    self.team[self.now].spend_mark();
                }
                let name = self.fight.foes[foe].name.clone();
                (self.turn_mut().marking, self.turn_mut().quarry) = (true, Some(name));
                self.did(if self.c().class == Class::Warlock { "hex" } else { "mark" });
            }
            FightAction::EvilEye { target } => {
                let foe = self.fight.find(target).filter(|&i| self.can_eye(i)).ok_or(FightError::NotNow)?;
                self.spend_bonus()?;
                self.team[self.now].spent.eye += 1;
                let at = self.at(foe);
                let near = |&i: &usize| i != foe && away(at, self.at(i)) <= 2;
                let second = self.fight.standing().filter(near).min_by_key(|&i| away(at, self.at(i)));
                let second = second.filter(|_| self.c().on_path(Class::Witch));
                for i in std::iter::once(foe).chain(second) {
                    (self.fight.foes[i].open, self.fight.foes[i].shaken) = (true, true);
                }
                self.did("evil_eye");
            }
            FightAction::Aim => {
                if !self.can_aim() {
                    return Err(FightError::NotNow);
                }
                self.spend_bonus()?;
                (self.turn_mut().aiming, self.turn_mut().moves) = (true, 0);
                self.did("aim");
            }
            FightAction::RuneEdge => {
                if self.turn().runed || self.c().runes_left() == 0 {
                    return Err(FightError::NotNow);
                }
                self.spend_bonus()?;
                self.team[self.now].spent.rune += 1;
                self.turn_mut().runed = true;
                self.did("rune_edge");
            }
            FightAction::RuneWard => {
                if self.c().runes_left() == 0 {
                    return Err(FightError::NotNow);
                }
                self.spend_bonus()?;
                self.team[self.now].spent.rune += 1;
                let spare = self.dice.roll(8) as i32 + self.c().modifier(Ability::Int).max(0);
                self.guarded(self.now, spare);
                self.did("rune_ward");
            }
            FightAction::Brace => {
                if self.c().braces_left() == 0 {
                    return Err(FightError::NotNow);
                }
                self.spend_bonus()?;
                self.team[self.now].spent.brace += 1;
                let c = self.c();
                let spare = i32::from(c.level) + c.proficiency() + c.modifier(Ability::Con).max(0);
                self.guarded(self.now, spare);
                self.did("brace");
            }
            FightAction::SacredWeapon => {
                if !self.can_bless() {
                    return Err(FightError::NotNow);
                }
                self.team[self.now].spent.channel += 1;
                self.turn_mut().blessed = true;
                self.did("sacred_weapon");
            }
            FightAction::Rage => {
                if !self.can_rage() {
                    return Err(FightError::NotNow);
                }
                self.spend_bonus()?;
                self.team[self.now].spent.rage += 1;
                self.turn_mut().raging = true;
                self.did("rage");
            }
            FightAction::Reckless => {
                if !self.can_be_reckless() {
                    return Err(FightError::NotNow);
                }
                self.turn_mut().reckless = true;
                self.did("reckless");
            }
            FightAction::Smite => self.smite()?,
            FightAction::Sorcery => {
                if self.turn().sorcery || self.c().sorceries_left() == 0 {
                    return Err(FightError::NotNow);
                }
                self.spend_bonus()?;
                self.team[self.now].spent.sorcery += 1;
                self.turn_mut().sorcery = true;
                self.did("sorcery");
            }
            FightAction::Rush => {
                if self.c().rushes_left() == 0 {
                    return Err(FightError::NotNow);
                }
                self.spend_bonus()?;
                self.team[self.now].spent.rush += 1;
                let (steps, spare) = (self.c().speed(), self.c().proficiency());
                self.turn_mut().moves += steps;
                self.guarded(self.now, spare);
                self.did("rush");
            }
            FightAction::PatientDefense => {
                if self.c().focus_left() == 0 {
                    return Err(FightError::NotNow);
                }
                self.spend_bonus()?;
                self.team[self.now].spent.focus += 1;
                (self.turn_mut().dodging, self.turn_mut().disengaged) = (true, true);
                self.did("dodge");
            }
            FightAction::Flee => self.flee()?,
            FightAction::Begin | FightAction::End => return Err(FightError::NotNow),
        }
        Ok(())
    }

    /// Spare hit points do not add up.
    fn guarded(&mut self, friend: usize, spare: i32) {
        let turn = self.fight.turn_mut(friend);
        turn.spare = turn.spare.max(spare);
    }

    fn spend_action(&mut self) -> Result<(), FightError> {
        std::mem::take(&mut self.turn_mut().action).then_some(()).ok_or(FightError::NotNow)
    }

    fn spend_bonus(&mut self) -> Result<(), FightError> {
        std::mem::take(&mut self.turn_mut().bonus).then_some(()).ok_or(FightError::NotNow)
    }

    // --- whose turn it is ---

    fn begin(&mut self) {
        for i in 0..self.team.len() {
            let initiative = self.dice.roll(20) as i32 + self.team[i].modifier(Ability::Dex);
            self.fight.turn_mut(i).initiative = initiative;
        }
        for foe in &mut self.fight.foes {
            foe.initiative = self.dice.roll(20) as i32 + foe.kind.stats().dexterity;
        }
        self.fight.round = 1;
        let order = self.fight.named_order(&self.team[0].name);
        self.events.push(FightEvent::Initiative { order });
        self.go_on(0);
    }

    fn pass_turn(&mut self) {
        let hero = self.fight.order().iter().position(|&w| w == Who::Friend(0)).unwrap_or(0);
        self.go_on(hero + 1);
    }

    /// Lets everybody else act until it is the hero's turn again.
    fn go_on(&mut self, mut next: usize) {
        let order = self.fight.order();
        let start = self.fight.round;
        while !self.over() {
            if next >= order.len() {
                next = 0;
                self.fight.round += 1;
                self.events.push(FightEvent::Round { round: self.fight.round });
            }
            match order[next] {
                Who::Foe(foe) if self.fight.foes[foe].fate == Fate::Standing => self.foe_turn(foe),
                Who::Foe(_) => {}
                Who::Friend(friend) => {
                    let ready = self.friend_begins(friend);
                    if ready && friend == 0 {
                        return;
                    }
                    if ready {
                        self.ally_turn();
                    }
                }
            }
            if self.fight.round > start + PATIENCE {
                // Neither side gets at the other, so the foes give up.
                for foe in self.fight.standing().collect::<Vec<_>>() {
                    self.gone(foe);
                }
            }
            next += 1;
        }
        self.now = 0;
    }

    /// Whether a friend can act in the turn that begins.
    fn friend_begins(&mut self, friend: usize) -> bool {
        self.now = friend;
        if let Life::Dying { .. } = self.c().life {
            let Ok(roll) = death_save(&mut self.team[friend], self.dice) else { return false };
            let name = self.c().name.clone();
            self.events.push(FightEvent::DeathSave { name, roll });
            if self.c().life == Life::Dead {
                self.dies();
            }
        }
        if !self.awake(friend) || self.over() {
            return false;
        }
        let old = std::mem::take(self.turn_mut());
        let speed = self.c().speed();
        *self.turn_mut() = Turn {
            initiative: old.initiative,
            // Getting up takes half of the movement.
            moves: if old.prone { speed / 2 } else { speed },
            action: true,
            bonus: true,
            raging: old.raging,
            sorcery: old.sorcery,
            runed: old.runed,
            blessed: old.blessed,
            marking: old.marking,
            quarry: old.quarry,
            inspired: old.inspired,
            spare: old.spare,
            ..Turn::default()
        };
        if old.prone {
            self.did("stand");
        }
        true
    }

    /// Whether the turn has nothing more to offer.
    fn nothing_left(&self) -> bool {
        let turn = self.turn();
        let steps = turn.moves > 0 && !self.pressed();
        let others = self.others();
        let more = ["second_wind", "surge", "rage", "smite", "patient_defense", "rune_ward", "brace"];
        !turn.action
            && !steps
            && !more.iter().any(|m| others.contains(m))
            && self.aid().is_empty()
            && self.choices().is_empty()
    }

    // --- a friend ---

    fn cost(&self, a: &Attack) -> Option<Cost> {
        let turn = self.turn();
        if matches!(a.name, "flurry" | "shield_bash") {
            return turn.bonus.then_some(Cost::Bonus);
        }
        if (a.armed() || a.cone) && turn.strikes > 0 {
            return Some(Cost::Strike);
        }
        if turn.action {
            return Some(Cost::Action);
        }
        if a.name == "fists" && self.c().class == Class::Monk {
            return turn.bonus.then_some(Cost::Bonus);
        }
        let other = |used: &String| {
            used != a.name || self.c().items.iter().any(|i| i.kind.name() == a.name && i.count > 1)
        };
        if !a.light || !turn.light.as_ref().is_some_and(other) {
            return None;
        }
        if a.mastery == Some(Mastery::Nick) { Some(Cost::Nick) } else { turn.bonus.then_some(Cost::OffHand) }
    }

    /// The way next to a foe, both ends included.
    fn path_to(&self, foe: usize) -> Option<Vec<Spot>> {
        let goal = self.at(foe);
        self.map.way(self.here(), |s| self.map.adjacent(s, goal))
    }

    /// How an attack on a foe would go: how it is rolled and the way there.
    /// None when it cannot be done.
    fn aim(&self, a: &Attack, foe: usize) -> Option<(RollMode, Option<Vec<Spot>>)> {
        let (from, to, turn) = (self.here(), self.at(foe), self.turn());
        let magic = self.c().class == Class::Sorcerer && turn.sorcery && !a.armed() && a.dc.is_none();
        let better = self.fight.foes[foe].open || (turn.reckless && a.strong) || magic || turn.aiming;
        if let (true, Some((length, _))) = (a.cone, a.range) {
            let friends = (0..self.team.len()).filter(|&i| i != self.now);
            let mut burnt = friends.filter(|&i| in_cone(from, to, length, self.spot(i)));
            let fits = away(from, to) <= length && self.map.sees(from, to) && burnt.next().is_none();
            return fits.then_some((RollMode::Normal, None));
        }
        // Whoever throws fire keeps it away from friends, and from themselves.
        let burnt = |i: usize| self.team[i].life != Life::Dead && away(self.spot(i), to) <= a.area;
        if a.area > 0 && !a.mends && (0..self.team.len()).any(burnt) {
            return None;
        }
        if self.in_reach(foe) {
            let clumsy = !a.close() && !a.thrown && a.dc.is_none();
            return Some((mode(better, clumsy), None));
        }
        if let Some((well, at_all)) = a.range {
            let far = away(from, to);
            if far > at_all || !self.map.sees(from, to) {
                return None;
            }
            let clumsy = a.dc.is_none() && (far > well || self.pressed());
            return Some((mode(better, clumsy), None));
        }
        let path = self.path_to(foe).filter(|p| p.len() <= turn.moves + 1)?;
        Some((mode(better, false), Some(path)))
    }

    fn save(&self, a: &Attack, foe: usize) -> i32 {
        let kind = self.fight.foes[foe].kind;
        if a.wisdom {
            kind.wisdom()
        } else if a.body {
            kind.constitution()
        } else {
            kind.stats().dexterity
        }
    }

    fn choices(&self) -> Vec<Choice> {
        let choice = |a: Attack| {
            let cost = self.cost(&a)?;
            let targets: Vec<Target> = self
                .fight
                .standing()
                .filter_map(|i| {
                    let foe = &self.fight.foes[i];
                    let (mode, path) = self.aim(&a, i)?;
                    let chance = chance(&a, foe.kind.stats().ac, self.save(&a, i), mode);
                    Some(Target { name: foe.name.clone(), chance, walks: path.is_some() })
                })
                .collect();
            let other_hand = matches!(cost, Cost::OffHand | Cost::Nick);
            let raging = if self.turn().raging && a.strong { 2 } else { 0 };
            let plus = raging + if other_hand { a.plus.min(0) } else { a.plus };
            let dice = (0..a.beams)
                .map(|_| a.dice)
                .chain(a.extra)
                .chain(a.more)
                .chain(a.burst.map(|b| b.0))
                .collect();
            let off_hand = matches!(cost, Cost::OffHand | Cost::Bonus);
            let with = a.name.to_owned();
            (!targets.is_empty()).then_some(Choice { with, dice, plus, slot: a.slot, off_hand, targets })
        };
        self.ways().into_iter().filter_map(choice).collect()
    }

    fn attack(&mut self, with: &str, target: &str) -> Result<(), FightError> {
        let foe = self.fight.find(target).ok_or(FightError::NotNow)?;
        let mut a = self.ways().into_iter().find(|a| a.name == with).ok_or(FightError::NotNow)?;
        let cost = self.cost(&a).ok_or(FightError::NotNow)?;
        let (_, path) = self.aim(&a, foe).ok_or(FightError::NotNow)?;
        if let Some(path) = path {
            self.walk(&path);
            if self.over() || !self.awake(self.now) || !self.in_reach(foe) {
                return Ok(());
            }
        }
        match cost {
            Cost::Action => {
                self.spend_action()?;
                let strikes = if a.armed() || a.cone { self.c().strikes() - 1 } else { 0 };
                self.turn_mut().strikes = strikes;
                self.turn_mut().light = a.light.then(|| a.name.to_owned());
            }
            Cost::Strike => self.turn_mut().strikes -= 1,
            Cost::Bonus => self.spend_bonus()?,
            Cost::OffHand | Cost::Nick => {
                if cost == Cost::OffHand {
                    self.spend_bonus()?;
                }
                self.turn_mut().light = None;
                a.plus = a.plus.min(0);
            }
        }
        let spent = &mut self.team[self.now].spent;
        spent.slots += u8::from(a.slot);
        spent.focus += u8::from(a.name == "flurry");
        spent.breath += u8::from(a.cone);
        spent.channel += u8::from(a.mends);
        let thrown = a.thrown && !self.in_reach(foe);
        if let Some(kind) = item(a.name) {
            if !self.c().worn.iter().any(|w| w.item == a.name) {
                let _ = put_on(&mut self.team[self.now], a.name);
            }
            if thrown {
                self.use_up(kind);
            } else if !a.close() && !a.thrown {
                self.use_up(ItemKind::Arrows);
            }
        }
        if a.mends {
            self.lend_life(a.name, a.dice);
        }
        if a.cone || a.area > 0 {
            let (from, to) = (self.here(), self.at(foe));
            let length = a.range.map_or(0, |r| r.0);
            let caught = |&i: &usize| {
                let at = self.at(i);
                i == foe || if a.cone { in_cone(from, to, length, at) } else { away(at, to) <= a.area }
            };
            for i in self.fight.standing().filter(caught).collect::<Vec<_>>() {
                self.strike(&a, i, RollMode::Normal, false);
            }
            return Ok(());
        }
        for _ in 0..a.beams {
            if self.over() || self.fight.foes[foe].fate != Fate::Standing {
                break;
            }
            // The way or the blow before may have changed how it stands.
            let Some((mode, _)) = self.aim(&a, foe) else { break };
            self.strike(&a, foe, mode, false);
        }
        Ok(())
    }

    /// Takes one from the hero's bag. Companions look after their own things.
    fn use_up(&mut self, kind: ItemKind) {
        if self.now != 0 {
            return;
        }
        let c = &mut self.team[0];
        let Some(pile) = c.items.iter_mut().find(|i| i.kind == kind) else { return };
        pile.count = pile.count.saturating_sub(1);
        c.items.retain(|i| i.count > 0);
        c.check_gear();
        match self.fight.hurled.iter_mut().find(|i| i.kind == kind) {
            Some(pile) => pile.count += 1,
            None => self.fight.hurled.push(Item { kind, count: 1 }),
        }
    }

    /// The friend whose turn it is, or who reacts, strikes a foe.
    fn strike(&mut self, a: &Attack, foe: usize, mode: RollMode, reaction: bool) {
        let plain = *a;
        let mut a = *a;
        let rolled = !a.sure && a.dc.is_none();
        let name = self.fight.foes[foe].name.clone();
        let helped = || self.up().any(|i| i != self.now && self.touches(i, foe));
        let chance = mode == RollMode::Advantage || (mode == RollMode::Normal && helped());
        let sneaks = self.c().sneak() > 0 && a.fine && a.armed() && chance && !self.turn().sneaked;
        if sneaks {
            a.extra = Some((self.c().sneak(), 6));
        } else if rolled && self.turn().quarry.as_ref() == Some(&name) {
            a.extra = Some((1, 6));
        }
        if self.turn().raging && a.strong {
            a.plus += 2;
        }
        // What a class adds to one hit in a turn.
        let (c, turn) = (self.c(), self.turn());
        let hurt = self.fight.foes[foe].hp < self.fight.foes[foe].kind.stats().hp;
        let fresh = a.armed() && !turn.special;
        let wild = turn.raging && turn.reckless && a.strong && !reaction;
        let frenzy = fresh && c.on_path(Class::Barbarian) && wild;
        let hunts = fresh && c.on_path(Class::Ranger) && hurt;
        let echoes = fresh && c.on_path(Class::Runeblade) && turn.runed;
        if frenzy {
            a.extra = Some((2, 6));
        }
        if hunts {
            a.more = Some((1, 8));
        }
        let (stats, save) = (self.fight.foes[foe].kind.stats(), self.save(&a, foe));
        let mut strike = if rolled {
            self.fight.foes[foe].open = false;
            self.turn_mut().aiming = false;
            roll_attack(&a, stats.ac, mode, self.dice)
        } else {
            roll_spell(&a, save, self.dice)
        };
        if rolled && !strike.hit && strike.kept != 1 && self.turn().inspired > 0 {
            let sides = std::mem::take(&mut self.turn_mut().inspired);
            strike = inspired(&a, strike, sides, self.dice);
            self.did("inspired");
        }
        let (hit, crit, total) = (strike.hit, strike.crit, strike.total);
        self.landed(foe, a.name, strike, reaction);
        if hit {
            self.turn_mut().sneaked |= sneaks;
            self.turn_mut().special |= frenzy || hunts || echoes;
            let target = &mut self.fight.foes[foe];
            match a.mastery {
                Some(Mastery::Vex) => target.open = true,
                Some(Mastery::Sap) => target.shaken = true,
                Some(Mastery::Slow) => target.slowed = true,
                _ => {}
            }
            target.shaken |= echoes;
        } else if a.mastery == Some(Mastery::Graze) && a.plus > 0 {
            let left = percent(self.fight.foes[foe].hp - a.plus, stats.hp);
            let by = self.c().name.clone();
            self.events.push(FightEvent::Graze { name: by, target: name.clone(), total: a.plus, left });
            self.hurt(foe, a.plus);
        }
        let blood = total.min(self.fight.foes[foe].hp) / 2;
        if total > 0 {
            self.hurt(foe, total);
        }
        if a.drains {
            self.mended(self.now, a.name, vec![], blood);
        }
        let stands = |arena: &Self| !arena.over() && arena.fight.foes[foe].fate == Fate::Standing;
        if hit && a.armed() && !reaction && self.in_reach(foe) {
            self.turn_mut().landed = stands(self).then_some((name, crit));
        }
        if let (true, true, Some(dc)) = (hit, stands(self), a.topples) {
            self.topple(foe, dc);
        }
        if let (true, Some((dice, dc))) = (stands(self), a.burst) {
            let burst = Attack { dice, dc: Some(dc), burst: None, extra: None, more: None, ..a };
            let strike = roll_spell(&burst, stats.dexterity, self.dice);
            let total = strike.total;
            self.landed(foe, a.name, strike, false);
            if total > 0 {
                self.hurt(foe, total);
            }
        }
        if hit && a.name == "dissonant_whispers" && stands(self) {
            self.drive_away(foe);
        }
        if hit && a.mastery == Some(Mastery::Cleave) && !self.over() && !self.turn().cleaved {
            self.cleave(&plain, foe);
        }
    }

    /// Knocks a foe off its feet unless it keeps its balance. Until it stands
    /// firm again it is easier to hit and slower.
    fn topple(&mut self, foe: usize, dc: u8) {
        let f = &mut self.fight.foes[foe];
        if self.dice.roll(20) as i32 + f.kind.stats().dexterity >= i32::from(dc) {
            return;
        }
        (f.open, f.slowed) = (true, true);
        let name = f.name.clone();
        self.events.push(FightEvent::Did { name, what: "toppled".to_owned() });
    }

    /// The land gives new strength to whoever needs it most.
    fn lend_life(&mut self, with: &str, (count, sides): (u32, u32)) {
        let hurt = |&i: &usize| {
            let c = &self.team[i];
            let near = away(self.here(), self.spot(i)) <= CALL;
            c.life != Life::Dead && c.hp < c.max_hp && near
        };
        let worst = |&i: &usize| self.team[i].hp * 100 / self.team[i].max_hp.max(1);
        let Some(friend) = (0..self.team.len()).filter(hurt).min_by_key(worst) else { return };
        let rolls: Vec<u32> = (0..count).map(|_| self.dice.roll(sides)).collect();
        let total = rolls.iter().sum::<u32>() as i32;
        self.mended(friend, with, rolls, total);
    }

    /// Gives back hit points, no more than are missing. Whoever lay there has
    /// to get up first.
    fn mended(&mut self, friend: usize, with: &str, rolls: Vec<u32>, total: i32) {
        let lay = !self.awake(friend);
        let c = &mut self.team[friend];
        let total = total.min(c.max_hp - c.hp);
        if total < 1 || heal(c, total).is_err() {
            return;
        }
        if lay {
            self.fight.turn_mut(friend).prone = true;
        }
        self.healed(friend, with, rolls, total);
    }

    fn landed(&mut self, foe: usize, with: &str, strike: Strike, reaction: bool) {
        let f = &self.fight.foes[foe];
        self.events.push(FightEvent::Attack {
            left: percent(f.hp - strike.total, f.kind.stats().hp),
            name: self.c().name.clone(),
            target: f.name.clone(),
            with: with.to_owned(),
            strike,
            reaction,
        });
    }

    /// The axe goes on into somebody who stands next to the first one.
    fn cleave(&mut self, a: &Attack, foe: usize) {
        // Whoever has just fallen is no longer on the map.
        let first = self.fight.foes[foe].fell.unwrap_or_else(|| self.at(foe));
        let near = |i: &usize| *i != foe && self.in_reach(*i) && self.map.adjacent(first, self.at(*i));
        let Some(next) = self.fight.standing().find(near) else { return };
        self.turn_mut().cleaved = true;
        let more = Attack { plus: 0, mastery: None, ..*a };
        if let Some((mode, _)) = self.aim(&more, next) {
            self.strike(&more, next, mode, false);
        }
    }

    /// A voice in its head makes a foe run as far as it can.
    fn drive_away(&mut self, foe: usize) {
        if std::mem::replace(&mut self.fight.foes[foe].reacted, true) {
            return;
        }
        let (from, here) = (self.at(foe), self.here());
        let reach = self.map.reach(from, self.fight.foes[foe].kind.stats().speed);
        let Some(to) = reach.into_iter().rev().max_by_key(|&s| away(s, here)) else { return };
        if away(to, here) <= away(from, here) {
            return;
        }
        self.parting_blows(foe);
        if let (true, Some(path)) =
            (self.fight.foes[foe].fate == Fate::Standing, self.map.way(from, |s| s == to))
        {
            self.moves(foe, path);
        }
    }

    fn moves(&mut self, foe: usize, path: Vec<Spot>) {
        let name = self.fight.foes[foe].name.clone();
        if let (true, Some(&end)) = (path.len() > 1, path.last()) {
            let person = self.map.people.iter_mut().find(|p| same_name(&p.name, &name));
            person.into_iter().for_each(|p| p.at = end);
            self.events.push(FightEvent::Moved { name, path });
        }
    }

    /// A paladin puts holy light into the blow that has just landed.
    fn smite(&mut self) -> Result<(), FightError> {
        let (name, crit) = self.turn().landed.clone().ok_or(FightError::NotNow)?;
        let foe = self.fight.find(&name).filter(|_| self.c().can_smite()).ok_or(FightError::NotNow)?;
        self.spend_bonus()?;
        self.team[self.now].spend_smite();
        let count = 2 + u32::from(self.fight.foes[foe].kind.undead());
        let light = roll_smite(if crit { 2 * count } else { count }, self.dice);
        let total = light.total;
        self.turn_mut().landed = None;
        self.landed(foe, "smite", light, false);
        self.hurt(foe, total);
        Ok(())
    }

    fn hurt(&mut self, foe: usize, total: i32) {
        let at = self.at(foe);
        let f = &mut self.fight.foes[foe];
        if f.fate != Fate::Standing {
            return;
        }
        f.hp = (f.hp - total).max(0);
        if f.hp > 0 {
            return;
        }
        (f.fate, f.fell) = (Fate::Down, Some(at));
        let name = f.name.clone();
        self.leave(&name);
        self.events.push(FightEvent::Down { name });
        // A fiend rewards every fall its servant brings about or stands next to.
        for i in self.up().collect::<Vec<_>>() {
            if self.team[i].on_path(Class::Warlock) && (i == self.now || away(self.spot(i), at) <= 2) {
                let c = &self.team[i];
                let (spare, name) = (c.modifier(Ability::Cha).max(0) + i32::from(c.level), c.name.clone());
                self.guarded(i, spare);
                self.events.push(FightEvent::Did { name, what: "blessing".to_owned() });
            }
        }
        self.check_victory();
    }

    /// Takes a foe off the map and off everybody's mind.
    fn leave(&mut self, name: &str) {
        self.map.people.retain(|p| !same_name(&p.name, name));
        for i in 0..self.team.len() {
            let turn = self.fight.turn_mut(i);
            if turn.quarry.as_deref() == Some(name) {
                turn.quarry = None;
            }
        }
    }

    fn check_victory(&mut self) {
        if self.over() || self.fight.standing().next().is_some() {
            return;
        }
        // Everybody who fought gets the same share.
        let worth: u32 = self.fight.foes.iter().map(|f| f.kind.stats().xp).sum();
        let xp = worth / self.team.len() as u32;
        self.ends(Outcome::Won, xp);
        self.pick_up();
        let hero = &mut self.team[0];
        if gain(hero, xp) > 0 {
            self.events.push(FightEvent::LevelUp { level: hero.level, max_hp: hero.max_hp });
        }
    }

    fn ends(&mut self, result: Outcome, xp: u32) {
        self.fight.result = Some(result);
        self.events.push(FightEvent::Over { result, xp });
        if result == Outcome::Fell {
            return;
        }
        // The others see to whoever lies there.
        for c in self.team.iter_mut().filter(|c| !matches!(c.life, Life::Awake | Life::Dead)) {
            let _ = heal(c, 1);
        }
    }

    /// Thrown weapons are found again, and half of the arrows.
    fn pick_up(&mut self) {
        for Item { kind, count } in std::mem::take(&mut self.fight.hurled) {
            let count = if kind == ItemKind::Arrows { count / 2 } else { count };
            let items = &mut self.team[0].items;
            match items.iter_mut().find(|i| i.kind == kind) {
                Some(pile) => pile.count += count,
                None if count > 0 => items.push(Item { kind, count }),
                None => {}
            }
        }
    }

    /// Walks step by step. Whoever they turn away from may strike.
    fn walk(&mut self, path: &[Spot]) {
        let (me, name) = (self.now, self.c().name.clone());
        let mut walked = vec![path[0]];
        for &step in &path[1..] {
            let from = self.here();
            let left: Vec<usize> = self
                .fight
                .standing()
                .filter(|&i| {
                    let at = self.at(i);
                    self.map.adjacent(from, at) && !self.map.adjacent(step, at) && !self.fight.foes[i].reacted
                })
                .filter(|_| !self.turn().disengaged)
                .collect();
            for foe in left {
                if walked.len() > 1 {
                    let path = std::mem::replace(&mut walked, vec![from]);
                    self.events.push(FightEvent::Moved { name: name.clone(), path });
                }
                self.fight.foes[foe].reacted = true;
                if let Some(a) = self.fight.foes[foe].kind.stats().melee {
                    self.foe_strike(foe, me, &a, true);
                }
                if self.over() || !self.awake(me) {
                    return;
                }
            }
            if me == 0 {
                self.map.player = step;
                self.map.look();
            } else if let Some(p) = self.map.people.iter_mut().find(|p| same_name(&p.name, &name)) {
                p.at = step;
            }
            self.turn_mut().moves = self.turn().moves.saturating_sub(1);
            walked.push(step);
        }
        if walked.len() > 1 {
            self.events.push(FightEvent::Moved { name, path: walked });
        }
    }

    /// The best tile to get away to, if there is a better one than this.
    fn refuge(&self) -> Option<Vec<Spot>> {
        let foes: Vec<Spot> = self.fight.standing().map(|i| self.at(i)).collect();
        let safety = |s: Spot| {
            let far = foes.iter().map(|&f| away(s, f)).min().unwrap_or(0);
            let hidden = foes.iter().filter(|&&f| !self.map.sees(f, s)).count();
            far + 2 * hidden
        };
        let reach = self.map.reach(self.here(), self.turn().moves);
        // The nearest of equally good ones.
        let best = reach.into_iter().rev().max_by_key(|&s| safety(s))?;
        if safety(best) <= safety(self.here()) {
            return None;
        }
        self.map.way(self.here(), |s| s == best)
    }

    /// Whether getting away costs a bonus action or the action.
    fn slips(&self) -> bool {
        self.c().nimble() && self.turn().bonus
    }

    fn retreat(&mut self) -> Result<(), FightError> {
        let path = self.refuge().ok_or(FightError::NotNow)?;
        if self.pressed() && !self.turn().disengaged {
            if self.slips() {
                self.spend_bonus()?
            } else {
                self.spend_action()?
            }
            self.turn_mut().disengaged = true;
        }
        self.did("retreat");
        self.walk(&path);
        self.turn_mut().moves = 0;
        Ok(())
    }

    /// The hero gives the sign to run, and whoever can carries the others.
    fn flee(&mut self) -> Result<(), FightError> {
        self.spend_action()?;
        let c = self.c();
        let skill =
            |s: Skill| c.modifier(s.ability()) + if c.skills.contains(&s) { c.proficiency() } else { 0 };
        let modifier = skill(Skill::Athletics).max(skill(Skill::Acrobatics));
        let dc = 8 + 2 * self.fight.standing().count() as u8;
        let roll = self.dice.roll(20);
        let total = roll as i32 + modifier;
        let success = total >= i32::from(dc);
        self.events.push(FightEvent::Escape { roll, modifier, total, dc, success });
        if success {
            self.ends(Outcome::Escaped, 0);
        } else {
            (self.turn_mut().moves, self.turn_mut().bonus) = (0, false);
        }
        Ok(())
    }

    // --- help ---

    fn healed(&mut self, friend: usize, with: &str, rolls: Vec<u32>, total: i32) {
        let by = (friend != self.now).then(|| self.c().name.clone());
        let name = self.team[friend].name.clone();
        self.events.push(FightEvent::Healed { name, with: with.to_owned(), rolls, total, by });
    }

    /// The way to somebody who can be healed like this. It is empty when they
    /// can be healed from here.
    fn can_mend(&self, how: &str, friend: usize) -> Option<Vec<Spot>> {
        let (c, turn, them) = (self.c(), self.turn(), &self.team[friend]);
        let able = match how {
            "cure" => turn.action && c.cures(),
            "healing_word" => turn.bonus && c.has_healing_word(),
            _ => turn.bonus && c.lay_on_hands_left() > 0,
        };
        if !able || them.life == Life::Dead || them.hp >= them.max_hp {
            return None;
        }
        let (from, to) = (self.here(), self.spot(friend));
        if friend == self.now || self.map.adjacent(from, to) {
            return Some(vec![]);
        }
        if how == "healing_word" {
            return (away(from, to) <= CALL && self.map.sees(from, to)).then(Vec::new);
        }
        self.map.way(from, |s| self.map.adjacent(s, to)).filter(|p| p.len() <= turn.moves + 1)
    }

    fn mend(&mut self, how: &str, target: Option<&str>) -> Result<(), FightError> {
        let friend = target.map_or(Some(self.now), |t| self.friend(t)).ok_or(FightError::NotNow)?;
        let path = self.can_mend(how, friend).ok_or(FightError::NotNow)?;
        if !path.is_empty() {
            self.walk(&path);
            if self.over() || !self.awake(self.now) {
                return Ok(());
            }
        }
        if how == "cure" {
            self.spend_action()?
        } else {
            self.spend_bonus()?
        }
        let missing = self.team[friend].max_hp - self.team[friend].hp;
        let healer = &mut self.team[self.now];
        let done = match how {
            "cure" => cure(healer, self.dice),
            "healing_word" => healing_word(healer, self.dice),
            _ => lay_on_hands(healer, missing).map(|total| (vec![], total)),
        };
        let (rolls, total) = done.map_err(|_| FightError::NotNow)?;
        let lay = !self.awake(friend);
        heal(&mut self.team[friend], total).map_err(|_| FightError::NotNow)?;
        if lay {
            self.fight.turn_mut(friend).prone = true;
        }
        self.healed(friend, how, rolls, total);
        Ok(())
    }

    fn can_inspire(&self, friend: usize) -> bool {
        let near = away(self.here(), self.spot(friend)) <= CALL;
        self.turn().bonus
            && friend != self.now
            && self.awake(friend)
            && near
            && self.fight.turn(friend).inspired == 0
            && self.c().inspirations_left() > 0
    }

    fn can_mark(&self, foe: usize) -> bool {
        let turn = self.turn();
        let (from, to) = (self.here(), self.at(foe));
        turn.bonus
            && turn.quarry.is_none()
            && (turn.marking || self.c().can_mark())
            && away(from, to) <= MARK
            && self.map.sees(from, to)
    }

    fn can_eye(&self, foe: usize) -> bool {
        let (from, to) = (self.here(), self.at(foe));
        self.turn().bonus && self.c().eyes_left() > 0 && away(from, to) <= CALL && self.map.sees(from, to)
    }

    /// Whoever aims has not walked and will not.
    fn can_aim(&self) -> bool {
        let turn = self.turn();
        let still = turn.moves >= self.c().speed();
        self.c().aims() && turn.bonus && turn.action && still && !turn.aiming
    }

    fn can_bless(&self) -> bool {
        let turn = self.turn();
        self.c().on_path(Class::Paladin) && turn.action && !turn.blessed && self.c().channels_left() > 0
    }

    fn can_rage(&self) -> bool {
        let heavy = self.c().worn.iter().any(|w| w.item == ItemKind::ChainMail.name());
        self.turn().bonus && !self.turn().raging && !heavy && self.c().rages_left() > 0
    }

    fn can_be_reckless(&self) -> bool {
        let turn = self.turn();
        self.c().class == Class::Barbarian && self.c().level > 1 && turn.action && !turn.reckless
    }

    // --- companions ---

    /// What the hurt need first, then the best blow there is, as long as the
    /// turn lasts.
    fn ally_turn(&mut self) {
        for _ in 0..12 {
            if self.over() || !self.awake(self.now) {
                return;
            }
            let Some(action) = self.ally_choice() else { return };
            if self.perform(&action).is_err() {
                return;
            }
        }
    }

    fn ally_choice(&self) -> Option<FightAction> {
        let foes = || self.fight.standing().map(|i| self.fight.foes[i].name.clone());
        let (c, others, aid) = (self.c(), self.others(), self.aid());
        let can = |what: &str| others.contains(&what);
        // Whoever lies there comes before whoever is badly hurt.
        let need = |name: &String| {
            let them = &self.team[self.friend(name)?];
            (them.hp * 3 <= them.max_hp).then_some((them.hp, name.clone()))
        };
        for Aid { what, targets } in &aid {
            let worst = targets.iter().filter_map(need).min();
            let target = worst.map(|w| w.1);
            match (*what, target) {
                ("healing_word", target @ Some(_)) => return Some(FightAction::HealingWord { target }),
                ("lay_on_hands", target @ Some(_)) => return Some(FightAction::LayOnHands { target }),
                // It takes the whole action, so it is for those who lie there.
                ("cure", Some(name)) if self.friend(&name).is_some_and(|i| !self.awake(i)) => {
                    return Some(FightAction::Cure { target: Some(name) });
                }
                ("inspire", _) => {
                    return targets.first().map(|t| FightAction::Inspire { target: t.clone() });
                }
                _ => {}
            }
        }
        if can("second_wind") && c.hp * 2 <= c.max_hp {
            return Some(FightAction::SecondWind);
        }
        if can("smite") {
            return Some(FightAction::Smite);
        }
        if can("rage") {
            return Some(FightAction::Rage);
        }
        if can("sorcery") && self.turn().action {
            return Some(FightAction::Sorcery);
        }
        if can("mark") {
            let near = foes().min_by_key(|n| away(self.here(), self.person(n)));
            return near.map(|target| FightAction::Mark { target });
        }
        let close = foes().map(|n| away(self.here(), self.person(&n))).min().unwrap_or(99);
        let guards = close < 2 && self.turn().spare == 0;
        if can("brace") && guards {
            return Some(FightAction::Brace);
        }
        if can("rune_ward") && guards && c.hp * 2 <= c.max_hp {
            return Some(FightAction::RuneWard);
        }
        if can("rune_edge") && self.turn().action && close <= c.speed() {
            return Some(FightAction::RuneEdge);
        }
        if can("sacred_weapon") && close <= c.speed() {
            return Some(FightAction::SacredWeapon);
        }
        if can("evil_eye") {
            let seen = self.fight.standing().filter(|&i| self.can_eye(i));
            let near = seen.min_by_key(|&i| away(self.here(), self.at(i)));
            return near.map(|i| FightAction::EvilEye { target: self.fight.foes[i].name.clone() });
        }
        if let Some((with, target)) = self.best_blow() {
            let walks = |a: &Choice| a.with == with && a.targets.iter().any(|t| t.name == target && t.walks);
            if can("aim") && !self.choices().iter().any(walks) {
                return Some(FightAction::Aim);
            }
            return Some(FightAction::Attack { with, target });
        }
        if can("surge") {
            return Some(FightAction::Surge);
        }
        if can("approach") && self.turn().action {
            let near = foes()
                .filter(|n| self.fight.find(n).is_some_and(|i| self.path_to(i).is_some()))
                .min_by_key(|n| away(self.here(), self.person(n)));
            return near.map(|target| FightAction::Approach { target });
        }
        None
    }

    fn best_blow(&self) -> Option<(String, String)> {
        let worth = |a: &Choice, t: &Target| {
            let dice: u32 = a.dice.iter().map(|(n, sides)| n * (sides + 1)).sum();
            let hurts = t.chance as i32 * (dice as i32 + 2 * a.plus * a.dice.len() as i32);
            // Magic that runs out has to be clearly better.
            let wounded = self.fight.find(&t.name).map_or(0, |i| self.fight.foes[i].hp * 200);
            let hurts = hurts.min(wounded);
            if a.slot { hurts * 7 / 10 } else { hurts }
        };
        let choices = self.choices();
        let all = choices.iter().flat_map(|a| a.targets.iter().map(move |t| (a, t)));
        all.max_by_key(|(a, t)| worth(a, t)).map(|(a, t)| (a.with.clone(), t.name.clone()))
    }

    // --- foes ---

    fn foe_turn(&mut self, foe: usize) {
        let stats = self.fight.foes[foe].kind.stats();
        self.fight.foes[foe].reacted = false;
        let slowed = std::mem::take(&mut self.fight.foes[foe].slowed);
        let speed = if slowed { stats.speed.saturating_sub(2) } else { stats.speed };
        if stats.fears && self.fight.foes[foe].hp * 4 <= stats.hp && self.dice.roll(20) < 10 {
            return self.foe_flees(foe);
        }
        let (Some(melee), here) = (stats.melee, self.at(foe)) else { return };
        for friend in self.prey(foe) {
            let mut attack = melee;
            if !self.touches(friend, foe) {
                let goal = self.spot(friend);
                let far = away(here, goal);
                let shot = stats.ranged.filter(|r| {
                    r.range.is_some_and(|(_, at_all)| far <= at_all) && self.map.sees(here, goal)
                });
                let path = self.map.way(here, |s| self.map.adjacent(s, goal));
                let near = path.as_ref().is_some_and(|p| p.len() <= speed + 1);
                match (shot, path) {
                    (Some(shot), _) if far > 2 || !near => attack = shot,
                    (_, Some(mut path)) => {
                        // Too far to strike, so they run.
                        path.truncate(if near { speed } else { 2 * speed } + 1);
                        self.moves(foe, path);
                        if !near {
                            return;
                        }
                    }
                    _ => continue,
                }
            }
            for _ in 0..stats.strikes {
                if !self.over() && self.awake(friend) {
                    self.foe_strike(foe, friend, &attack, false);
                }
            }
            return;
        }
    }

    /// Whom a foe goes for: the nearest first, and chance decides between
    /// those who are equally near.
    fn prey(&mut self, foe: usize) -> Vec<usize> {
        let here = self.at(foe);
        let mut all: Vec<usize> = self.up().collect();
        if all.len() > 1 {
            let first = self.dice.roll(all.len() as u32) as usize - 1;
            all.rotate_left(first);
        }
        all.sort_by_key(|&i| if self.touches(i, foe) { 0 } else { away(here, self.spot(i)) + 1 });
        all
    }

    /// Whoever stands next to a foe that turns away strikes once more.
    fn parting_blows(&mut self, foe: usize) {
        let was = self.now;
        for friend in self.up().collect::<Vec<_>>() {
            if self.over() || self.fight.foes[foe].fate != Fate::Standing {
                break;
            }
            self.now = friend;
            let c = self.c();
            let mut close = self.ways().into_iter().filter(|a| a.armed() && (a.close() || a.thrown));
            let blade = close.find(|a| a.name == "fists" || c.worn.iter().any(|w| w.item == a.name));
            if let (true, false, Some(a)) = (self.in_reach(foe), self.turn().reacted, blade) {
                self.turn_mut().reacted = true;
                let better = self.fight.foes[foe].open;
                self.strike(&a, foe, mode(better, false), true);
            }
        }
        self.now = was;
    }

    fn foe_flees(&mut self, foe: usize) {
        self.parting_blows(foe);
        if self.fight.foes[foe].fate == Fate::Standing {
            self.gone(foe);
        }
    }

    fn gone(&mut self, foe: usize) {
        self.fight.foes[foe].fate = Fate::Fled;
        let name = self.fight.foes[foe].name.clone();
        self.leave(&name);
        self.events.push(FightEvent::Fled { name });
        self.check_victory();
    }

    fn foe_strike(&mut self, foe: usize, friend: usize, a: &Attack, reaction: bool) {
        let stats = self.fight.foes[foe].kind.stats();
        let near = a.close();
        let backed = || self.fight.standing().any(|i| i != foe && self.touches(friend, i));
        let turn = self.fight.turn(friend);
        let prone = turn.prone;
        let better = (stats.pack && backed()) || (prone && near) || turn.reckless;
        let far = a.range.is_some_and(|(well, _)| away(self.at(foe), self.spot(friend)) > well);
        let worse = turn.dodging || self.fight.foes[foe].shaken || far || (prone && !near);
        self.fight.foes[foe].shaken = false;
        let mut strike = roll_attack(a, self.team[friend].ac, mode(better, worse), self.dice);
        self.cutting_words(friend, &mut strike);
        let hit = strike.hit;
        let softened = if hit { self.soften(friend, a, &mut strike) } else { vec![] };
        let total = strike.total;
        let (name, target) = (self.fight.foes[foe].name.clone(), self.team[friend].name.clone());
        let with = a.name.to_owned();
        let c = &mut self.team[friend];
        let left = percent(c.hp - total, c.max_hp);
        self.events.push(FightEvent::Attack { name, target: target.clone(), with, strike, reaction, left });
        self.events.extend(softened);
        if !hit {
            return;
        }
        let _ = damage(c, total);
        if c.life != Life::Awake {
            self.falls(friend);
        } else if a.trips && !prone {
            self.fight.turn_mut(friend).prone = true;
            self.events.push(FightEvent::Prone { name: target });
        }
    }

    /// A bard who sees the blow coming may spoil it with a remark.
    fn cutting_words(&mut self, friend: usize, strike: &mut Strike) {
        let over = strike.sum - i32::from(strike.against);
        let to = self.spot(friend);
        let ready = |&i: &usize| {
            let (c, from) = (&self.team[i], self.spot(i));
            c.on_path(Class::Bard)
                && c.inspirations_left() > 0
                && !self.fight.turn(i).reacted
                && over < c.inspiration() as i32
                && away(from, to) <= CALL
                && self.map.sees(from, to)
        };
        if !strike.hit || strike.crit {
            return;
        }
        let Some(bard) = self.up().find(ready) else { return };
        let less = self.dice.roll(self.team[bard].inspiration()) as i32;
        self.team[bard].spent.inspiration += 1;
        self.fight.turn_mut(bard).reacted = true;
        let name = self.team[bard].name.clone();
        self.events.push(FightEvent::Did { name, what: "cutting".to_owned() });
        (strike.modifier, strike.sum) = (strike.modifier - less, strike.sum - less);
        if less > over {
            (strike.hit, strike.total) = (false, 0);
            strike.damage.clear();
        }
    }

    /// Somebody whose shield reaches a friend who is struck.
    fn shield_for(&self, friend: usize) -> Option<usize> {
        self.up().find(|&i| {
            let c = &self.team[i];
            let reach = if c.on_path(Class::Shieldbearer) { 2 } else { 1 };
            i != friend
                && c.class == Class::Shieldbearer
                && c.worn.iter().any(|w| w.item == ItemKind::Shield.name())
                && !self.fight.turn(i).reacted
                && away(self.spot(i), self.spot(friend)) <= reach
        })
    }

    /// Takes off what does not get through: rage, a deflected blow, a skin of
    /// stone, a friend's shield and spare hit points, in this order.
    fn soften(&mut self, friend: usize, a: &Attack, strike: &mut Strike) -> Vec<FightEvent> {
        let shield = self.shield_for(friend).filter(|_| strike.total > 1);
        if let Some(i) = shield {
            self.fight.turn_mut(i).reacted = true;
        }
        let c = &mut self.team[friend];
        let name = c.name.clone();
        let mut events = vec![];
        let mut less = |strike: &mut Strike, what: &str, total: i32| {
            let total = total.clamp(0, strike.total);
            if total > 0 {
                strike.total -= total;
                events.push(FightEvent::Softened { name: name.clone(), what: what.to_owned(), total });
            }
        };
        let turn = self.fight.turn_mut(friend);
        // A shadow's touch and poison are no blows.
        let blow = a.name != "draining_swipe";
        if turn.raging && blow {
            let dice = a.dice.0 as usize * if strike.crit { 2 } else { 1 };
            let wound = strike.damage.iter().take(dice).sum::<u32>() as i32 + a.plus;
            less(strike, "rage", wound - wound / 2);
        }
        if !turn.reacted && c.class == Class::Monk && c.level > 2 && blow {
            turn.reacted = true;
            let off = self.dice.roll(10) as i32 + c.modifier(Ability::Dex) + i32::from(c.level);
            less(strike, "deflect", off);
        } else if !turn.reacted && c.endurances_left() > 0 {
            turn.reacted = true;
            c.spent.endurance += 1;
            let off = self.dice.roll(12) as i32 + c.modifier(Ability::Con);
            less(strike, "endurance", off);
        }
        if shield.is_some() {
            let half = strike.total / 2;
            less(strike, "cover", half);
        }
        let spare = turn.spare.min(strike.total);
        turn.spare -= spare;
        less(strike, "spare", spare);
        events
    }

    fn falls(&mut self, friend: usize) {
        let c = &mut self.team[friend];
        let name = c.name.clone();
        if c.relentless() && c.life != Life::Dead {
            c.spent.relentless += 1;
            let _ = heal(c, 1);
            self.events.push(FightEvent::Did { name, what: "relentless".to_owned() });
            return;
        }
        let turn = self.fight.turn_mut(friend);
        *turn = Turn { initiative: turn.initiative, ..Turn::default() };
        self.events.push(FightEvent::Down { name });
        let was = std::mem::replace(&mut self.now, friend);
        if self.c().life == Life::Dead {
            self.dies();
        }
        self.now = was;
        if !self.over() && self.up().next().is_none() {
            self.ends(Outcome::Fell, 0);
        }
    }

    /// The story is that of the hero, so it is over when they are.
    fn dies(&mut self) {
        self.did("dies");
        if self.now == 0 {
            self.ends(Outcome::Fell, 0);
        } else {
            let name = self.c().name.clone();
            self.map.people.retain(|p| !same_name(&p.name, &name));
        }
    }

    // --- what the player sees ---

    /// What else can be done now, by the name of its type.
    fn others(&self) -> Vec<&'static str> {
        let (c, turn) = (self.c(), self.turn());
        let hurt = c.hp < c.max_hp;
        let runs = !self.pressed() || turn.disengaged || turn.action || self.slips();
        let landed = turn.landed.as_ref().is_some_and(|(name, _)| self.fight.find(name).is_some());
        let apart = |i| turn.moves > 0 && !self.in_reach(i) && self.path_to(i).is_some();
        [
            ("second_wind", turn.bonus && hurt && c.second_winds_left() > 0),
            ("rage", self.can_rage()),
            ("reckless", self.can_be_reckless()),
            ("smite", turn.bonus && landed && c.can_smite()),
            ("mark", self.fight.standing().any(|i| self.can_mark(i))),
            ("evil_eye", self.fight.standing().any(|i| self.can_eye(i))),
            ("aim", self.can_aim()),
            ("rune_edge", turn.bonus && !turn.runed && c.runes_left() > 0),
            ("rune_ward", turn.bonus && c.runes_left() > 0),
            ("brace", turn.bonus && c.braces_left() > 0),
            ("sacred_weapon", self.can_bless()),
            ("sorcery", turn.bonus && !turn.sorcery && c.sorceries_left() > 0),
            ("surge", !turn.action && c.surges_left() > 0),
            ("patient_defense", turn.bonus && !turn.dodging && c.focus_left() > 0),
            ("rush", turn.bonus && c.rushes_left() > 0),
            ("dash", turn.action || self.slips()),
            ("dodge", turn.action),
            ("approach", self.fight.standing().any(apart)),
            ("retreat", turn.moves > 0 && runs && self.refuge().is_some()),
            ("flee", turn.action),
            ("end", true),
        ]
        .into_iter()
        .filter_map(|(what, possible)| possible.then_some(what))
        .collect()
    }

    fn aid(&self) -> Vec<Aid> {
        let names = |able: &dyn Fn(usize) -> bool| -> Vec<String> {
            (0..self.team.len()).filter(|&i| able(i)).map(|i| self.team[i].name.clone()).collect()
        };
        let mend =
            |how: &'static str| Aid { what: how, targets: names(&|i| self.can_mend(how, i).is_some()) };
        let inspire = Aid { what: "inspire", targets: names(&|i| self.can_inspire(i)) };
        let all = [mend("healing_word"), mend("lay_on_hands"), mend("cure"), inspire];
        all.into_iter().filter(|a| !a.targets.is_empty()).collect()
    }

    fn friend_view(&self, friend: usize) -> FriendView {
        let (c, turn) = (&self.team[friend], self.fight.turn(friend));
        let states = [
            ("raging", turn.raging),
            ("reckless", turn.reckless),
            ("dodging", turn.dodging),
            ("prone", turn.prone),
            ("inspired", turn.inspired > 0),
            ("sorcery", turn.sorcery),
            ("aiming", turn.aiming),
            ("runed", turn.runed),
            ("blessed", turn.blessed),
        ];
        FriendView {
            name: c.name.clone(),
            hp: c.hp,
            max_hp: c.max_hp,
            life: c.life,
            spare: turn.spare,
            states: states.into_iter().filter_map(|(what, on)| on.then_some(what)).collect(),
        }
    }

    fn foe_view(&self, foe: usize) -> FoeView {
        let f = &self.fight.foes[foe];
        FoeView {
            name: f.name.clone(),
            kind: f.kind,
            health: percent(f.hp, f.kind.stats().hp),
            fate: f.fate,
            fell: f.fell,
            shaken: f.shaken,
            open: f.open,
            slowed: f.slowed,
            marked: self.fight.hero.quarry.as_ref() == Some(&f.name),
            away: (f.fate == Fate::Standing).then(|| away(self.map.player, self.at(foe))),
        }
    }

    pub fn view(&self) -> FightView {
        let on = self.fight.round > 0 && !self.over() && self.awake(0);
        let (c, turn) = (&self.team[0], &self.fight.hero);
        let left = [
            ("second_wind", c.second_winds_left()),
            ("rage", c.rages_left()),
            ("inspire", c.inspirations_left()),
            ("lay_on_hands", c.lay_on_hands_left()),
            ("patient_defense", c.focus_left()),
            ("sorcery", c.sorceries_left()),
            ("rush", c.rushes_left()),
            ("evil_eye", c.eyes_left()),
            ("rune_edge", c.runes_left()),
            ("rune_ward", c.runes_left()),
            ("brace", c.braces_left()),
            ("sacred_weapon", c.channels_left()),
        ];
        FightView {
            round: self.fight.round,
            result: self.fight.result,
            order: self.fight.named_order(&c.name),
            foes: (0..self.fight.foes.len()).map(|i| self.foe_view(i)).collect(),
            team: (0..self.team.len()).map(|i| self.friend_view(i)).collect(),
            moves: turn.moves,
            action: turn.action,
            bonus: turn.bonus,
            prone: turn.prone,
            dodging: turn.dodging,
            attacks: if on { self.choices() } else { vec![] },
            others: if on { self.others() } else { vec![] },
            aid: if on { self.aid() } else { vec![] },
            slots: c.slots_left(),
            left: left.into_iter().filter(|(_, n)| *n > 0).collect(),
            reach: if on { self.map.reach(self.map.player, turn.moves) } else { vec![] },
            log: self.fight.log.clone(),
        }
    }
}

/// Holy light that cannot be dodged.
fn roll_smite(count: u32, dice: &mut Dice) -> Strike {
    let damage: Vec<u32> = (0..count).map(|_| dice.roll(8)).collect();
    let total = damage.iter().sum::<u32>() as i32;
    Strike { hit: true, damage, total, ..Strike::default() }
}
