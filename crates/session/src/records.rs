//! What the model reads when it needs it, as text.

use std::fmt::Write;

use zar_rules::{Ability, Character, Life};

use crate::{GameState, Ground, Map, Npc, PastTurn, state::fold};

const FOUND_TURNS: usize = 3;

pub(crate) fn condition(c: &Character) -> &'static str {
    match c.life {
        Life::Awake => "conscious",
        Life::Dying { .. } => "unconscious and dying",
        Life::Stable => "unconscious but stable",
        Life::Dead => "DEAD",
    }
}

pub(crate) fn character(c: &Character) -> String {
    let m = |a| c.modifier(a);
    let skills: Vec<String> = c.skills.iter().map(|s| format!("{s:?}")).collect();
    format!(
        "{}, level {} {:?} {:?}. HP {}/{}, AC {}, {}. Modifiers: Str {:+}, Dex {:+}, Con {:+}, Int {:+}, Wis {:+}, Cha \
         {:+}. Trained in {}.",
        c.name,
        c.level,
        c.species,
        c.class,
        c.hp,
        c.max_hp,
        c.ac,
        condition(c),
        m(Ability::Str),
        m(Ability::Dex),
        m(Ability::Con),
        m(Ability::Int),
        m(Ability::Wis),
        m(Ability::Cha),
        skills.join(", "),
    )
}

pub(crate) fn bag(c: &Character) -> String {
    let mut lines: Vec<String> = c.items.iter().map(|i| format!("{} x{}", i.kind.name(), i.count)).collect();
    lines.extend(c.story_items.iter().map(|i| match i.note.trim() {
        "" => i.name.clone(),
        note => format!("{} ({note})", i.name),
    }));
    if lines.is_empty() {
        return "The bag is empty.".to_owned();
    }
    let worn: Vec<&str> = c.worn.iter().map(|w| w.item.as_str()).collect();
    let worn = if worn.is_empty() { "nothing".to_owned() } else { worn.join(", ") };
    format!("The bag holds exactly this and nothing else: {}. Worn or in hand: {worn}.", lines.join("; "))
}

pub(crate) fn person(n: &Npc) -> String {
    let dead = if n.alive { "" } else { " (DEAD)" };
    format!("{}{dead}. Place: {}. Attitude: {}. {}", n.name, n.place, n.attitude, n.note)
}

pub(crate) fn map(map: &Map, player: &str) -> String {
    let used: Vec<Ground> =
        Ground::ALL.iter().copied().filter(|g| map.cells.iter().any(|c| c.ground == *g)).collect();
    let letter = |g: Ground| char::from(b'a' + used.iter().position(|u| *u == g).unwrap_or(0) as u8);
    let legend: Vec<String> = used.iter().map(|&g| format!("{} = {}", letter(g), g.name())).collect();
    let mut out = format!(
        "{}, {} wide and {} high. Ground, first line is y = 0; {}",
        map.name,
        map.width,
        map.height,
        legend.join(", ")
    );
    for row in map.cells.chunks(map.width) {
        out.push('\n');
        out.extend(row.iter().map(|c| letter(c.ground)));
    }
    let _ = write!(out, "\n{player} is at ({}, {}).", map.player.x, map.player.y);
    for p in &map.people {
        let _ = write!(out, " {} at ({}, {}).", p.name, p.at.x, p.at.y);
    }
    let objects: Vec<String> = map
        .spots()
        .filter_map(|s| map.cell(s).object.map(|o| format!("{} at ({}, {})", o.name(), s.x, s.y)))
        .collect();
    if !objects.is_empty() {
        let _ = write!(out, "\nObjects: {}.", objects.join(", "));
    }
    out
}

/// Looks for earlier turns and records that share words with the query.
pub(crate) fn past(state: &GameState, history: &[PastTurn], query: &str) -> String {
    // Turkish adds endings to words, so only their beginnings are compared.
    let words: Vec<String> = fold(query)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 2)
        .map(|w| w.chars().take(5).collect())
        .collect();
    let score = |text: &str| {
        let text = fold(text);
        words.iter().filter(|w| text.contains(w.as_str())).count()
    };
    let mut out = vec![];
    for f in state.facts.iter().filter(|f| score(&f.text) > 0) {
        let over = if f.open { "" } else { ", settled" };
        out.push(format!("Record {} from turn {}{over}: {}", f.id, f.turn, f.text));
    }
    let mut found: Vec<(usize, usize)> = history
        .iter()
        .enumerate()
        .map(|(i, t)| (score(&t.player) + score(&t.narration), i))
        .filter(|(score, _)| *score > 0)
        .collect();
    found.sort_unstable_by(|a, b| b.cmp(a));
    for (_, i) in found.into_iter().take(FOUND_TURNS) {
        let t = &history[i];
        out.push(format!("Turn {}. Player: {}\nDM: {}", i + 1, t.player, t.narration));
    }
    if out.is_empty() {
        return "Nothing in the past matches. It did not happen on record, so do not claim that it did."
            .to_owned();
    }
    out.join("\n")
}
