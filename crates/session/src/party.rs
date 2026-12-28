//! Those who travel with the hero, and the travellers who might. The program
//! makes them up, the DM lets them talk.

use serde::{Deserialize, Serialize};
use zar_rules::{
    About, Character, Class, Dice, Gender, Life, Monster, Names, Species, foes_allowed, gain, heal,
};

use crate::{
    Fact, FactKind, GameEvent, GameState, Lang, bonds,
    state::{fold, same_name},
    stories,
    words::{self, say},
};

/// How many can come along.
pub(crate) const MAX_PARTY: usize = 4;
/// Travellers the hero has not met yet.
const WAITING: usize = 3;
/// How many turns after they joined each part of a story can be told.
const PATIENCE: [u32; 3] = [0, 4, 10];
/// How far behind the hero companions may stay.
const NEAR: usize = 2;

/// What somebody carries around with them, told bit by bit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Story {
    /// Who they were, what they want, and what they keep to themselves.
    pub parts: [String; 3],
    /// What is to be done about it, once all is told.
    pub quest: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Companion {
    pub c: Character,
    /// How they are and how they talk.
    pub manner: String,
    pub(crate) story: Story,
    /// Parts of the story the hero has heard.
    pub told: usize,
    /// The turn in which they joined.
    pub since: u32,
}

/// What the player knows about a companion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CompanionView {
    pub character: Character,
    pub manner: String,
    pub told: Vec<String>,
    /// Whether there is more to hear.
    pub more: bool,
}

impl Companion {
    pub(crate) fn new(name: &str, species: Species, class: Class, manner: &str, story: Story) -> Self {
        let c = Character::create(name, species, class);
        Self { c, manner: manner.to_owned(), story, told: 0, since: 0 }
    }

    pub(crate) fn view(&self) -> CompanionView {
        CompanionView {
            character: self.c.clone(),
            manner: self.manner.clone(),
            told: self.heard().to_vec(),
            more: self.told < self.story.parts.len(),
        }
    }

    pub(crate) fn heard(&self) -> &[String] {
        &self.story.parts[..self.told.min(self.story.parts.len())]
    }

    /// The part they are ready to tell.
    pub(crate) fn next(&self, turn: u32) -> Option<&str> {
        let wait = *PATIENCE.get(self.told)?;
        (turn >= self.since + wait).then(|| self.story.parts[self.told].as_str())
    }

    pub(crate) fn describe(&self, lang: Lang) -> String {
        let (name, c) = (&self.c.name, &self.c);
        let gender = match c.about.gender {
            Gender::Woman => lang.pick(", kadın", ", a woman"),
            Gender::Man => lang.pick(", erkek", ", a man"),
            Gender::Nonbinary | Gender::Open => "",
        };
        let kind = format!("{} {}", words::species(lang, c.species), words::class(lang, c.class));
        say!(lang, "{name}, {kind}{gender}. Huyu: {}", "{name}, {kind}{gender}. Manner: {}", self.manner)
    }
}

pub(crate) fn companion<'a>(state: &'a GameState, name: &str) -> Option<&'a Companion> {
    state.party.iter().find(|p| same_name(&p.c.name, name.trim()))
}

pub(crate) fn stranger<'a>(state: &'a GameState, name: &str) -> Option<&'a Companion> {
    state.strangers.iter().find(|p| same_name(&p.c.name, name.trim()))
}

fn met(state: &GameState, p: &Companion) -> bool {
    state.npcs.iter().any(|n| same_name(&n.name, &p.c.name))
}

/// Companions who can fight.
pub(crate) fn ready(state: &GameState) -> Vec<String> {
    state.party.iter().filter(|p| p.c.life == Life::Awake).map(|p| p.c.name.clone()).collect()
}

/// Makes sure that some travellers wait to be met. They have dice of their
/// own, so that they do not change the rolls of the turn.
pub(crate) fn welcome(state: &mut GameState, seed: u64) {
    let mut dice = Dice::from_seed(seed.rotate_left(17) ^ 0x7a61_7220);
    let dead = |name: &str| state.npcs.iter().any(|n| !n.alive && same_name(&n.name, name));
    state.strangers.retain(|p| !dead(&p.c.name));
    while state.strangers.iter().filter(|p| !met(state, p)).count() < WAITING {
        let names = state.all_names();
        let names = Names::draw(&mut dice, &names.iter().map(String::as_str).collect::<Vec<_>>());
        let (gender, name) =
            if dice.roll(2) == 1 { (Gender::Woman, &names.women[0]) } else { (Gender::Man, &names.men[0]) };
        // Everybody can do something the others cannot.
        let known = || state.strangers.iter().chain(&state.party).map(|p| p.c.class);
        let mut classes: Vec<Class> = Class::ALL
            .into_iter()
            .filter(|&c| c != state.character.class && !known().any(|k| k == c))
            .collect();
        if classes.is_empty() {
            classes = Class::ALL.to_vec();
        }
        let mut one_of = |count: usize| dice.roll(count as u32) as usize - 1;
        let class = classes[one_of(classes.len())];
        let species = Species::ALL[one_of(Species::ALL.len())];
        let manners = stories::manners(state.lang);
        let manner = manners[one_of(manners.len())];
        let story = stories::story(state.lang, class, one_of(2));
        let mut p = Companion::new(name, species, class, manner, story);
        p.c.about = About { gender, ..About::default() };
        state.strangers.push(p);
    }
}

/// Whether the hero is in a tavern or on the way to one.
fn in_tavern(state: &GameState, input: &str) -> bool {
    let is = |text: &str, exact: &[&str]| {
        let text = fold(text);
        let mut words = text.split(|c: char| !c.is_alphanumeric());
        words.any(|w| {
            ["meyhane", "tavern", "birahane", "alehouse"].iter().any(|p| w.starts_with(p))
                || exact.contains(&w)
        })
    };
    let sure = ["han", "hana", "handa", "inn", "pub"];
    // "Hani" is an everyday word as well, so it counts only in a title.
    is(&state.scene.title, &["han", "hani", "inn", "pub"])
        || is(input, &sure)
        || is(&state.scene.description, &sure)
        || (state.scene.title.is_empty() && is(&state.premise, &sure))
}

/// Travellers the DM can bring in now, or who are already here.
pub(crate) fn around<'a>(state: &'a GameState, input: &str) -> Vec<&'a Companion> {
    if state.party.len() >= MAX_PARTY {
        return vec![];
    }
    let (tavern, text, scene) = (in_tavern(state, input), fold(input), state.scene.title.trim());
    let here = |p: &Companion| {
        let place = state.npcs.iter().find(|n| same_name(&n.name, &p.c.name)).map(|n| n.place.trim());
        match place {
            Some(place) => same_name(place, scene) || text.contains(&fold(&p.c.name)),
            None => tavern,
        }
    };
    state.strangers.iter().filter(|p| here(p)).collect()
}

/// Brings everybody to the level of the hero.
pub(crate) fn keep_up(state: &mut GameState) {
    let xp = state.character.xp;
    for p in &mut state.party {
        if p.c.xp < xp && p.c.life != Life::Dead {
            let more = xp - p.c.xp;
            gain(&mut p.c, more);
        }
    }
}

/// After a fight: the dead are left behind, and the others get up again.
pub(crate) fn settle(state: &mut GameState) {
    for p in &mut state.party {
        match p.c.life {
            Life::Awake => {}
            Life::Dead => {
                let npc = state.npcs.iter_mut().find(|n| same_name(&n.name, &p.c.name));
                npc.into_iter().for_each(|n| n.alive = false);
            }
            Life::Dying { .. } | Life::Stable => _ = heal(&mut p.c, 1),
        }
    }
    let dead = state.party.iter().filter(|p| p.c.life == Life::Dead).map(|p| p.c.name.clone());
    let dead: Vec<String> = dead.collect();
    state.party.retain(|p| p.c.life != Life::Dead);
    dead.iter().for_each(|name| bonds::lost(state, name));
    keep_up(state);
}

/// Lets somebody join. Travellers bring their own story, everybody else gets
/// `made`.
pub(crate) fn join(
    state: &mut GameState,
    name: &str,
    made: Option<Companion>,
    turn: u32,
) -> Result<String, String> {
    let lang = state.lang;
    let npc = state.npcs.iter().find(|n| same_name(&n.name, name.trim())).ok_or_else(|| {
        say!(
            lang,
            "{name} kayıtlarda yok; önce `upsert_npc` ile kaydet",
            "{name} is not on record; save them with upsert_npc first"
        )
    })?;
    let (name, alive) = (npc.name.clone(), npc.alive);
    if !alive {
        return Err(say!(lang, "{name} öldü", "{name} is dead"));
    }
    if companion(state, &name).is_some() {
        return Err(say!(lang, "{name} zaten yoldaş", "{name} is a companion already"));
    }
    if state.party.len() >= MAX_PARTY {
        return Err(say!(
            lang,
            "en çok {MAX_PARTY} yoldaş olabilir; önce birinin ayrılması gerekir",
            "there can be {MAX_PARTY} companions at most; one has to leave first"
        ));
    }
    let mut p = match state.strangers.iter().position(|p| same_name(&p.c.name, &name)) {
        Some(at) => state.strangers.remove(at),
        None => made.ok_or_else(|| {
            say!(
                lang,
                "{name} için `species`, `class`, `past`, `wish`, `secret` ve `quest` alanlarını da doldur",
                "for {name} fill in species, class, past, wish, secret and quest as well"
            )
        })?,
    };
    p.c.name.clone_from(&name);
    p.since = turn;
    state.party.push(p);
    keep_up(state);
    let title = state.scene.title.trim().to_owned();
    if let Some(npc) = state.npcs.iter_mut().find(|n| n.name == name && !title.is_empty()) {
        npc.place = title;
    }
    Ok(name)
}

/// Lets a companion go. They can come back later.
pub(crate) fn leave(state: &mut GameState, name: &str) -> Result<String, String> {
    let at = state.party.iter().position(|p| same_name(&p.c.name, name.trim())).ok_or_else(|| {
        say!(state.lang, "{name} yoldaşlardan biri değil", "{name} is not one of the companions")
    })?;
    let p = state.party.remove(at);
    let name = p.c.name.clone();
    state.strangers.push(p);
    Ok(name)
}

/// Tells the next part of a companion's story. The last one opens a quest.
pub(crate) fn tell(state: &mut GameState, name: &str, turn: u32) -> Result<GameEvent, String> {
    let lang = state.lang;
    let p =
        state.party.iter_mut().find(|p| same_name(&p.c.name, name.trim())).ok_or_else(|| {
            say!(lang, "{name} yoldaşlardan biri değil", "{name} is not one of the companions")
        })?;
    let text = p.next(turn).map(str::to_owned).ok_or_else(|| {
        say!(
            lang,
            "{name} şimdilik daha fazlasını anlatmıyor; bunu uydurma",
            "{name} does not tell more for now; do not make anything up"
        )
    })?;
    p.told += 1;
    let name = p.c.name.clone();
    if p.told == p.story.parts.len() {
        let text = format!("{name}: {}", p.story.quest);
        let id = state.facts.iter().map(|f| f.id).max().unwrap_or(0) + 1;
        state.facts.push(Fact { id, turn, kind: FactKind::Quest, text, open: true });
    }
    Ok(GameEvent::StoryTold { name, text })
}

/// Companions stay close to the hero and come along to other places.
pub(crate) fn follow(state: &mut GameState, mut on_event: impl FnMut(GameEvent)) {
    let hero = state.character.name.clone();
    let title = state.scene.title.trim().to_owned();
    for p in &state.party {
        let name = &p.c.name;
        let npc = state.npcs.iter_mut().find(|n| same_name(&n.name, name) && !title.is_empty());
        npc.into_iter().for_each(|n| n.place.clone_from(&title));
        let Some(map) = state.map.as_mut() else { continue };
        let at = map.people.iter().find(|q| same_name(&q.name, name)).map(|q| q.at);
        let far = at.map(|s| s.x.abs_diff(map.player.x).max(s.y.abs_diff(map.player.y)));
        if far.is_some_and(|far| far <= NEAR) {
            continue;
        }
        if let Some(path) = map.approach(name, &hero, &hero) {
            on_event(GameEvent::Moved { name: name.clone(), path });
        }
    }
}

/// What the model reads about the companions. Only the DM learns what they
/// have not told yet.
pub(crate) fn told(state: &GameState, turn: u32, for_dm: bool) -> String {
    let lang = state.lang;
    let mut out = String::new();
    if state.party.is_empty() {
        return out;
    }
    out.push_str(lang.pick("\n\n# Karakterin yoldaşları", "\n\n# The character's companions"));
    for p in &state.party {
        out.push_str(&format!("\n- {}", p.describe(lang)));
        if p.c.hp < p.c.max_hp {
            out.push_str(&say!(lang, " Can {}/{}.", " HP {}/{}.", p.c.hp, p.c.max_hp));
        }
        if !p.heard().is_empty() {
            let heard = p.heard().join(" ");
            out.push_str(&say!(lang, " Anlattığı: {heard}", " Has told: {heard}"));
        }
        if let Some(next) = p.next(turn).filter(|_| for_dm) {
            out.push_str(&say!(
                lang,
                " HENÜZ ANLATMADI (yalnız sana; sakin bir anda ya da sorulunca `tell_story` ile): {next}",
                " NOT TOLD YET (you alone know; tell_story in a quiet moment or when asked): {next}"
            ));
        }
    }
    if for_dm {
        let size = ready(state).len() + 1;
        let (count, worth) = foes_allowed(state.character.level, size);
        let least = worth * 3 / 5;
        let known = [Monster::Bandit, Monster::Goblin, Monster::Scout, Monster::BanditCaptain];
        let known = known.map(|m| format!("{} {}", m.name(), m.stats().xp)).join(", ");
        out.push_str(&say!(
            lang,
            "\nDövüşte {size} kişiler. Denk bir dövüş için düşmanların değerleri toplamı {least} ile {worth} arasında, \
             sayıları en çok {count} olsun ({known}).",
            "\nThey fight as {size}. For an even fight the foes are worth {least} to {worth} together and are {count} at \
             most ({known})."
        ));
    }
    out
}

/// The travellers the DM can use now.
pub(crate) fn offer(state: &GameState, input: &str) -> String {
    let lang = state.lang;
    let around = around(state, input);
    let mut out = String::new();
    if around.is_empty() {
        return out;
    }
    out.push_str(lang.pick(
        "\n\n# Yoldaş olabilecek yolcular\nKarakter bir handa ya da meyhanedeyse bunlardan bir ikisi orada oturuyor \
         olabilir. Sahneye uyunca `upsert_npc` ile tanıt; isimleri ve huyları kesindir. Katılmaya razı olurlarsa \
         `join_party`.",
        "\n\n# Travellers who might come along\nWhen the character is in an inn or tavern, one or two of these may be \
         sitting there. Introduce them with upsert_npc when it fits; their names and manners are fixed. When they \
         agree to come along, call join_party.",
    ));
    for p in around {
        let past = &p.story.parts[0];
        out.push_str(&say!(lang, "\n- {} Geçmişi: {past}", "\n- {} Past: {past}", p.describe(lang)));
    }
    out
}
