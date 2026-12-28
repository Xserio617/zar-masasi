//! After the death of the hero: the player goes on as a companion, or as
//! somebody new who joins the party.

use serde::{Deserialize, Serialize};
use zar_rules::{About, Character, Class, Dice, Gender, Life, Species, rest};

use crate::{
    Fact, FactKind, GameState, Npc, Person,
    bonds::Bond,
    fight,
    state::same_name,
    words::{self, say},
};

/// Somebody the player was before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fallen {
    pub name: String,
    /// Species and class, in the language of the game.
    pub kind: String,
    /// The last turn the player played them.
    pub last_turn: u32,
}

/// How somebody new comes to the party.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Arrival {
    Road,
    Captive,
    SameEnemy,
    Search,
}

/// What they were to the dead hero.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kinship {
    Stranger,
    Family,
    Friend,
}

impl Kinship {
    /// How much of what people felt for the dead passes into the pace, in percent.
    fn likeness(self) -> i32 {
        match self {
            Self::Stranger => 0,
            Self::Friend => 40,
            Self::Family => 75,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Heir {
    Companion {
        name: String,
    },
    New {
        name: String,
        species: Species,
        class: Class,
        #[serde(default)]
        about: About,
        arrival: Arrival,
        kinship: Kinship,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum HeirError {
    #[error("the character is alive")]
    Alive,
    #[error("nobody is left to go on with")]
    NobodyLeft,
    #[error("there is no such companion")]
    NotFound,
    #[error("the name is empty")]
    NoName,
    #[error("somebody has that name already")]
    NameTaken,
}

impl GameState {
    /// Puts somebody else in the place of the dead hero, one level lower.
    /// `turn` is the last one played.
    pub fn succeed(&mut self, heir: Heir, turn: u32) -> Result<(), HeirError> {
        if self.character.life != Life::Dead {
            return Err(HeirError::Alive);
        }
        if self.party.is_empty() {
            return Err(HeirError::NobodyLeft);
        }
        let (lang, level) = (self.lang, self.character.level.saturating_sub(1).max(1));
        let (hero, note, likeness) = match heir {
            Heir::Companion { name } => {
                let at = self.party.iter().position(|p| same_name(&p.c.name, name.trim()));
                let p = self.party.remove(at.ok_or(HeirError::NotFound)?);
                let mut hero = Character::at_level(&p.c.name, p.c.species, p.c.class, level);
                hero.about = p.c.about.clone();
                hero.about.personality.clone_from(&p.manner);
                hero.about.past = p.story.parts.join(" ");
                (hero.items, hero.story_items, hero.worn) = (p.c.items, p.c.story_items, p.c.worn);
                hero.check_gear();
                if p.told < p.story.parts.len() {
                    self.record(turn, FactKind::Quest, format!("{}: {}", hero.name, p.story.quest), true);
                }
                // From now on the player decides what they feel.
                self.npcs.retain(|n| !same_name(&n.name, &hero.name));
                if let Some(map) = &mut self.map
                    && let Some(at) = map.people.iter().position(|q| same_name(&q.name, &hero.name))
                {
                    let body = Person { name: self.character.name.clone(), at: map.player };
                    map.player = std::mem::replace(&mut map.people[at], body).at;
                    map.look();
                }
                let note = say!(
                    lang,
                    "{0} bugüne kadar ekipteydi, herkesi tanıyor. Ama ötekiler ona {1} gibi bağlı değil; o bağ \
                     baştan kurulacak.",
                    "{0} has been with the party all along and knows everybody. But the others are not as attached to \
                     {0} as they were to {1}; that has to grow from the start.",
                    hero.name,
                    self.character.name
                );
                (hero, note, Kinship::Friend.likeness())
            }
            Heir::New { name, species, class, about, arrival, kinship } => {
                let name = name.trim();
                if name.is_empty() {
                    return Err(HeirError::NoName);
                }
                if self.all_names().iter().any(|n| same_name(n, name)) {
                    return Err(HeirError::NameTaken);
                }
                let hero = Character { about, ..Character::at_level(name, species, class, level) };
                let how = match arrival {
                    Arrival::Road => lang
                        .pick("yolda ya da bir handa karşılaşıyorlar", "they meet on the road or in an inn"),
                    Arrival::Captive => lang.pick(
                        "ekip onu bir yerde tutsak ya da mahsur bulup kurtarıyor",
                        "the party finds them captive or trapped somewhere and frees them",
                    ),
                    Arrival::SameEnemy => lang.pick(
                        "ekiple aynı düşmanın ya da aynı işin peşinde, yolları orada kesişiyor",
                        "they are after the same enemy or the same goal, and that is where the paths cross",
                    ),
                    Arrival::Search => lang.pick(
                        "ekibi kendisi arayıp buluyor, çünkü olanları duymuş",
                        "they look for the party and find it, for they have heard what happened",
                    ),
                };
                let dead = &self.character.name;
                let tie = match kinship {
                    Kinship::Stranger => say!(lang, "{dead} ile tanışmıyordu", "they never knew {dead}"),
                    Kinship::Family => say!(lang, "{dead} ile aynı aileden", "they are family of {dead}"),
                    Kinship::Friend => {
                        say!(lang, "{dead} ile eski dosttu", "they were an old friend of {dead}")
                    }
                };
                let note = say!(
                    lang,
                    "{0} ekipten kimseyi tanımıyor, onlar da onu tanımıyor. Nasıl katılıyor: {how}. Bağı: {tie}. Bu turda \
                     ilk karşılaşmayı kur ve sonunda ekip onu yanına alsın. {dead} geride ne bıraktıysa yoldaşları \
                     sakladı ve ona veriyor; bunlar çantasında zaten var.",
                    "{0} knows nobody in the party, and nobody knows {0}. How they join: {how}. Their tie: {tie}. Set up \
                     the first meeting in this turn, and let the party take them along by its end. What {dead} left \
                     behind was kept by the companions, who hand it over; it is in the bag already.",
                    hero.name
                );
                if kinship != Kinship::Stranger {
                    self.record(turn, FactKind::Other, format!("{}: {tie}.", hero.name), true);
                }
                (hero, note, kinship.likeness())
            }
        };
        fight::wrap_up(self);
        let old = std::mem::replace(&mut self.character, hero);
        self.inherit(&old);
        let mut dice = Dice::from_seed(0);
        for p in &mut self.party {
            let _ = rest(&mut p.c, true, &mut dice);
        }
        for npc in &mut self.npcs {
            npc.bond.start_over(&old.name, likeness);
        }
        self.bury(&old, turn);
        self.opening = Some(say!(
            lang,
            "{0} öldü ve geri gelmez. Oyuncu artık {1} adlı karakteri oynuyor; \"sen\" bundan sonra {1} demek. {note} \
             Aradan zaman geçti, ekip o tehlikeden kurtuldu ve dinlendi. Karşılaşma ya da devam başka bir yerdeyse \
             `set_scene` kullan. Ölene yakın olanların yası bir iki sözle belli olsun.",
            "{0} is dead and does not come back. The player now plays {1}; from here on \"you\" is {1}. {note} Time has \
             passed, the party got out of that danger and has rested. Use set_scene if the story goes on somewhere \
             else. Let the grief of those who were close to the dead show in a word or two.",
            old.name,
            self.character.name
        ));
        Ok(())
    }

    fn record(&mut self, turn: u32, kind: FactKind, text: String, open: bool) {
        let id = self.facts.iter().map(|f| f.id).max().unwrap_or(0) + 1;
        self.facts.push(Fact { id, turn, kind, text, open });
    }

    /// The companions kept what the dead hero carried.
    fn inherit(&mut self, old: &Character) {
        let c = &mut self.character;
        for item in &old.items {
            match c.items.iter_mut().find(|i| i.kind == item.kind) {
                Some(pile) => pile.count = pile.count.saturating_add(item.count),
                None => c.items.push(*item),
            }
        }
        for item in &old.story_items {
            if !c.story_items.iter().any(|i| same_name(&i.name, &item.name)) {
                c.story_items.push(item.clone());
            }
        }
    }

    fn bury(&mut self, old: &Character, turn: u32) {
        let lang = self.lang;
        let gender = match old.about.gender {
            Gender::Woman => lang.pick(", kadın", ", a woman"),
            Gender::Man => lang.pick(", erkek", ", a man"),
            Gender::Nonbinary | Gender::Open => "",
        };
        let kind = format!("{} {}{gender}", words::species(lang, old.species), words::class(lang, old.class));
        self.record(turn, FactKind::Death, say!(lang, "{} öldü.", "{} died.", old.name), false);
        self.npcs.push(Npc {
            name: old.name.clone(),
            place: self.scene.title.clone(),
            attitude: String::new(),
            note: say!(lang, "{kind}. Ekibin eski lideri.", "{kind}. Led the party before."),
            alive: false,
            adult: None,
            bond: Bond::default(),
        });
        self.fallen.push(Fallen { name: old.name.clone(), kind, last_turn: turn });
    }
}
