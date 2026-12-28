//! A fight, turn by turn. The program runs it alone: the model says who fights
//! and learns afterwards how it ended.

use serde::{Deserialize, Serialize};
use zar_rules::{
    Ability, Attack, Character, Class, Dice, Item, ItemKind, Life, Mastery, Monster, RollMode, Skill, Strike,
    cure, damage, fair, foes_allowed, gain, put_on, roll_attack, roll_spell, second_wind,
};

use crate::{
    GameState, Lang, Map, Person, Spot,
    state::same_name,
    words::{self, say},
};

/// Tiles a hero walks in a turn.
const SPEED: usize = 6;
/// Entries of the log that are kept.
const MAX_LOG: usize = 80;
/// How far away new foes come in, if there is room.
const COMES_IN: std::ops::RangeInclusive<usize> = 3..=5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fate {
    Standing,
    Down,
    Fled,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Foe {
    pub name: String,
    pub kind: Monster,
    pub hp: i32,
    pub initiative: i32,
    pub fate: Fate,
    /// Where they fell.
    pub fell: Option<Spot>,
    /// Their next attack has disadvantage.
    pub shaken: bool,
    /// The next attack on them has advantage.
    pub open: bool,
    pub reacted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Won,
    Fell,
    Escaped,
}

/// What the hero has left in this turn.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Hero {
    initiative: i32,
    moves: usize,
    action: bool,
    bonus: bool,
    /// Attacks left of an attack action.
    strikes: u32,
    /// The light weapon used, which lets the other hand strike as well.
    light: Option<String>,
    reacted: bool,
    sneaked: bool,
    dodging: bool,
    disengaged: bool,
    prone: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fight {
    pub foes: Vec<Foe>,
    hero: Hero,
    /// Zero until the initiative is rolled.
    pub round: u32,
    pub log: Vec<FightEvent>,
    pub result: Option<Outcome>,
    /// Weapons lying about, picked up after a victory.
    hurled: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FightEvent {
    Initiative {
        order: Vec<(String, i32)>,
    },
    Round {
        round: u32,
    },
    Moved {
        name: String,
        path: Vec<Spot>,
    },
    Attack {
        name: String,
        target: String,
        with: String,
        strike: Strike,
        reaction: bool,
        /// Percent of the hit points the target has left.
        left: u32,
    },
    /// A miss that hurts all the same.
    Graze {
        name: String,
        target: String,
        total: i32,
        left: u32,
    },
    Prone {
        name: String,
    },
    Healed {
        name: String,
        with: String,
        rolls: Vec<u32>,
        total: i32,
    },
    /// Anything that needs no numbers.
    Did {
        name: String,
        what: String,
    },
    Escape {
        roll: u32,
        modifier: i32,
        total: i32,
        dc: u8,
        success: bool,
    },
    Down {
        name: String,
    },
    Fled {
        name: String,
    },
    Over {
        result: Outcome,
        xp: u32,
    },
    LevelUp {
        level: u8,
        max_hp: i32,
    },
}

/// What the player chooses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum FightAction {
    /// Rolls the initiative.
    Begin,
    Attack {
        with: String,
        target: String,
    },
    Approach {
        target: String,
    },
    Dash,
    Dodge,
    Retreat,
    SecondWind,
    Surge,
    Cure,
    Flee,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FightError {
    #[error("there is no fight")]
    NoFight,
    #[error("that is not possible now")]
    NotNow,
}

/// What an attack takes from the turn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cost {
    Action,
    Strike,
    OffHand,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Target {
    pub name: String,
    /// Percent.
    pub chance: u32,
    /// The hero walks up first.
    pub walks: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub with: String,
    pub dice: Vec<(u32, u32)>,
    pub plus: i32,
    pub slot: bool,
    pub off_hand: bool,
    pub targets: Vec<Target>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FoeView {
    pub name: String,
    pub kind: Monster,
    /// Percent of the hit points left. Nobody is told the number.
    pub health: u32,
    pub fate: Fate,
    pub fell: Option<Spot>,
    pub shaken: bool,
    pub open: bool,
    /// Tiles from the hero.
    pub away: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FightView {
    pub round: u32,
    pub result: Option<Outcome>,
    pub order: Vec<(String, i32)>,
    pub foes: Vec<FoeView>,
    pub moves: usize,
    pub action: bool,
    pub bonus: bool,
    pub prone: bool,
    pub dodging: bool,
    pub attacks: Vec<Choice>,
    /// The other actions that are possible now, by the name of their type.
    pub others: Vec<&'static str>,
    pub slots: u8,
    /// Where the hero can walk to.
    pub reach: Vec<Spot>,
    pub log: Vec<FightEvent>,
}

fn away(a: Spot, b: Spot) -> usize {
    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
}

fn percent(hp: i32, of: i32) -> u32 {
    (hp.max(0) as u32 * 100).div_ceil(of.max(1) as u32)
}

fn light(name: &str) -> bool {
    matches!(name, "shortsword" | "dagger")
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
fn chance(a: &Attack, ac: u8, dexterity: i32, mode: RollMode) -> u32 {
    if a.sure {
        return 100;
    }
    if let Some(dc) = a.dc {
        return (i32::from(dc) - dexterity - 1).clamp(0, 20) as u32 * 5;
    }
    let hits = (21 - (i32::from(ac) - a.bonus)).clamp(1, 19) as u32;
    match mode {
        RollMode::Normal => hits * 5,
        RollMode::Advantage => 100 - (20 - hits).pow(2) / 4,
        RollMode::Disadvantage => hits.pow(2) / 4,
    }
}

impl Fight {
    fn standing(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.foes.len()).filter(|&i| self.foes[i].fate == Fate::Standing)
    }

    fn find(&self, name: &str) -> Option<usize> {
        self.standing().find(|&i| same_name(&self.foes[i].name, name.trim()))
    }

    /// Everybody, whoever acts first at the top. The hero is `None`.
    fn order(&self) -> Vec<Option<usize>> {
        let mut all: Vec<(i32, Option<usize>)> = vec![(self.hero.initiative, None)];
        all.extend(self.foes.iter().enumerate().map(|(i, f)| (f.initiative, Some(i))));
        all.sort_by_key(|(initiative, _)| -initiative);
        all.into_iter().map(|(_, who)| who).collect()
    }

    fn named_order(&self, hero: &str) -> Vec<(String, i32)> {
        let entry = |who: Option<usize>| match who {
            Some(i) => (self.foes[i].name.clone(), self.foes[i].initiative),
            None => (hero.to_owned(), self.hero.initiative),
        };
        self.order().into_iter().map(entry).collect()
    }
}

/// Puts the foes on the map and gets the fight ready. Nobody has struck yet.
pub(crate) fn start(state: &mut GameState, foes: &[(String, Monster)]) -> Result<Vec<String>, String> {
    let lang = state.lang;
    if state.fight.is_some() {
        return Err(lang.pick("zaten bir dövüş var", "there is a fight already").to_owned());
    }
    if state.character.life != Life::Awake {
        return Err(lang
            .pick("karakter kendinde değil, dövüşemez", "the character is not conscious and cannot fight")
            .to_owned());
    }
    let level = state.character.level;
    let kinds: Vec<Monster> = foes.iter().map(|f| f.1).collect();
    if !fair(level, &kinds) {
        let (count, worth) = foes_allowed(level);
        let fits: Vec<String> = Monster::ALL
            .iter()
            .filter(|m| m.stats().xp <= worth)
            .map(|m| format!("{} {}", m.name(), m.stats().xp))
            .collect();
        return Err(say!(
            lang,
            "karakter tek başına buna dayanamaz. En çok {count} düşman olabilir ve değerleri toplamı {worth} sınırını \
             aşamaz: {}. Daha az ya da daha zayıf düşman seç, ya da dövüş yerine başka bir çıkış yaz",
            "the character is alone and would not stand a chance. There may be at most {count} foes, worth at most \
             {worth} together: {}. Choose fewer or weaker ones, or write another way out instead of a fight",
            fits.join(", ")
        ));
    }
    let mut map = state.map.clone().ok_or_else(|| {
        lang.pick(
            "dövüş için harita gerekir; önce `draw_map` çağır",
            "a fight needs a map; call draw_map first",
        )
        .to_owned()
    })?;
    let mut ready: Vec<Foe> = vec![];
    for (given, kind) in foes {
        let given = given.trim();
        if given.is_empty() || same_name(given, &state.character.name) {
            return Err(lang.pick("her düşmanın bir adı olmalı", "every foe needs a name").to_owned());
        }
        let known = state.npcs.iter().find(|n| same_name(&n.name, given));
        if known.is_some_and(|n| !n.alive) {
            return Err(say!(lang, "{given} öldü, dövüşemez", "{given} is dead and cannot fight"));
        }
        let same = foes.iter().filter(|f| same_name(f.0.trim(), given)).count();
        let name = match known {
            Some(n) if same == 1 => n.name.clone(),
            _ if same > 1 => {
                let taken = |name: &str| ready.iter().any(|f| same_name(&f.name, name));
                (1..).map(|n| format!("{given} {n}")).find(|n| !taken(n)).unwrap_or_default()
            }
            _ => given.to_owned(),
        };
        if !map.people.iter().any(|p| same_name(&p.name, &name)) {
            let at = map.entrance(COMES_IN).ok_or_else(|| {
                lang.pick("haritada düşman için boş yer yok", "there is no room on the map for a foe")
                    .to_owned()
            })?;
            map.people.push(Person { name: name.clone(), at });
        }
        ready.push(Foe {
            name,
            kind: *kind,
            hp: kind.stats().hp,
            initiative: 0,
            fate: Fate::Standing,
            fell: None,
            shaken: false,
            open: false,
            reacted: false,
        });
    }
    let names = ready.iter().map(|f| f.name.clone()).collect();
    state.map = Some(map);
    state.fight = Some(Fight {
        foes: ready,
        hero: Hero::default(),
        round: 0,
        log: vec![],
        result: None,
        hurled: vec![],
    });
    Ok(names)
}

/// Carries out what the player chose, and everybody else's turns when the
/// hero's is over.
pub fn fight_act(
    state: &mut GameState,
    action: &FightAction,
    dice: &mut Dice,
) -> Result<Vec<FightEvent>, FightError> {
    // A refused action must leave everything as it was.
    let mut after = state.clone();
    let mut fight = after.fight.take().filter(|f| f.result.is_none()).ok_or(FightError::NoFight)?;
    let mut map = after.map.take().ok_or(FightError::NoFight)?;
    let mut arena = Arena { c: &mut after.character, map: &mut map, fight: &mut fight, dice, events: vec![] };
    arena.act(action)?;
    let events = arena.events;
    if fight.result.is_some() {
        for npc in &mut after.npcs {
            npc.alive &= !fight.foes.iter().any(|f| f.fate == Fate::Down && same_name(&f.name, &npc.name));
        }
    }
    fight.log.extend(events.iter().cloned());
    let old = fight.log.len().saturating_sub(MAX_LOG);
    fight.log.drain(..old);
    (after.fight, after.map) = (Some(fight), Some(map));
    *state = after;
    Ok(events)
}

struct Arena<'a> {
    c: &'a mut Character,
    map: &'a mut Map,
    fight: &'a mut Fight,
    dice: &'a mut Dice,
    events: Vec<FightEvent>,
}

impl Arena<'_> {
    fn over(&self) -> bool {
        self.fight.result.is_some()
    }

    fn at(&self, foe: usize) -> Spot {
        let name = &self.fight.foes[foe].name;
        self.map.people.iter().find(|p| same_name(&p.name, name)).map_or(self.map.player, |p| p.at)
    }

    fn in_reach(&self, foe: usize) -> bool {
        self.map.adjacent(self.map.player, self.at(foe))
    }

    fn pressed(&self) -> bool {
        self.fight.standing().any(|i| self.in_reach(i))
    }

    fn did(&mut self, name: &str, what: &str) {
        self.events.push(FightEvent::Did { name: name.to_owned(), what: what.to_owned() });
    }

    fn act(&mut self, action: &FightAction) -> Result<(), FightError> {
        let begun = self.fight.round > 0;
        if begun == (*action == FightAction::Begin) {
            return Err(FightError::NotNow);
        }
        let hero = self.c.name.clone();
        match action {
            FightAction::Begin => return self.begin(),
            FightAction::Attack { with, target } => self.attack(with, target)?,
            FightAction::Approach { target } => {
                let foe = self.fight.find(target).ok_or(FightError::NotNow)?;
                let mut path = self.path_to(foe).filter(|p| p.len() > 1).ok_or(FightError::NotNow)?;
                path.truncate(self.fight.hero.moves + 1);
                if path.len() < 2 {
                    return Err(FightError::NotNow);
                }
                self.walk(&path);
            }
            FightAction::Dash => {
                self.spend_action()?;
                self.fight.hero.moves += SPEED;
                self.did(&hero, "dash");
                return Ok(());
            }
            FightAction::Dodge => {
                self.spend_action()?;
                self.fight.hero.dodging = true;
                self.did(&hero, "dodge");
            }
            FightAction::Retreat => self.retreat()?,
            FightAction::SecondWind | FightAction::Cure => {
                let breath = *action == FightAction::SecondWind;
                let allowed = if breath { self.fight.hero.bonus } else { self.fight.hero.action };
                if !allowed || self.c.hp >= self.c.max_hp {
                    return Err(FightError::NotNow);
                }
                let healed = if breath { second_wind(self.c, self.dice) } else { cure(self.c, self.dice) };
                let (rolls, total) = healed.map_err(|_| FightError::NotNow)?;
                if breath {
                    self.fight.hero.bonus = false;
                } else {
                    self.spend_action()?;
                }
                let with = if breath { "second_wind" } else { "cure" }.to_owned();
                self.events.push(FightEvent::Healed { name: hero, with, rolls, total });
            }
            FightAction::Surge => {
                if self.fight.hero.action || self.c.surges_left() == 0 {
                    return Err(FightError::NotNow);
                }
                self.c.spent.surge += 1;
                self.fight.hero.action = true;
                self.did(&hero, "surge");
                return Ok(());
            }
            FightAction::Flee => self.flee()?,
            FightAction::End => {
                self.pass_turn();
                return Ok(());
            }
        }
        if !self.over() && self.nothing_left() {
            self.pass_turn();
        }
        Ok(())
    }

    fn spend_action(&mut self) -> Result<(), FightError> {
        if !std::mem::take(&mut self.fight.hero.action) {
            return Err(FightError::NotNow);
        }
        Ok(())
    }

    fn begin(&mut self) -> Result<(), FightError> {
        self.fight.hero.initiative = self.dice.roll(20) as i32 + self.c.modifier(Ability::Dex);
        for foe in &mut self.fight.foes {
            foe.initiative = self.dice.roll(20) as i32 + foe.kind.stats().dexterity;
        }
        self.fight.round = 1;
        let order = self.fight.named_order(&self.c.name);
        self.events.push(FightEvent::Initiative { order });
        let first = self.fight.order().into_iter().map_while(|who| who).collect();
        self.foes_act(first);
        self.hero_turn();
        Ok(())
    }

    /// Lets everybody else act until it is the hero's turn again.
    fn pass_turn(&mut self) {
        let order = self.fight.order();
        let hero = order.iter().position(Option::is_none).unwrap_or(0);
        self.foes_act(order[hero + 1..].iter().flatten().copied().collect());
        if self.over() {
            return;
        }
        self.fight.round += 1;
        self.events.push(FightEvent::Round { round: self.fight.round });
        self.foes_act(order[..hero].iter().flatten().copied().collect());
        self.hero_turn();
    }

    fn foes_act(&mut self, foes: Vec<usize>) {
        for foe in foes {
            if !self.over() && self.fight.foes[foe].fate == Fate::Standing {
                self.foe_turn(foe);
            }
        }
    }

    fn hero_turn(&mut self) {
        if self.over() {
            return;
        }
        let Hero { initiative, prone, .. } = self.fight.hero;
        // Getting up takes half of the movement.
        let moves = if prone { SPEED / 2 } else { SPEED };
        self.fight.hero = Hero { initiative, moves, action: true, bonus: true, ..Hero::default() };
        if prone {
            let name = self.c.name.clone();
            self.did(&name, "stand");
        }
    }

    /// Whether the turn has nothing more to offer.
    fn nothing_left(&self) -> bool {
        let h = &self.fight.hero;
        let steps = h.moves > 0 && !self.pressed();
        let bonus = h.bonus && self.c.second_winds_left() > 0 && self.c.hp < self.c.max_hp;
        !h.action && self.c.surges_left() == 0 && !steps && !bonus && self.choices().is_empty()
    }

    // --- the hero ---

    fn cost(&self, a: &Attack) -> Option<Cost> {
        let h = &self.fight.hero;
        let weapon = item(a.name).is_some() || a.name == "fists";
        if weapon && h.strikes > 0 {
            return Some(Cost::Strike);
        }
        if h.action {
            return Some(Cost::Action);
        }
        let other = |used: &String| {
            used != a.name || self.c.items.iter().any(|i| i.kind.name() == a.name && i.count > 1)
        };
        (h.bonus && light(a.name) && h.light.as_ref().is_some_and(other)).then_some(Cost::OffHand)
    }

    /// The way next to a foe, both ends included.
    fn path_to(&self, foe: usize) -> Option<Vec<Spot>> {
        let goal = self.at(foe);
        self.map.way(self.map.player, |s| self.map.adjacent(s, goal))
    }

    /// How an attack on a foe would go: how it is rolled and the way there.
    /// None when it cannot be done.
    fn aim(&self, a: &Attack, foe: usize) -> Option<(RollMode, Option<Vec<Spot>>)> {
        let open = self.fight.foes[foe].open;
        if self.in_reach(foe) {
            let clumsy = a.range.is_some() && !matches!(a.name, "dagger" | "javelin") && a.dc.is_none();
            return Some((mode(open, clumsy), None));
        }
        if let Some((well, at_all)) = a.range {
            let (from, to) = (self.map.player, self.at(foe));
            let far = away(from, to);
            if far > at_all || !self.map.sees(from, to) {
                return None;
            }
            let clumsy = a.dc.is_none() && (far > well || self.pressed());
            return Some((mode(open, clumsy), None));
        }
        let path = self.path_to(foe).filter(|p| p.len() <= self.fight.hero.moves + 1)?;
        Some((mode(open, false), Some(path)))
    }

    fn choices(&self) -> Vec<Choice> {
        let choice = |a: Attack| {
            let off_hand = self.cost(&a)? == Cost::OffHand;
            let targets: Vec<Target> = self
                .fight
                .standing()
                .filter_map(|i| {
                    let foe = &self.fight.foes[i];
                    let stats = foe.kind.stats();
                    let (mode, path) = self.aim(&a, i)?;
                    let chance = chance(&a, stats.ac, stats.dexterity, mode);
                    Some(Target { name: foe.name.clone(), chance, walks: path.is_some() })
                })
                .collect();
            let plus = if off_hand { a.plus.min(0) } else { a.plus };
            let dice = std::iter::once(a.dice).chain(a.extra).collect();
            let with = a.name.to_owned();
            (!targets.is_empty()).then_some(Choice { with, dice, plus, slot: a.slot, off_hand, targets })
        };
        self.c.attacks().into_iter().filter_map(choice).collect()
    }

    fn attack(&mut self, with: &str, target: &str) -> Result<(), FightError> {
        let foe = self.fight.find(target).ok_or(FightError::NotNow)?;
        let mut a = self.c.attacks().into_iter().find(|a| a.name == with).ok_or(FightError::NotNow)?;
        let cost = self.cost(&a).ok_or(FightError::NotNow)?;
        let (_, path) = self.aim(&a, foe).ok_or(FightError::NotNow)?;
        if let Some(path) = path {
            self.walk(&path);
            if self.over() || !self.in_reach(foe) {
                return Ok(());
            }
        }
        match cost {
            Cost::Action => {
                self.spend_action()?;
                let weapon = item(a.name).is_some() || a.name == "fists";
                self.fight.hero.strikes = if weapon { self.c.strikes() - 1 } else { 0 };
                self.fight.hero.light = light(a.name).then(|| a.name.to_owned());
            }
            Cost::Strike => self.fight.hero.strikes -= 1,
            Cost::OffHand => {
                self.fight.hero.bonus = false;
                a.plus = a.plus.min(0);
            }
        }
        if a.slot {
            self.c.spent.slots += 1;
        }
        // The way may have changed how it stands.
        let (mode, _) = self.aim(&a, foe).ok_or(FightError::NotNow)?;
        let thrown = !self.in_reach(foe);
        if item(a.name).is_some() && !self.c.worn.iter().any(|w| w.item == a.name) {
            let _ = put_on(self.c, a.name);
        }
        self.strike(&a, foe, mode, false);
        match a.name {
            "shortbow" => self.use_up(ItemKind::Arrows),
            "dagger" if thrown => self.use_up(ItemKind::Dagger),
            "javelin" if thrown => self.use_up(ItemKind::Javelin),
            _ => {}
        }
        Ok(())
    }

    fn use_up(&mut self, kind: ItemKind) {
        let Some(pile) = self.c.items.iter_mut().find(|i| i.kind == kind) else { return };
        pile.count = pile.count.saturating_sub(1);
        self.c.items.retain(|i| i.count > 0);
        self.c.check_gear();
        match self.fight.hurled.iter_mut().find(|i| i.kind == kind) {
            Some(pile) => pile.count += 1,
            None => self.fight.hurled.push(Item { kind, count: 1 }),
        }
        if self.fight.result == Some(Outcome::Won) {
            self.pick_up();
        }
    }

    /// The hero strikes a foe.
    fn strike(&mut self, a: &Attack, foe: usize, mode: RollMode, reaction: bool) {
        let mut a = *a;
        let sneaks = self.c.sneak() > 0 && a.fine && mode == RollMode::Advantage && !self.fight.hero.sneaked;
        if sneaks {
            a.extra = Some((self.c.sneak(), 6));
        }
        let stats = self.fight.foes[foe].kind.stats();
        let strike = if a.sure || a.dc.is_some() {
            roll_spell(&a, stats.dexterity, self.dice)
        } else {
            self.fight.foes[foe].open = false;
            roll_attack(&a, stats.ac, mode, self.dice)
        };
        let (name, target) = (self.c.name.clone(), self.fight.foes[foe].name.clone());
        let (hit, total) = (strike.hit, strike.total);
        let hp = self.fight.foes[foe].hp;
        self.events.push(FightEvent::Attack {
            left: percent(hp - total, stats.hp),
            name: name.clone(),
            target: target.clone(),
            with: a.name.to_owned(),
            strike,
            reaction,
        });
        if hit {
            self.fight.hero.sneaked |= sneaks;
            match a.mastery {
                Some(Mastery::Vex) => self.fight.foes[foe].open = true,
                Some(Mastery::Sap) => self.fight.foes[foe].shaken = true,
                _ => {}
            }
            self.hurt(foe, total);
        } else if a.mastery == Some(Mastery::Graze) && a.plus > 0 {
            self.events.push(FightEvent::Graze {
                left: percent(hp - a.plus, stats.hp),
                name,
                target,
                total: a.plus,
            });
            self.hurt(foe, a.plus);
        }
    }

    fn hurt(&mut self, foe: usize, total: i32) {
        let at = self.at(foe);
        let f = &mut self.fight.foes[foe];
        f.hp = (f.hp - total).max(0);
        if f.hp > 0 {
            return;
        }
        (f.fate, f.fell) = (Fate::Down, Some(at));
        let name = f.name.clone();
        self.leave(&name);
        self.events.push(FightEvent::Down { name });
        self.check_victory();
    }

    fn leave(&mut self, name: &str) {
        self.map.people.retain(|p| !same_name(&p.name, name));
    }

    fn check_victory(&mut self) {
        if self.over() || self.fight.standing().next().is_some() {
            return;
        }
        let xp = self.fight.foes.iter().map(|f| f.kind.stats().xp).sum();
        self.fight.result = Some(Outcome::Won);
        self.events.push(FightEvent::Over { result: Outcome::Won, xp });
        self.pick_up();
        if gain(self.c, xp) > 0 {
            self.events.push(FightEvent::LevelUp { level: self.c.level, max_hp: self.c.max_hp });
        }
    }

    /// Thrown weapons are found again, and half of the arrows.
    fn pick_up(&mut self) {
        for Item { kind, count } in std::mem::take(&mut self.fight.hurled) {
            let count = if kind == ItemKind::Arrows { count / 2 } else { count };
            match self.c.items.iter_mut().find(|i| i.kind == kind) {
                Some(pile) => pile.count += count,
                None if count > 0 => self.c.items.push(Item { kind, count }),
                None => {}
            }
        }
    }

    /// Walks step by step. Whoever the hero turns away from may strike.
    fn walk(&mut self, path: &[Spot]) {
        let name = self.c.name.clone();
        let mut walked = vec![path[0]];
        for &step in &path[1..] {
            let from = self.map.player;
            let left: Vec<usize> = self
                .fight
                .standing()
                .filter(|&i| {
                    let at = self.at(i);
                    self.map.adjacent(from, at) && !self.map.adjacent(step, at) && !self.fight.foes[i].reacted
                })
                .filter(|_| !self.fight.hero.disengaged)
                .collect();
            for foe in left {
                if walked.len() > 1 {
                    let path = std::mem::replace(&mut walked, vec![from]);
                    self.events.push(FightEvent::Moved { name: name.clone(), path });
                }
                self.fight.foes[foe].reacted = true;
                if let Some(a) = self.fight.foes[foe].kind.stats().melee {
                    self.foe_strike(foe, &a, true);
                }
                if self.over() {
                    return;
                }
            }
            self.map.player = step;
            self.map.look();
            self.fight.hero.moves = self.fight.hero.moves.saturating_sub(1);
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
        let reach = self.map.reach(self.map.player, self.fight.hero.moves);
        // The nearest of equally good ones.
        let best = reach.into_iter().rev().max_by_key(|&s| safety(s))?;
        if safety(best) <= safety(self.map.player) {
            return None;
        }
        self.map.way(self.map.player, |s| s == best)
    }

    /// Whether getting away costs a bonus action or the action.
    fn slips(&self) -> bool {
        self.c.class == Class::Rogue && self.c.level > 1 && self.fight.hero.bonus
    }

    fn retreat(&mut self) -> Result<(), FightError> {
        let path = self.refuge().ok_or(FightError::NotNow)?;
        if self.pressed() && !self.fight.hero.disengaged {
            if self.slips() {
                self.fight.hero.bonus = false;
            } else {
                self.spend_action()?;
            }
            self.fight.hero.disengaged = true;
        }
        let name = self.c.name.clone();
        self.did(&name, "retreat");
        self.walk(&path);
        self.fight.hero.moves = 0;
        Ok(())
    }

    fn flee(&mut self) -> Result<(), FightError> {
        self.spend_action()?;
        let skill = |s: Skill| {
            self.c.modifier(s.ability()) + if self.c.skills.contains(&s) { self.c.proficiency() } else { 0 }
        };
        let modifier = skill(Skill::Athletics).max(skill(Skill::Acrobatics));
        let dc = 8 + 2 * self.fight.standing().count() as u8;
        let roll = self.dice.roll(20);
        let total = roll as i32 + modifier;
        let success = total >= i32::from(dc);
        self.events.push(FightEvent::Escape { roll, modifier, total, dc, success });
        if success {
            self.fight.result = Some(Outcome::Escaped);
            self.events.push(FightEvent::Over { result: Outcome::Escaped, xp: 0 });
        } else {
            self.fight.hero = Hero { moves: 0, bonus: false, ..self.fight.hero.clone() };
        }
        Ok(())
    }

    // --- everybody else ---

    fn foe_turn(&mut self, foe: usize) {
        let stats = self.fight.foes[foe].kind.stats();
        let name = self.fight.foes[foe].name.clone();
        self.fight.foes[foe].reacted = false;
        if stats.fears && self.fight.foes[foe].hp * 4 <= stats.hp && self.dice.roll(20) < 10 {
            return self.foe_flees(foe);
        }
        let (Some(melee), here) = (stats.melee, self.at(foe)) else { return };
        let mut attack = melee;
        if !self.in_reach(foe) {
            let hero = self.map.player;
            let far = away(here, hero);
            let shot = stats
                .ranged
                .filter(|r| r.range.is_some_and(|(_, at_all)| far <= at_all) && self.map.sees(here, hero));
            let path = self.map.way(here, |s| self.map.adjacent(s, hero));
            let near = path.as_ref().is_some_and(|p| p.len() <= stats.speed + 1);
            match (shot, path) {
                (Some(shot), _) if far > 2 || !near => attack = shot,
                (_, Some(mut path)) => {
                    // Too far to strike, so they run.
                    path.truncate(if near { stats.speed } else { 2 * stats.speed } + 1);
                    if let (true, Some(&end)) = (path.len() > 1, path.last()) {
                        let person = self.map.people.iter_mut().find(|p| same_name(&p.name, &name));
                        person.into_iter().for_each(|p| p.at = end);
                        self.events.push(FightEvent::Moved { name, path });
                    }
                    if !near {
                        return;
                    }
                }
                _ => return,
            }
        }
        for _ in 0..stats.strikes {
            if !self.over() {
                self.foe_strike(foe, &attack, false);
            }
        }
    }

    fn foe_flees(&mut self, foe: usize) {
        let blade = self.c.attacks().into_iter().find(|a| {
            a.range.is_none() && (a.name == "fists" || self.c.worn.iter().any(|w| w.item == a.name))
        });
        if let (true, false, Some(a)) = (self.in_reach(foe), self.fight.hero.reacted, blade) {
            self.fight.hero.reacted = true;
            let better = self.fight.foes[foe].open;
            self.strike(&a, foe, mode(better, false), true);
            if self.fight.foes[foe].fate != Fate::Standing {
                return;
            }
        }
        self.fight.foes[foe].fate = Fate::Fled;
        let name = self.fight.foes[foe].name.clone();
        self.leave(&name);
        self.events.push(FightEvent::Fled { name });
        self.check_victory();
    }

    fn foe_strike(&mut self, foe: usize, a: &Attack, reaction: bool) {
        let stats = self.fight.foes[foe].kind.stats();
        let near = a.range.is_none();
        let friend = || self.fight.standing().any(|i| i != foe && self.in_reach(i));
        let prone = self.fight.hero.prone;
        let better = (stats.pack && friend()) || (prone && near);
        let far = a.range.is_some_and(|(well, _)| away(self.at(foe), self.map.player) > well);
        let shaken = std::mem::take(&mut self.fight.foes[foe].shaken);
        let worse = self.fight.hero.dodging || shaken || far || (prone && !near);
        let strike = roll_attack(a, self.c.ac, mode(better, worse), self.dice);
        let (hit, total) = (strike.hit, strike.total);
        let (name, target) = (self.fight.foes[foe].name.clone(), self.c.name.clone());
        let with = a.name.to_owned();
        let left = percent(self.c.hp - total, self.c.max_hp);
        self.events.push(FightEvent::Attack { name, target: target.clone(), with, strike, reaction, left });
        if !hit {
            return;
        }
        let _ = damage(self.c, total);
        if self.c.life != Life::Awake {
            self.fight.result = Some(Outcome::Fell);
            self.events.push(FightEvent::Down { name: target });
            self.events.push(FightEvent::Over { result: Outcome::Fell, xp: 0 });
        } else if a.trips && !prone {
            self.fight.hero.prone = true;
            self.events.push(FightEvent::Prone { name: target });
        }
    }
}

/// What the player sees of the fight.
pub(crate) fn view(state: &GameState) -> Option<FightView> {
    let mut fight = state.fight.clone()?;
    let mut map = state.map.clone()?;
    let mut c = state.character.clone();
    let mut dice = Dice::from_seed(0);
    let arena = Arena { c: &mut c, map: &mut map, fight: &mut fight, dice: &mut dice, events: vec![] };
    let on = arena.fight.round > 0 && !arena.over();
    let h = &arena.fight.hero;
    let mut others = vec![];
    if on {
        let hurt = arena.c.hp < arena.c.max_hp;
        let runs = !arena.pressed() || h.disengaged || h.action || arena.slips();
        let possible = [
            ("dash", h.action),
            ("dodge", h.action),
            ("retreat", h.moves > 0 && runs && arena.refuge().is_some()),
            ("second_wind", h.bonus && hurt && arena.c.second_winds_left() > 0),
            ("surge", !h.action && arena.c.surges_left() > 0),
            ("cure", h.action && hurt && arena.c.class == Class::Cleric && arena.c.slots_left() > 0),
            ("flee", h.action),
            ("end", true),
        ];
        others.extend(possible.into_iter().filter(|p| p.1).map(|p| p.0));
        let apart = |i| h.moves > 0 && !arena.in_reach(i) && arena.path_to(i).is_some();
        if arena.fight.standing().any(apart) {
            others.push("approach");
        }
    }
    let foes = (0..arena.fight.foes.len()).map(|i| {
        let f = &arena.fight.foes[i];
        FoeView {
            name: f.name.clone(),
            kind: f.kind,
            health: percent(f.hp, f.kind.stats().hp),
            fate: f.fate,
            fell: f.fell,
            shaken: f.shaken,
            open: f.open,
            away: (f.fate == Fate::Standing).then(|| away(arena.map.player, arena.at(i))),
        }
    });
    Some(FightView {
        round: arena.fight.round,
        result: arena.fight.result,
        order: arena.fight.named_order(&arena.c.name),
        foes: foes.collect(),
        moves: h.moves,
        action: h.action,
        bonus: h.bonus,
        prone: h.prone,
        dodging: h.dodging,
        attacks: if on { arena.choices() } else { vec![] },
        others,
        slots: arena.c.slots_left(),
        reach: if on { arena.map.reach(arena.map.player, h.moves) } else { vec![] },
        log: arena.fight.log.clone(),
    })
}

/// Clears a finished fight away and says how it ended, for the model.
pub(crate) fn wrap_up(state: &mut GameState) -> Option<String> {
    state.fight.as_ref()?.result?;
    let (fight, lang) = (state.fight.take()?, state.lang);
    let list = |fate: Fate| -> Vec<String> {
        let names = fight.foes.iter().filter(|f| f.fate == fate);
        names.map(|f| format!("{} ({})", f.name, words::monster(lang, f.kind))).collect()
    };
    let (down, fled, left) = (list(Fate::Down), list(Fate::Fled), list(Fate::Standing));
    let name = &state.character.name;
    let mut note = match fight.result? {
        Outcome::Won => {
            say!(lang, "Dövüş az önce bitti, {name} kazandı.", "The fight has just ended and {name} won.")
        }
        Outcome::Fell => say!(
            lang,
            "Dövüş az önce bitti: {name} yere serildi. Ayakta kalanlar ne isterse onu yapar; soyar, bağlar, bırakıp \
             gider. Hikâye sürsün.",
            "The fight has just ended: {name} was struck down. Whoever still stands does what they want: rob, bind or \
             leave them. The story goes on."
        ),
        Outcome::Escaped => say!(
            lang,
            "{name} az önce dövüşten kaçtı ve şimdilik kurtuldu. Kaçtığı yer yeni bir yerse `set_scene` kullan.",
            "{name} has just run from the fight and is safe for the moment. Use set_scene if that is a new place."
        ),
    };
    for (names, tr, en) in [
        (down, "Ölenler", "Killed"),
        (fled, "Kaçanlar", "Ran away"),
        (left, "Hâlâ ayakta olanlar", "Still standing"),
    ] {
        if !names.is_empty() {
            note.push_str(&format!(" {}: {}.", lang.pick(tr, en), names.join(", ")));
        }
    }
    note.push_str(lang.pick(
        " Bu dövüş oynandı; yeniden başlatma, sonucunu değiştirme.",
        " This fight has been played; do not start it again or change how it ended.",
    ));
    // Nameless foes were only here for the fight.
    if let Some(map) = &mut state.map {
        let npcs = &state.npcs;
        map.people.retain(|p| {
            !fight.foes.iter().any(|f| same_name(&f.name, &p.name))
                || npcs.iter().any(|n| same_name(&n.name, &p.name))
        });
    }
    Some(note)
}

/// The note the narrator gets when a fight breaks out.
pub(crate) fn begins(lang: Lang, foes: &[String]) -> String {
    say!(
        lang,
        "Dövüş patlak veriyor. Karşısındakiler: {}. Henüz kimse vurmadı. Metni tam o anda, ilk hamleden hemen önce bitir; \
         dövüşü anlatma.",
        "A fight breaks out against {}. Nobody has struck yet. End the text at that very moment, just before the first \
         move; do not tell the fight.",
        foes.join(", ")
    )
}
