//! A fight, turn by turn. The program runs it alone: the model says who fights
//! and learns afterwards how it ended.

use serde::{Deserialize, Serialize};
use zar_rules::{Character, Dice, Item, Life, Monster, Strike, fair, foes_allowed};

use crate::{
    GameState, Lang, Person, Spot,
    arena::Arena,
    bonds, party,
    state::same_name,
    words::{self, say},
};

/// Entries of the log that are kept.
const MAX_LOG: usize = 80;
/// What a fight won together is worth to a companion.
const SIDE_BY_SIDE: i32 = 4;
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
    /// Walks less far in their next turn.
    #[serde(default)]
    pub slowed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Won,
    Fell,
    Escaped,
}

/// How it stands with the hero or a companion, and what is left of their turn.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Turn {
    pub initiative: i32,
    pub moves: usize,
    pub action: bool,
    pub bonus: bool,
    /// Attacks left of an attack action.
    pub strikes: u32,
    /// The light weapon used, which lets the other hand strike as well.
    pub light: Option<String>,
    pub reacted: bool,
    pub sneaked: bool,
    pub cleaved: bool,
    pub dodging: bool,
    pub disengaged: bool,
    pub prone: bool,
    /// Whom they hit last with a weapon, and whether it was a critical hit. A
    /// paladin can add to it.
    pub landed: Option<(String, bool)>,
    /// Strikes with abandon, and is easier to hit until their next turn.
    pub reckless: bool,
    /// Took the time to aim, so the next attack has advantage.
    pub aiming: bool,
    /// Whether what a class can do once in a turn was done.
    pub special: bool,

    // What stays from turn to turn.
    pub raging: bool,
    pub sorcery: bool,
    /// A rune burns on the weapon.
    pub runed: bool,
    /// A paladin's weapon is blessed.
    pub blessed: bool,
    /// Whether a mark was set in this fight. It moves on when its foe falls.
    pub marking: bool,
    pub quarry: Option<String>,
    /// The sides of a bard's die that waits for a miss.
    pub inspired: u32,
    /// Hit points that go first and do not last.
    pub spare: i32,
}

/// A companion who fights beside the hero.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Ally {
    pub name: String,
    pub turn: Turn,
    pub dead: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fight {
    pub foes: Vec<Foe>,
    pub(crate) hero: Turn,
    #[serde(default)]
    pub(crate) allies: Vec<Ally>,
    /// Zero until the initiative is rolled.
    pub round: u32,
    pub log: Vec<FightEvent>,
    pub result: Option<Outcome>,
    /// Weapons lying about, picked up after a victory.
    pub(crate) hurled: Vec<Item>,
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
        /// Who healed them, when it was somebody else.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<String>,
    },
    /// Harm that did not get through.
    Softened {
        name: String,
        what: String,
        total: i32,
    },
    /// Somebody who lies there fights for their life.
    DeathSave {
        name: String,
        roll: u32,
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
    /// The three ways to heal are for oneself when nobody is named.
    Cure {
        #[serde(default)]
        target: Option<String>,
    },
    HealingWord {
        #[serde(default)]
        target: Option<String>,
    },
    LayOnHands {
        #[serde(default)]
        target: Option<String>,
    },
    Inspire {
        target: String,
    },
    /// A ranger's mark or a warlock's hex.
    Mark {
        target: String,
    },
    /// A witch's look, which leaves a foe open and off balance.
    EvilEye {
        target: String,
    },
    Aim,
    RuneEdge,
    RuneWard,
    Brace,
    SacredWeapon,
    Rage,
    Reckless,
    Smite,
    Sorcery,
    Rush,
    PatientDefense,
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
    pub slowed: bool,
    /// The hero hunts or has cursed them.
    pub marked: bool,
    /// Tiles from the hero.
    pub away: Option<usize>,
}

/// The hero or a companion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FriendView {
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub life: Life,
    pub spare: i32,
    /// What lies on them, such as "raging".
    pub states: Vec<&'static str>,
}

/// Something the hero can do for somebody, and for whom.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Aid {
    pub what: &'static str,
    pub targets: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FightView {
    pub round: u32,
    pub result: Option<Outcome>,
    pub order: Vec<(String, i32)>,
    pub foes: Vec<FoeView>,
    /// The hero comes first.
    pub team: Vec<FriendView>,
    pub moves: usize,
    pub action: bool,
    pub bonus: bool,
    pub prone: bool,
    pub dodging: bool,
    pub attacks: Vec<Choice>,
    /// The other actions that are possible now, by the name of their type.
    pub others: Vec<&'static str>,
    pub aid: Vec<Aid>,
    pub slots: u8,
    /// How often other things still work, by the name of their type.
    pub left: Vec<(&'static str, u8)>,
    /// Where the hero can walk to.
    pub reach: Vec<Spot>,
    pub log: Vec<FightEvent>,
}

/// Somebody who fights. The hero is the first friend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Who {
    Friend(usize),
    Foe(usize),
}

impl Fight {
    pub(crate) fn standing(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.foes.len()).filter(|&i| self.foes[i].fate == Fate::Standing)
    }

    pub(crate) fn find(&self, name: &str) -> Option<usize> {
        self.standing().find(|&i| same_name(&self.foes[i].name, name.trim()))
    }

    /// The turn of a friend.
    pub(crate) fn turn(&self, friend: usize) -> &Turn {
        friend.checked_sub(1).and_then(|i| self.allies.get(i)).map_or(&self.hero, |a| &a.turn)
    }

    pub(crate) fn turn_mut(&mut self, friend: usize) -> &mut Turn {
        match friend.checked_sub(1).and_then(|i| self.allies.get_mut(i)) {
            Some(ally) => &mut ally.turn,
            None => &mut self.hero,
        }
    }

    /// Everybody, whoever acts first at the top.
    pub(crate) fn order(&self) -> Vec<Who> {
        let mut all: Vec<(i32, Who)> =
            (0..=self.allies.len()).map(|i| (self.turn(i).initiative, Who::Friend(i))).collect();
        all.extend(self.foes.iter().enumerate().map(|(i, f)| (f.initiative, Who::Foe(i))));
        all.sort_by_key(|(initiative, _)| -initiative);
        all.into_iter().map(|(_, who)| who).collect()
    }

    pub(crate) fn named_order(&self, hero: &str) -> Vec<(String, i32)> {
        let entry = |who: Who| match who {
            Who::Foe(i) => (self.foes[i].name.clone(), self.foes[i].initiative),
            Who::Friend(0) => (hero.to_owned(), self.hero.initiative),
            Who::Friend(i) => (self.allies[i - 1].name.clone(), self.turn(i).initiative),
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
    let friends = party::ready(state);
    let size = friends.len() + 1;
    if !fair(level, size, &kinds) {
        let (count, worth) = foes_allowed(level, size);
        let fits: Vec<String> = Monster::ALL
            .iter()
            .filter(|m| m.stats().xp <= worth)
            .map(|m| format!("{} {}", m.name(), m.stats().xp))
            .collect();
        return Err(say!(
            lang,
            "karakterin tarafı {size} kişi ve buna dayanamaz. En çok {count} düşman olabilir ve değerleri toplamı {worth} sınırını \
             aşamaz: {}. Daha az ya da daha zayıf düşman seç, ya da dövüş yerine başka bir çıkış yaz",
            "the character's side has {size} and would not stand a chance. There may be at most {count} foes, worth at most \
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
    for name in &friends {
        if !map.people.iter().any(|p| same_name(&p.name, name)) {
            let hero = state.character.name.clone();
            map.approach(name, &hero, &hero);
        }
    }
    // Whoever finds no room stays out of it.
    let beside = |name: &String| map.people.iter().any(|p| same_name(&p.name, name));
    let allies = friends.iter().filter(|n| beside(n));
    let allies =
        allies.map(|n| Ally { name: n.clone(), turn: Turn::default(), dead: false }).collect::<Vec<_>>();
    let mut ready: Vec<Foe> = vec![];
    for (given, kind) in foes {
        let given = given.trim();
        if given.is_empty() || same_name(given, &state.character.name) {
            return Err(lang.pick("her düşmanın bir adı olmalı", "every foe needs a name").to_owned());
        }
        if state.party.iter().any(|p| same_name(&p.c.name, given)) {
            return Err(say!(
                lang,
                "{given} karakterin yoldaşı, düşmanı olamaz; önce `leave_party` ile ayrılması gerekir",
                "{given} is a companion of the character and cannot be a foe; they would have to leave_party first"
            ));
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
            slowed: false,
        });
    }
    let names = ready.iter().map(|f| f.name.clone()).collect();
    state.map = Some(map);
    state.fight = Some(Fight {
        foes: ready,
        hero: Turn::default(),
        allies,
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
    let mut team = team(&after, &fight);
    let mut arena = Arena::new(&mut team, &mut map, &mut fight, dice);
    arena.act(action)?;
    let events = arena.events;
    let mut team = team.into_iter();
    after.character = team.next().ok_or(FightError::NoFight)?;
    for (c, ally) in team.zip(&mut fight.allies) {
        ally.dead = c.life == Life::Dead;
        if let Some(p) = after.party.iter_mut().find(|p| same_name(&p.c.name, &ally.name)) {
            p.c = c;
        }
    }
    if fight.result.is_some() {
        for npc in &mut after.npcs {
            let Some(foe) = fight.foes.iter().find(|f| same_name(&f.name, &npc.name)) else { continue };
            npc.alive &= foe.fate != Fate::Down;
            npc.bond.attacked();
        }
        party::settle(&mut after);
        if fight.result == Some(Outcome::Won) {
            for name in party::ready(&after) {
                bonds::reward(&mut after, &name, SIDE_BY_SIDE);
            }
        }
    }
    fight.log.extend(events.iter().cloned());
    let old = fight.log.len().saturating_sub(MAX_LOG);
    fight.log.drain(..old);
    (after.fight, after.map) = (Some(fight), Some(map));
    *state = after;
    Ok(events)
}

/// The hero and those who fight beside them, in the order of the fight.
fn team(state: &GameState, fight: &Fight) -> Vec<Character> {
    let ally = |a: &Ally| state.party.iter().find(|p| same_name(&p.c.name, &a.name)).map(|p| p.c.clone());
    // Only the fight itself takes companions away, and it is over then.
    let gone =
        |a: &Ally| Character { name: a.name.clone(), life: Life::Dead, hp: 0, ..state.character.clone() };
    std::iter::once(state.character.clone())
        .chain(fight.allies.iter().map(|a| ally(a).unwrap_or_else(|| gone(a))))
        .collect()
}

/// What the player sees of the fight.
pub(crate) fn view(state: &GameState) -> Option<FightView> {
    let mut fight = state.fight.clone()?;
    let mut map = state.map.clone()?;
    let mut team = team(state, &fight);
    let mut dice = Dice::from_seed(0);
    Some(Arena::new(&mut team, &mut map, &mut fight, &mut dice).view())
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
    let friends = |dead: bool| -> Vec<String> {
        fight.allies.iter().filter(|a| a.dead == dead).map(|a| a.name.clone()).collect()
    };
    for (names, tr, en) in [
        (friends(false), "Yanında dövüşen yoldaşları", "Companions who fought beside them"),
        (friends(true), "Dövüşte ölen yoldaşları", "Companions who died in the fight"),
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
