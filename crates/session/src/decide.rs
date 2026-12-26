//! Collects what the model wants to happen and carries it out afterwards.

use std::collections::HashSet;

use serde::Deserialize;
use serde_json::Value;
use zar_ai::ToolCall;
use zar_rules::{Ability, CheckRequest, Dice, RollMode, Skill, ability_check};

use crate::{
    GameEvent, GameState, PastTurn, records,
    state::{fold, same_name},
    tools::{self, filled, item_kind, parse},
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

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckPlan {
    reason: String,
    ability: Ability,
    skill: Option<Skill>,
    dc: u8,
    mode: RollMode,
    success: String,
    failure: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResolveInput {
    attempt: String,
    uses_items: bool,
    #[serde(default)]
    items: Vec<String>,
    people: Vec<String>,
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
    Past,
}

struct Queued {
    when: When,
    call: ToolCall,
}

pub(crate) struct Decision {
    pub attempt: String,
    pub uses_items: bool,
    pub people: Vec<String>,
    outcome: String,
    check: Option<CheckPlan>,
    effects: Vec<Queued>,
}

pub(crate) enum Step {
    Answer(String),
    Refused(String),
    /// Refused, and the queue was emptied: the decision has to be made anew.
    StartOver(String),
    Done(Decision),
}

pub(crate) struct Deciding<'a> {
    start: &'a GameState,
    history: &'a [PastTurn],
    /// How the game would look after a success and after a failure.
    outcomes: [GameState; 2],
    effects: Vec<Queued>,
    read: HashSet<Need>,
    /// Read in the current reply, so the model has not seen it yet.
    reading: HashSet<Need>,
    /// What to look for when the past was not read.
    attempt: String,
}

impl<'a> Deciding<'a> {
    /// Reads the people the player's text names in advance.
    pub fn new(start: &'a GameState, history: &'a [PastTurn], input: &str) -> Self {
        let text = fold(input);
        let named = |name: &str| !name.trim().is_empty() && text.contains(&fold(name.trim()));
        let people = start.npcs.iter().enumerate().filter(|(_, n)| named(&n.name));
        Self {
            start,
            history,
            outcomes: [start.clone(), start.clone()],
            effects: vec![],
            read: people.map(|(i, _)| Need::Person(i)).collect(),
            reading: HashSet::new(),
            attempt: String::new(),
        }
    }

    pub fn read_in_advance(&self) -> String {
        let people =
            self.start.npcs.iter().enumerate().filter(|(i, _)| self.read.contains(&Need::Person(*i)));
        people.map(|(_, n)| records::person(n)).collect::<Vec<_>>().join("\n")
    }

    /// The model gets to see the answers of its last reply.
    pub fn next_reply(&mut self) {
        self.read.extend(self.reading.drain());
    }

    fn show(&self, need: &Need) -> String {
        let s = self.start;
        match need {
            Need::Bag => records::bag(&s.character),
            Need::Character => records::character(&s.character),
            Need::Map => match &s.map {
                Some(map) => records::map(map, &s.character.name),
                None => "There is no map yet.".to_owned(),
            },
            Need::Person(i) => records::person(&s.npcs[*i]),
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
        Err(format!(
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
        let ReadInput { topic, query } = parse(call.input.clone()?)?;
        let query = query.unwrap_or_default();
        let need = match topic {
            Topic::Bag => Need::Bag,
            Topic::Character => Need::Character,
            Topic::Map => Need::Map,
            Topic::Person => {
                let name = filled(&query, "query")?;
                Need::Person(self.person(&name).ok_or(format!("{name} is not on record"))?)
            }
            Topic::Past => {
                let found = records::past(self.start, self.history, &filled(&query, "query")?);
                self.reading.insert(Need::Past);
                return Ok(found);
            }
        };
        let text = self.show(&need);
        self.reading.insert(need);
        Ok(text)
    }

    fn queue(&mut self, call: &ToolCall) -> Result<String, String> {
        let mut input = call.input.clone()?;
        let when = input.as_object_mut().and_then(|o| o.remove("when")).unwrap_or(Value::Null);
        let when: When =
            serde_json::from_value(when).map_err(|_| "when must be always, success or failure".to_owned())?;
        let call = ToolCall { input: Ok(input), ..call.clone() };
        self.require(self.needs(&call))?;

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
        Ok("Queued. The program carries it out after resolve.".to_owned())
    }

    fn turn(&self) -> u32 {
        self.history.len() as u32 + 1
    }

    fn needs(&self, call: &ToolCall) -> Vec<Need> {
        match call.name.as_str() {
            "give_item" | "give_story_item" | "take_item" => vec![Need::Bag],
            "damage" | "heal" => vec![Need::Character],
            "paint_map" | "place_on_map" | "remove_from_map"
                if !self.effects.iter().any(|e| e.call.name == "draw_map") =>
            {
                vec![Need::Map]
            }
            "upsert_npc" => {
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
                Step::StartOver(format!(
                    "{e}\nNothing is queued any more. Send every effect that should still happen again, then resolve."
                ))
            },
            Step::Done,
        )
    }

    fn decision(&mut self, call: &ToolCall, held: bool) -> Result<Decision, String> {
        let input: ResolveInput = parse(call.input.clone()?)?;
        let uses_items = input.uses_items || !input.items.is_empty();
        let mut needs: Vec<Need> =
            input.people.iter().filter_map(|p| self.person(p)).map(Need::Person).collect();
        if uses_items {
            needs.push(Need::Bag);
        }
        if input.relies_on_past {
            needs.push(Need::Past);
            self.attempt.clone_from(&input.attempt);
        }
        self.require(needs)?;
        // What was read before may be read again next to the decision. Models do
        // that all the time, and the records do not change during a turn.
        if held || !self.reading.is_subset(&self.read) {
            return Err(
                "something else in this reply was refused or read; look at those answers first".to_owned()
            );
        }
        self.check(input, uses_items)
    }

    fn check(&mut self, input: ResolveInput, uses_items: bool) -> Result<Decision, String> {
        let states = || std::iter::once(self.start).chain(&self.outcomes);
        for name in &input.people {
            let known = |s: &GameState| s.npcs.iter().any(|n| same_name(&n.name, name.trim()));
            if !same_name(name.trim(), &self.start.character.name) && !states().any(known) {
                return Err(format!("{name} is not on record; save them with upsert_npc first"));
            }
        }
        for item in &input.items {
            let kind = item_kind(item);
            let held = |s: &GameState| {
                s.character.items.iter().any(|i| Some(i.kind) == kind)
                    || s.character.story_items.iter().any(|i| same_name(&i.name, item.trim()))
            };
            if !states().any(held) {
                return Err(format!(
                    "{item} is not in the bag, so it cannot be used. Leave it out and let the outcome say it is missing"
                ));
            }
        }
        match &input.check {
            Some(plan) => {
                filled(&plan.success, "success")?;
                filled(&plan.failure, "failure")?;
                roll(self.start, plan, &mut Dice::from_seed(0))?;
            }
            None if self.effects.iter().any(|e| e.when != When::Always) => {
                return Err("effects wait for success or failure, but there is no check".to_owned());
            }
            None => drop(filled(&input.outcome, "outcome, when there is no check,")?),
        }
        Ok(Decision {
            attempt: filled(&input.attempt, "attempt")?,
            uses_items,
            people: input.people,
            outcome: input.outcome.trim().to_owned(),
            check: input.check,
            effects: std::mem::take(&mut self.effects),
        })
    }
}

fn roll(state: &GameState, plan: &CheckPlan, dice: &mut Dice) -> Result<(String, GameEvent), String> {
    let CheckPlan { reason, ability, skill, dc, mode, .. } = plan.clone();
    let request = CheckRequest { ability, skill, dc, mode };
    let r = ability_check(&state.character, &request, dice).map_err(|e| e.to_string())?;
    let (word, text) = if r.success { ("SUCCESS", &plan.success) } else { ("FAILURE", &plan.failure) };
    Ok((format!("{word} on the check. {text}"), GameEvent::Check { reason, request, result: r }))
}

impl Decision {
    /// Rolls the dice and changes the state. Returns what the narrator tells.
    pub fn carry_out(
        &self,
        state: &mut GameState,
        dice: &mut Dice,
        turn: u32,
        mut on_event: impl FnMut(GameEvent),
    ) -> Vec<String> {
        let mut told = vec![];
        if !self.outcome.is_empty() {
            told.push(self.outcome.clone());
        }
        let mut skipped = None;
        if let Some(plan) = &self.check {
            match roll(state, plan, dice) {
                Ok((text, event)) => {
                    let success = matches!(&event, GameEvent::Check { result, .. } if result.success);
                    skipped = Some(if success { When::Failure } else { When::Success });
                    told.push(text);
                    on_event(event);
                }
                Err(e) => told.push(format!("The attempt did not happen: {e}.")),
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
                            told.push(format!("The character learns: {text}"));
                        }
                        Some(
                            GameEvent::Damage { .. }
                            | GameEvent::Heal { .. }
                            | GameEvent::ItemGained { .. }
                            | GameEvent::ItemLost { .. },
                        ) => told.push(text),
                        _ => {}
                    }
                    event.into_iter().for_each(&mut on_event);
                }
                Err(e) => told.push(format!("This did not happen after all: {} ({e}).", call.name)),
            }
        }
        told
    }
}
