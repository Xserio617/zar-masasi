//! Collects what the model wants to happen and carries it out afterwards.

use std::collections::HashSet;

use serde::Deserialize;
use serde_json::Value;
use zar_ai::ToolCall;
use zar_rules::{
    Ability, CheckRequest, Dice, Life, Names, RollMode, Skill, Slot, ability_check, gain, progress, put_on,
};

use crate::{
    FactKind, GameEvent, GameState, Ground, Lang, Npc, Object, PastTurn, bonds, party, prompt, records,
    state::{fold, same_name},
    tools::{self, filled, item_kind, on_record, parse},
    words::{self, say},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum When {
    Always,
    Success,
    Failure,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Topic {
    Bag,
    Character,
    Map,
    Person,
    Past,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadInput {
    topic: Topic,
    #[serde(default)]
    query: Option<String>,
}

/// A story that has just begun asks for no more than `EARLY_DC`.
const EARLY_TURNS: usize = 10;
const EARLY_DC: u8 = 12;

/// The model says how hard something is and the program sets the number: left
/// to itself it asks a beginner for 15 or 17 nearly every time.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Difficulty {
    Easy,
    Normal,
    Hard,
    VeryHard,
}

impl Difficulty {
    fn dc(self, played: usize) -> u8 {
        let dc = match self {
            Self::Easy => 8,
            Self::Normal => 10,
            Self::Hard => 15,
            Self::VeryHard => 20,
        };
        if played < EARLY_TURNS { dc.min(EARLY_DC) } else { dc }
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckPlan {
    #[serde(default)]
    lead: String,
    reason: String,
    ability: Ability,
    skill: Option<Skill>,
    difficulty: Difficulty,
    mode: RollMode,
    success: String,
    failure: String,
}

#[derive(Clone, Deserialize)]
struct Move {
    who: String,
    to: String,
    when: When,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResolveInput {
    attempt: String,
    uses_items: bool,
    #[serde(default)]
    items: Vec<String>,
    people: Vec<String>,
    /// Those of them who are where the character is.
    present: Vec<String>,
    #[serde(default)]
    moves: Vec<Move>,
    relies_on_past: bool,
    #[serde(default)]
    check: Option<CheckPlan>,
    #[serde(default)]
    outcome: String,
}

/// What must be read before it may be worked with.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Need {
    Bag,
    Character,
    Map,
    /// The position in the list of people.
    Person(usize),
    /// Somebody who is not on record, which is an answer as well.
    Nobody(String),
    Past,
}

/// Whether failing at it can draw blood. Words, wits and hiding cannot.
fn endangers_the_body(skill: Skill) -> bool {
    use Skill::*;
    matches!(skill, Acrobatics | Athletics | SleightOfHand | Survival)
}

struct Queued {
    when: When,
    call: ToolCall,
}

pub(crate) struct Decision {
    pub attempt: String,
    pub shows_bag: bool,
    pub people: Vec<String>,
    /// What the character uses.
    items: Vec<String>,
    present: Vec<String>,
    outcome: String,
    check: Option<CheckPlan>,
    effects: Vec<Queued>,
    moves: Vec<Move>,
    /// How many turns were played before this one.
    played: usize,
}

pub(crate) enum Step {
    Answer(String),
    Refused(String),
    /// Refused, and the queue was emptied: the decision has to be made anew.
    StartOver(String),
    Done(Box<Decision>),
}

pub(crate) struct Deciding<'a> {
    start: &'a GameState,
    history: &'a [PastTurn],
    input: &'a str,
    names: &'a Names,
    /// How the game would look after a success and after a failure.
    outcomes: [GameState; 2],
    effects: Vec<Queued>,
    read: HashSet<Need>,
    /// Read in the current reply, so the model has not seen it yet.
    reading: HashSet<Need>,
    /// The bag plays a part, so the narrator gets it as well.
    shows_bag: bool,
    /// What to look for when the past was not read.
    attempt: String,
}

impl<'a> Deciding<'a> {
    /// Reads in advance what is small and often needed: the character, the bag
    /// and the people who are here or named. A refused decision would send the
    /// whole request again, which costs far more.
    pub fn new(start: &'a GameState, history: &'a [PastTurn], input: &'a str, names: &'a Names) -> Self {
        let text = fold(input);
        let named = |name: &str| !name.trim().is_empty() && text.contains(&fold(name.trim()));
        let here = |name: &str| !start.scene.title.trim().is_empty() && is_here(start, name);
        let people = start.npcs.iter().enumerate().filter(|(_, n)| named(&n.name) || here(&n.name));
        let people = people.map(|(i, _)| Need::Person(i));
        Self {
            start,
            history,
            input,
            names,
            outcomes: [start.clone(), start.clone()],
            effects: vec![],
            read: people.chain([Need::Bag, Need::Character]).collect(),
            reading: HashSet::new(),
            shows_bag: false,
            attempt: String::new(),
        }
    }

    fn lang(&self) -> Lang {
        self.start.lang
    }

    pub fn read_in_advance(&self) -> String {
        let people =
            self.start.npcs.iter().enumerate().filter(|(i, _)| self.read.contains(&Need::Person(*i)));
        let own = [self.show(&Need::Character), self.show(&Need::Bag)];
        own.into_iter()
            .chain(people.map(|(_, n)| records::person(n, self.lang())))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The model gets to see the answers of its last reply.
    pub fn next_reply(&mut self) {
        self.read.extend(self.reading.drain());
    }

    fn show(&self, need: &Need) -> String {
        let (s, lang) = (self.start, self.lang());
        match need {
            Need::Bag => records::bag(&s.character, lang, true),
            Need::Character => records::character(&s.character, lang),
            // After a change of place it is the map of the new one that counts.
            Need::Map => match &self.outcomes[0].map {
                Some(map) => records::map(map, &s.character.name, lang),
                None => lang.pick("Henüz harita yok.", "There is no map yet.").to_owned(),
            },
            Need::Person(i) => records::person(&s.npcs[*i], lang),
            Need::Nobody(name) => say!(lang, "{name} kayıtlarda yok.", "{name} is not on record."),
            Need::Past => records::past(s, self.history, &self.attempt),
        }
    }

    /// Refuses with the missing records, which then count as read.
    fn require(&mut self, needs: Vec<Need>) -> Result<(), String> {
        let missing: Vec<Need> = needs.into_iter().filter(|n| !self.read.contains(n)).collect();
        if missing.is_empty() {
            return Ok(());
        }
        let shown: Vec<String> = missing.iter().map(|n| self.show(n)).collect();
        self.reading.extend(missing);
        Err(say!(
            self.lang(),
            "bunu henüz okumamıştın. Şöyle yazıyor:\n{}\nBunu aklında tutarak yeniden karar ver.",
            "you had not read this yet. It says:\n{}\nDecide again with it in mind.",
            shown.join("\n")
        ))
    }

    fn person(&self, name: &str) -> Option<usize> {
        self.start.npcs.iter().position(|n| same_name(&n.name, name.trim()))
    }

    pub fn handle(&mut self, call: &ToolCall, held: bool) -> Step {
        match call.name.as_str() {
            "read" => self.look_up(call).map_or_else(Step::Refused, Step::Answer),
            "resolve" => self.resolve(call, held),
            _ => self.queue(call).map_or_else(Step::Refused, Step::Answer),
        }
    }

    fn look_up(&mut self, call: &ToolCall) -> Result<String, String> {
        let ReadInput { topic, query } = parse(call.input.clone()?, self.lang())?;
        let query = query.unwrap_or_default();
        let need = match topic {
            Topic::Bag => Need::Bag,
            Topic::Character => Need::Character,
            Topic::Map => Need::Map,
            Topic::Person => {
                let name = filled(&query, "query", self.lang())?;
                self.person(&name).map_or(Need::Nobody(name), Need::Person)
            }
            Topic::Past => {
                let found = records::past(self.start, self.history, &filled(&query, "query", self.lang())?);
                self.reading.insert(Need::Past);
                return Ok(found);
            }
        };
        self.shows_bag |= need == Need::Bag;
        let text = self.show(&need);
        self.reading.insert(need);
        Ok(text)
    }

    fn queue(&mut self, call: &ToolCall) -> Result<String, String> {
        let mut input = call.input.clone()?;
        let when = input.as_object_mut().and_then(|o| o.remove("when")).unwrap_or(Value::Null);
        let when: When = serde_json::from_value(when).map_err(|_| {
            let tr = "`when` şunlardan biri olmalı: `always`, `success`, `failure`";
            self.lang().pick(tr, "when must be always, success or failure").to_owned()
        })?;
        let call = ToolCall { input: Ok(input), ..call.clone() };
        let clash = |other: When| other == when || other == When::Always || when == When::Always;
        if call.name == "damage" && self.effects.iter().any(|e| e.call.name == "damage" && clash(e.when)) {
            let en = "Damage is already queued, and a turn hurts once at most. This one is left out.";
            let tr = "Hasar zaten sırada ve bir tur en çok bir kez can yakar. Bu eklenmedi.";
            return Ok(self.lang().pick(tr, en).to_owned());
        }
        let who = |call: &ToolCall| {
            call.input
                .as_ref()
                .ok()
                .and_then(|i| i["name"].as_str())
                .map(|n| fold(n.trim()))
                .unwrap_or_default()
        };
        let again = |e: &Queued| e.call.name == "feel" && clash(e.when) && who(&e.call) == who(&call);
        if call.name == "feel" && self.effects.iter().any(again) {
            let en = "That is queued for this person already. This one is left out.";
            return Ok(self.lang().pick("Bu kişi için zaten sırada var. Bu eklenmedi.", en).to_owned());
        }
        let needs = self.needs(&call);
        self.shows_bag |= needs.contains(&Need::Bag);
        self.require(needs)?;
        if call.name == "upsert_npc" {
            self.check_name(&call)?;
        }

        let mut outcomes = self.outcomes.clone();
        for (at, state) in outcomes.iter_mut().enumerate() {
            if matches!((when, at), (When::Success, 1) | (When::Failure, 0)) {
                continue;
            }
            // Wounds depend on dice that have not been rolled yet.
            let (hp, life) = (state.character.hp, state.character.life);
            tools::apply(state, &call, &mut Dice::from_seed(0), self.turn())?;
            (state.character.hp, state.character.life) = (hp, life);
        }
        self.outcomes = outcomes;
        self.effects.push(Queued { when, call });
        let en = "Queued. The program carries it out after resolve.";
        Ok(self.lang().pick("Sıraya kondu. Program bunu `resolve` çağrısından sonra yapar.", en).to_owned())
    }

    /// New people are named by the program, the player or the story so far.
    fn check_name(&self, call: &ToolCall) -> Result<(), String> {
        let name = call.input.as_ref().ok().and_then(|i| i["name"].as_str()).unwrap_or_default().trim();
        let folded = fold(name);
        let given: Vec<&str> = self.names.women.iter().chain(&self.names.men).map(String::as_str).collect();
        let known =
            std::iter::once(self.start).chain(&self.outcomes).any(|s| known_person(s, name).is_some())
                || party::stranger(self.start, name).is_some();
        let mut words = folded.split(|c: char| !c.is_alphanumeric());
        if name.is_empty() || known || words.any(|w| given.iter().any(|g| fold(g) == w)) || self.told(&folded)
        {
            return Ok(());
        }
        Err(say!(
            self.lang(),
            "{name} senin uydurduğun bir isim. Onun yerine, burada ve bütün metinlerde şunlardan birini kullan: {}",
            "{name} is a name you made up. Use one of these instead, here and in every text: {}",
            given.join(", ")
        ))
    }

    /// Whether the player or the story so far has these words.
    fn told(&self, folded: &str) -> bool {
        let s = self.start;
        let on_map = s.map.iter().flat_map(|m| &m.people).map(|p| &p.name);
        let about = &s.character.about;
        [self.input, &s.premise, &s.scene.title, &s.scene.description, &about.personality, &about.past]
            .into_iter()
            .chain(self.history.iter().flat_map(|t| [t.player.as_str(), &t.narration]))
            .chain(s.facts.iter().map(|f| f.text.as_str()))
            .chain(s.secrets.iter().map(|x| x.text.as_str()))
            .chain(s.chapters.iter().map(|c| c.text.as_str()))
            .chain(on_map.map(String::as_str))
            .any(|text| fold(text).contains(folded))
    }

    fn turn(&self) -> u32 {
        self.history.len() as u32 + 1
    }

    fn needs(&self, call: &ToolCall) -> Vec<Need> {
        match call.name.as_str() {
            "give_item" | "give_story_item" | "take_item" => vec![Need::Bag],
            "damage" | "heal" | "rest" | "start_fight" => vec![Need::Character],
            "paint_map" if !self.effects.iter().any(|e| e.call.name == "draw_map") => {
                vec![Need::Map]
            }
            "upsert_npc" | "join_party" | "leave_party" | "tell_story" | "feel" | "romance" => {
                let name = call.input.as_ref().ok().and_then(|i| i["name"].as_str()).unwrap_or_default();
                self.person(name).map(Need::Person).into_iter().collect()
            }
            _ => vec![],
        }
    }

    /// A refused decision takes everything queued for it along. Otherwise what
    /// the model took back would still happen.
    fn resolve(&mut self, call: &ToolCall, held: bool) -> Step {
        self.decision(call, held).map_or_else(
            |e| {
                self.effects.clear();
                self.outcomes = [self.start.clone(), self.start.clone()];
                Step::StartOver(say!(
                    self.lang(),
                    "{e}\nArtık sırada hiçbir şey yok. Hâlâ olması gereken her etkiyi yeniden gönder, sonra `resolve` çağır.",
                    "{e}\nNothing is queued any more. Send every effect that should still happen again, then resolve."
                ))
            },
            |d| Step::Done(Box::new(d)),
        )
    }

    fn decision(&mut self, call: &ToolCall, held: bool) -> Result<Decision, String> {
        let input: ResolveInput = parse(call.input.clone()?, self.lang())?;
        let uses_items = input.uses_items || !input.items.is_empty();
        let mut needs: Vec<Need> =
            input.people.iter().filter_map(|p| self.person(p)).map(Need::Person).collect();
        if uses_items {
            needs.push(Need::Bag);
            self.shows_bag = true;
        }
        if input.relies_on_past && prompt::out_of_sight(self.start) > 0 {
            needs.push(Need::Past);
            self.attempt.clone_from(&input.attempt);
        }
        self.require(needs)?;
        // What was read before may be read again next to the decision. Models do
        // that all the time, and the records do not change during a turn.
        if held || !self.reading.is_subset(&self.read) {
            let tr = "bu yanıttaki başka bir çağrı reddedildi ya da okundu; önce o cevaplara bak";
            let en = "something else in this reply was refused or read; look at those answers first";
            return Err(self.lang().pick(tr, en).to_owned());
        }
        self.check(input)
    }

    fn check(&mut self, input: ResolveInput) -> Result<Decision, String> {
        let lang = self.lang();
        let states = || std::iter::once(self.start).chain(&self.outcomes);
        for name in &input.people {
            let known = |s: &GameState| s.npcs.iter().any(|n| same_name(&n.name, name.trim()));
            if !same_name(name.trim(), &self.start.character.name) && !states().any(known) {
                return Err(say!(
                    lang,
                    "{name} kayıtlarda yok; önce `upsert_npc` ile kaydet",
                    "{name} is not on record; save them with upsert_npc first"
                ));
            }
        }
        for name in &input.present {
            let Some(person) = self.outcomes.iter().find_map(|s| known_person(s, name)) else { continue };
            let scene = &self.outcomes[0].scene.title;
            if !states().any(|s| is_here(s, name)) {
                return Err(say!(
                    lang,
                    "{0} buna katılamaz: kayda göre {0} şurada: \"{1}\", karakter ise şurada: \"{scene}\". Karakter \
                     onun yanındaysa, başlığı harfi harfine o yer olan bir `set_scene` ve `draw_map` sıraya koy. O kişi \
                     aslında buradaysa, yeri \"{scene}\" olan bir `upsert_npc` sıraya koy. İkisi de değilse onu \
                     `present` içine yazma; o zaman ne konuşur ne bir şey yapar",
                    "{0} cannot take part: on record {0} is at \"{1}\" and the character is at \"{scene}\". If the \
                     character is with them, queue set_scene with that place as the title, word for word, and \
                     draw_map. If they are here after all, queue upsert_npc with place \"{scene}\". Otherwise leave \
                     them out of present, and they neither speak nor act",
                    person.name,
                    person.place
                ));
            }
        }
        for item in &input.items {
            let kind = item_kind(item);
            let held = |s: &GameState| {
                s.character.items.iter().any(|i| Some(i.kind) == kind)
                    || s.character.story_items.iter().any(|i| same_name(&i.name, item.trim()))
            };
            if !states().any(held) {
                return Err(say!(
                    lang,
                    "{item} çantada yok, o yüzden kullanılamaz. Onu yazma ve sonuçta eksik olduğunu söyle",
                    "{item} is not in the bag, so it cannot be used. Leave it out and let the outcome say it is missing"
                ));
            }
        }
        match &input.check {
            Some(plan) => {
                let hurts = self.effects.iter().any(|e| e.when == When::Failure && e.call.name == "damage");
                if let Some(skill) = plan.skill.filter(|&s| hurts && !endangers_the_body(s)) {
                    return Err(say!(
                        lang,
                        "{} yoklamasında başarısız olmak can yakmaz. `damage` olmadan karar ver; bedeli zaman, yer, \
                         güven ya da fark edilmek olsun",
                        "failing at {} does not wound anybody. Decide without damage; let it cost time, a position, \
                         trust or being noticed",
                        words::skill(lang, skill)
                    ));
                }
                filled(&plan.success, "success", lang)?;
                filled(&plan.failure, "failure", lang)?;
                roll(self.start, plan, self.history.len(), &mut Dice::from_seed(0))?;
            }
            None if self.effects.iter().any(|e| e.when != When::Always) => {
                let tr = "bazı etkiler `success` ya da `failure` bekliyor, ama yoklama yok";
                return Err(lang
                    .pick(tr, "effects wait for success or failure, but there is no check")
                    .to_owned());
            }
            None if input.outcome.trim().is_empty() => {
                let en = "outcome, when there is no check, must not be empty";
                return Err(lang.pick("yoklama yoksa `outcome` boş olamaz", en).to_owned());
            }
            None => {}
        }
        Ok(Decision {
            attempt: filled(&input.attempt, "attempt", lang)?,
            shows_bag: self.shows_bag,
            people: input.people,
            items: input.items,
            present: input.present,
            outcome: input.outcome.trim().to_owned(),
            check: input.check,
            effects: std::mem::take(&mut self.effects),
            moves: input.moves,
            played: self.history.len(),
        })
    }
}

fn known_person<'s>(state: &'s GameState, name: &str) -> Option<&'s Npc> {
    state.npcs.iter().find(|n| same_name(&n.name, name.trim()))
}

fn on_map(state: &GameState, name: &str) -> bool {
    state.map.as_ref().is_some_and(|m| m.people.iter().any(|p| same_name(&p.name, name.trim())))
}

/// Without a scene there is no place to compare with.
fn is_here(state: &GameState, name: &str) -> bool {
    let title = state.scene.title.trim();
    title.is_empty()
        || on_map(state, name)
        || known_person(state, name).is_some_and(|n| same_name(n.place.trim(), title))
}

fn roll(
    state: &GameState,
    plan: &CheckPlan,
    played: usize,
    dice: &mut Dice,
) -> Result<(String, GameEvent), String> {
    let lang = state.lang;
    let CheckPlan { lead, reason, ability, skill, difficulty, mode, .. } = plan.clone();
    let mode = state.character.roll_mode(skill, mode);
    let lead = lead.trim().to_owned();
    let request = CheckRequest { ability, skill, dc: difficulty.dc(played), mode };
    let r = ability_check(&state.character, &request, dice).map_err(|e| words::rule_error(lang, e))?;
    let text = if r.success {
        say!(lang, "Yoklama BAŞARILI. {}", "SUCCESS on the check. {}", plan.success)
    } else {
        say!(
            lang,
            "Yoklama BAŞARISIZ. Karakter istediğini elde edemedi: {reason}. {}",
            "FAILURE on the check. They did not get what they tried for: {reason}. {}",
            plan.failure
        )
    };
    Ok((text, GameEvent::Check { lead, reason, request, result: r }))
}

/// Moves somebody on the map. What cannot be is left out without a word: asking
/// again would cost far more than a step not taken.
fn walk(state: &mut GameState, m: &Move, on_event: &mut impl FnMut(GameEvent)) -> Option<String> {
    let (who, to, lang) = (m.who.trim(), m.to.trim(), state.lang);
    let player = state.character.name.clone();
    let is_player = same_name(who, &player);
    let person = known_person(state, who);
    let able = if is_player { state.character.life == Life::Awake } else { person.is_none_or(|n| n.alive) };
    let here = is_player || on_map(state, who) || person.is_some_and(|_| is_here(state, who));
    let stays = same_name(to, "away") && party::companion(state, who).is_some();
    if !able || !here || stays || same_name(who, to) {
        return None;
    }
    let name = if is_player { player.clone() } else { person.map_or(who, |n| &n.name).to_owned() };
    let map = state.map.as_mut()?;
    if same_name(to, "away") {
        let before = map.people.len();
        map.people.retain(|p| !same_name(&p.name, who));
        return (map.people.len() < before).then(|| say!(lang, "{name} gidiyor.", "{name} leaves."));
    }
    let comes_in = !is_player && !map.people.iter().any(|p| same_name(&p.name, who));
    let path = map.approach(&name, to, &player)?;
    if path.len() == 1 && !comes_in {
        return None;
    }
    on_event(GameEvent::Moved { name: name.clone(), path });
    let tile = Ground::ALL.iter().map(|g| g.name()).chain(Object::ALL.iter().map(|o| o.name()));
    let to = tile.into_iter().find(|t| words::means(to, t)).map_or(to, |t| words::plain(lang, t));
    Some(say!(lang, "{name} şunun yanına gidiyor: {to}.", "{name} walks up to {to}."))
}

/// What the player reads while things happen, so that it is not told again.
fn already_read(text: &str, lang: Lang) -> Option<String> {
    let text = Some(text).filter(|t| !t.is_empty())?;
    Some(say!(
        lang,
        "Oyuncu şunu zaten okudu, yani oraya gidiş ya da deneme anlatıldı. İlk cümlen bunun devamı olsun, aynı şeyi başka \
         sözlerle tekrar etme: {text}",
        "The player has already read this, so the way there or the attempt is told. Your first sentence comes after it, never \
         the same again in other words: {text}"
    ))
}

/// A companion whose own quest is done does not forget who helped.
fn helped(state: &mut GameState, event: &GameEvent) -> Option<GameEvent> {
    let GameEvent::Settled { kind: FactKind::Quest, text } = event else { return None };
    let (name, quest) = text.split_once(": ")?;
    let name = party::companion(state, name)?.c.name.clone();
    Some(GameEvent::Bond { change: bonds::reward(state, &name, 20), name, reason: quest.to_owned() })
}

/// Percent of the way to the next level.
fn worth(event: &GameEvent) -> u32 {
    match event {
        GameEvent::Settled { kind: FactKind::Quest, .. } => 35,
        GameEvent::Settled { .. } => 10,
        GameEvent::SecretRevealed { .. } => 8,
        GameEvent::SceneChanged { back: false, .. } => 5,
        GameEvent::Check { result, .. } if result.success => 3,
        _ => 0,
    }
}

impl Decision {
    /// Rolls the dice and changes the state. Returns what the narrator tells.
    pub fn carry_out(
        &self,
        state: &mut GameState,
        dice: &mut Dice,
        turn: u32,
        mut happened: impl FnMut(GameEvent),
    ) -> Vec<String> {
        let lang = state.lang;
        let mut told = vec![];
        let begun = !state.scene.title.trim().is_empty();
        let mut earned = 0;
        let mut on_event = |event: GameEvent| {
            // The place where the story opens is no feat.
            if begun || !matches!(event, GameEvent::SceneChanged { .. }) {
                earned += worth(&event);
            }
            happened(event);
        };
        if !self.outcome.is_empty() {
            told.push(self.outcome.clone());
        }
        let mut skipped = None;
        let before = state.npcs.clone();
        let from = state.scene.title.clone();
        if let Some(plan) = &self.check {
            match roll(state, plan, self.played, dice) {
                Ok((text, event)) => {
                    told.extend(already_read(plan.lead.trim(), lang));
                    let success = matches!(&event, GameEvent::Check { result, .. } if result.success);
                    skipped = Some(if success { When::Failure } else { When::Success });
                    told.push(text);
                    on_event(event);
                }
                Err(e) => {
                    told.push(say!(lang, "Deneme gerçekleşmedi: {e}.", "The attempt did not happen: {e}."))
                }
            }
        }
        for Queued { when, call } in &self.effects {
            let without_check = skipped.is_none() && *when != When::Always;
            if skipped == Some(*when) || without_check {
                continue;
            }
            match tools::apply(state, call, dice, turn) {
                Ok((text, event)) => {
                    match &event {
                        Some(GameEvent::SecretRevealed { text }) => {
                            told.push(say!(
                                lang,
                                "Karakter şunu öğreniyor: {text}",
                                "The character learns: {text}"
                            ));
                        }
                        Some(GameEvent::SceneChanged { way, back, .. }) => {
                            told.extend(already_read(way, lang));
                            let en = "They have been in this place before.";
                            told.extend(back.then(|| lang.pick("Buraya daha önce de geldi.", en).to_owned()));
                        }
                        Some(GameEvent::StoryTold { name, text }) => told.push(say!(
                            lang,
                            "{name}, karaktere kendi hikâyesinden şunu anlatıyor; bunu kendi ağzından, kendi sözleriyle \
                             söylet: {text}",
                            "{name} tells the character this about themselves; let them say it in their own words: \
                             {text}"
                        )),
                        Some(GameEvent::Settled { text, .. }) => {
                            told.push(say!(
                                lang,
                                "Karakter şunu başardı: {text}",
                                "The character has achieved this: {text}"
                            ));
                        }
                        Some(
                            GameEvent::Damage { .. }
                            | GameEvent::Heal { .. }
                            | GameEvent::FightBegins { .. }
                            | GameEvent::Rested { .. }
                            | GameEvent::Joined { .. }
                            | GameEvent::Left { .. }
                            | GameEvent::Bond { .. }
                            | GameEvent::Romance { .. }
                            | GameEvent::ItemGained { .. }
                            | GameEvent::ItemLost { .. },
                        ) => told.push(text),
                        _ => {}
                    }
                    let grateful = event.as_ref().and_then(|e| helped(state, e));
                    event.into_iter().chain(grateful).for_each(&mut on_event);
                }
                Err(e) => told.push(say!(
                    lang,
                    "Şu sonuçta gerçekleşmedi: `{}` ({e}).",
                    "This did not happen after all: {} ({e}).",
                    call.name
                )),
            }
        }
        let travelled = !same_name(from.trim(), state.scene.title.trim());
        let mut left = vec![];
        for m in &self.moves {
            let without_check = skipped.is_none() && m.when != When::Always;
            let away = same_name(m.to.trim(), "away");
            // Whoever sets out with the character leaves the old place, not the new one.
            if skipped == Some(m.when) || without_check || (away && travelled) {
                continue;
            }
            if away {
                left.push(m.who.trim());
            }
            told.extend(walk(state, m, &mut on_event));
        }
        self.show_present(state, &left);
        self.bring_along(state, &before);
        party::follow(state, &mut on_event);
        let c = &mut state.character;
        for item in &self.items {
            let item = &on_record(c, item);
            let held = matches!(c.slot_of(item), Some(Slot::MainHand | Slot::OffHand));
            if held && !c.worn.iter().any(|w| same_name(&w.item, item)) {
                let _ = put_on(c, item);
            }
        }
        let amount = progress(c).need * earned / 100;
        if amount > 0 && c.life != Life::Dead {
            let levels = gain(c, amount);
            happened(GameEvent::Experience { amount });
            if levels > 0 {
                happened(GameEvent::LevelUp { level: c.level, max_hp: c.max_hp });
            }
        }
        party::keep_up(state);
        told
    }

    /// Whoever takes part stands on the map, also when the model forgot to put
    /// them there.
    fn show_present(&self, state: &mut GameState, left: &[&str]) {
        let player = state.character.name.clone();
        for name in self.present.iter().map(|n| n.trim()) {
            let person = known_person(state, name).filter(|n| n.alive).map(|n| n.name.clone());
            let missing =
                !state.scene.title.trim().is_empty() && !on_map(state, name) && is_here(state, name);
            let Some(person) = person.filter(|_| missing && !left.iter().any(|l| same_name(l, name))) else {
                continue;
            };
            if let Some(map) = state.map.as_mut() {
                map.approach(&person, &player, &player);
            }
        }
    }

    /// Whoever came along is where the character is now, unless the model
    /// sent them somewhere itself.
    fn bring_along(&self, state: &mut GameState, before: &[Npc]) {
        let title = state.scene.title.trim().to_owned();
        for name in self.present.iter().filter(|_| !title.is_empty()) {
            if !on_map(state, name) {
                continue;
            }
            let old = before.iter().find(|n| same_name(&n.name, name.trim())).map(|n| &n.place);
            let person = state.npcs.iter_mut().find(|n| same_name(&n.name, name.trim()));
            if let Some(person) = person.filter(|n| Some(&n.place) == old) {
                person.place.clone_from(&title);
            }
        }
    }
}
