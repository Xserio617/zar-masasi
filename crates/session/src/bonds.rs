//! What people feel about the hero. The DM says who was moved, which way and
//! how strongly; the program keeps the numbers.

use serde::{Deserialize, Serialize};

use crate::{GameEvent, GameState, Lang, Npc, state::same_name, words::say};

/// How close somebody has to be before love is possible.
pub(crate) const LOVE: i32 = 60;
/// Whoever is this close mourns.
const DEAR: i32 = 40;
const CALM: i32 = 50;
/// A sad day passes by itself, one point each turn.
const MOURNING_ENDS: i32 = 45;

/// What somebody is to the hero from the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tie {
    #[default]
    Stranger,
    Family,
    Friend,
    Enemy,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bond {
    /// From -100 to 100. Somebody the hero has just met is at 0.
    pub closeness: i32,
    /// How fast they warm to the hero, in percent. It does not slow a quarrel.
    pub pace: i32,
    /// How happy they are, from 0 to 100.
    pub mood: i32,
    pub tie: Tie,
    /// They and the hero are a couple.
    pub romance: bool,
    /// Whom they mourn.
    pub mourns: Option<String>,
}

impl Default for Bond {
    fn default() -> Self {
        Self { closeness: 0, pace: 100, mood: CALM, tie: Tie::Stranger, romance: false, mourns: None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Way {
    Closer,
    Apart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Strength {
    Little,
    Clear,
    Deep,
}

impl Bond {
    pub(crate) fn tied(tie: Tie) -> Self {
        let (closeness, pace) = match tie {
            Tie::Stranger => (0, 100),
            Tie::Family => (30, 175),
            Tie::Friend => (30, 150),
            Tie::Enemy => (-40, 50),
        };
        Self { closeness, pace, tie, ..Self::default() }
    }

    /// Adds points and returns what came of them after the pace.
    pub(crate) fn add(&mut self, points: i32) -> i32 {
        let points = if points > 0 { (points * self.pace / 100).max(1) } else { points };
        let before = self.closeness;
        self.closeness = (before + points).clamp(-100, 100);
        self.romance &= self.closeness > 0;
        self.closeness - before
    }

    fn quicken(&mut self, percent: i32) {
        self.pace = (self.pace + percent).clamp(25, 250);
    }

    fn cheer(&mut self, points: i32) {
        self.mood = (self.mood + points).clamp(0, 100);
    }

    pub(crate) fn feel(&mut self, way: Way, strength: Strength) -> i32 {
        let points = match strength {
            Strength::Little => 3,
            Strength::Clear => 8,
            Strength::Deep => 15,
        };
        let sign = if way == Way::Closer { 1 } else { -1 };
        self.cheer(sign * points);
        let change = self.add(sign * points);
        // What goes deep is not forgotten: it changes how easily they trust.
        if strength == Strength::Deep {
            self.quicken(sign * 15);
        }
        change
    }

    /// The hero drew a weapon on them, and they lived.
    pub(crate) fn attacked(&mut self) {
        self.add(-40);
        self.quicken(-25);
        self.cheer(-15);
    }

    fn mourn(&mut self, name: &str, points: i32) {
        self.cheer(-points);
        if self.mood < MOURNING_ENDS {
            self.mourns = Some(name.to_owned());
        }
    }

    /// The hero is dead and somebody else takes their place: as if they had
    /// never met. Only the pace remembers what the old hero was to them.
    pub(crate) fn start_over(&mut self, dead: &str, likeness: i32) {
        let old = std::mem::take(self);
        self.mood = old.mood;
        self.mourns = old.mourns;
        if old.closeness >= DEAR || old.romance {
            self.mourn(dead, old.closeness / 2 + if old.romance { 15 } else { 0 });
        }
        self.pace = (100 + old.closeness * likeness / 100).clamp(25, 250);
    }

    /// Nothing worth telling the model.
    fn is_plain(&self) -> bool {
        self.closeness.abs() < 20
            && (41..65).contains(&self.mood)
            && self.tie == Tie::Stranger
            && !self.romance
            && self.mourns.is_none()
    }

    /// In words, for the model. The numbers stay with the program.
    pub(crate) fn describe(&self, lang: Lang) -> String {
        if self.is_plain() {
            return String::new();
        }
        // The interface has the same steps in `bonds.ts`.
        let feeling = match self.closeness {
            ..=-60 => lang.pick("nefret ediyor", "hates them"),
            -59..=-20 => lang.pick("soğuk ve güvensiz", "cold and distrustful"),
            -19..=19 => lang.pick("henüz mesafeli", "still reserved"),
            20..=39 => lang.pick("ısınmaya başladı", "warming to them"),
            40..=69 => lang.pick("dost", "a friend"),
            _ => lang.pick("çok yakın, canını emanet eder", "very close, would trust them with their life"),
        };
        let mood = match self.mood {
            ..=20 => lang.pick("yıkılmış", "heartbroken"),
            21..=40 => lang.pick("üzgün", "sad"),
            41..=64 => lang.pick("sakin", "calm"),
            _ => lang.pick("neşeli", "happy"),
        };
        let tie = match self.tie {
            Tie::Stranger => "",
            Tie::Family => lang.pick(", ailesinden", ", family"),
            Tie::Friend => lang.pick(", eskiden tanıyor", ", knows them from before"),
            Tie::Enemy => lang.pick(", eski düşmanı", ", an old enemy"),
        };
        let love = if self.romance { lang.pick(", sevgilisi", ", in love, a couple") } else { "" };
        let mut out = say!(
            lang,
            " Karaktere karşı: {feeling}{tie}{love}. Ruh hâli: {mood}.",
            " Towards the character: {feeling}{tie}{love}. Mood: {mood}."
        );
        if let Some(name) = &self.mourns {
            out.push_str(&say!(lang, " Yasını tuttuğu kişi: {name}.", " Mourns {name}."));
        }
        out
    }
}

fn find<'a>(state: &'a mut GameState, name: &str) -> Result<&'a mut Npc, String> {
    let lang = state.lang;
    let npc = state.npcs.iter_mut().find(|n| same_name(&n.name, name.trim())).ok_or_else(|| {
        say!(
            lang,
            "{name} kayıtlarda yok; önce `upsert_npc` ile kaydet",
            "{name} is not on record; save them with upsert_npc first"
        )
    })?;
    if npc.alive { Ok(npc) } else { Err(say!(lang, "{name} öldü", "{name} is dead")) }
}

pub(crate) fn feel(
    state: &mut GameState,
    name: &str,
    way: Way,
    strength: Strength,
    reason: String,
) -> Result<GameEvent, String> {
    let npc = find(state, name)?;
    let change = npc.bond.feel(way, strength);
    Ok(GameEvent::Bond { name: npc.name.clone(), change, reason })
}

/// Begins or ends a love story. It takes two adults who are close.
pub(crate) fn romance(state: &mut GameState, name: &str, begins: bool) -> Result<GameEvent, String> {
    let (lang, young) = (state.lang, state.character.about.age.is_some_and(|age| age < 18));
    let npc = find(state, name)?;
    let name = npc.name.clone();
    if begins {
        if young || npc.adult != Some(true) {
            return Err(say!(
                lang,
                "ikisi de yetişkin değilse ya da {name} için `adult` kayıtlı değilse olmaz",
                "not possible unless both are adults and adult is on record for {name}"
            ));
        }
        if npc.bond.tie == Tie::Family {
            return Err(say!(lang, "{name} aileden biri", "{name} is family"));
        }
        if npc.bond.closeness < LOVE {
            return Err(say!(
                lang,
                "{name} karaktere henüz bu kadar yakın değil; nazikçe geri çevirsin ya da zaman istesin",
                "{name} is not that close to the character yet; let them decline kindly or ask for time"
            ));
        }
    }
    if npc.bond.romance == begins {
        return Err(lang.pick("zaten öyle", "that is so already").to_owned());
    }
    npc.bond.romance = begins;
    npc.bond.cheer(if begins { 20 } else { -20 });
    Ok(GameEvent::Romance { name, begins })
}

/// With every turn people come back to themselves a little.
pub(crate) fn time_passes(state: &mut GameState) {
    for bond in state.npcs.iter_mut().map(|n| &mut n.bond) {
        bond.mood += (CALM - bond.mood).signum();
        if bond.mood >= MOURNING_ENDS {
            bond.mourns = None;
        }
    }
}

/// Gives points to somebody without a word of the DM. Returns the change.
pub(crate) fn reward(state: &mut GameState, name: &str, points: i32) -> i32 {
    find(state, name).map_or(0, |n| n.bond.add(points))
}

/// A companion has died, which nobody in the party takes lightly.
pub(crate) fn lost(state: &mut GameState, dead: &str) {
    let left: Vec<String> = state.party.iter().map(|p| p.c.name.clone()).collect();
    for name in left {
        if let Ok(npc) = find(state, &name) {
            npc.bond.mourn(dead, 20);
        }
    }
}
