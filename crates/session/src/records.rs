//! What the model reads when it needs it, as text.

use std::fmt::Write;

use zar_rules::{Ability, Character, Life};

use crate::{
    GameState, Ground, Lang, Map, Npc, PastTurn, Spot,
    state::fold,
    words::{self, say},
};

const FOUND_TURNS: usize = 3;

pub(crate) fn condition(c: &Character, lang: Lang) -> &'static str {
    match c.life {
        Life::Awake => lang.pick("bilinci açık", "conscious"),
        Life::Dying { .. } => lang.pick("baygın ve ölüyor", "unconscious and dying"),
        Life::Stable => lang.pick("baygın ama ölmüyor", "unconscious but stable"),
        Life::Dead => lang.pick("ÖLÜ", "DEAD"),
    }
}

pub(crate) fn character(c: &Character, lang: Lang) -> String {
    let m = |a| c.modifier(a);
    let mut class = words::class(lang, c.class);
    if c.on_path(c.class) {
        class = format!("{class} ({})", words::path(lang, c.class));
    }
    let skills: Vec<String> = c.skills.iter().map(|&s| words::skill(lang, s)).collect();
    say!(
        lang,
        "{}, {}. seviye {} {}. Can {}/{}, zırh sınıfı {}, {}. Değiştiriciler: Güç {:+}, Çeviklik {:+}, Dayanıklılık \
         {:+}, Zekâ {:+}, Bilgelik {:+}, Karizma {:+}. Eğitimli olduğu beceriler: {}.",
        "{}, level {} {} {}. HP {}/{}, AC {}, {}. Modifiers: Str {:+}, Dex {:+}, Con {:+}, Int {:+}, Wis {:+}, Cha \
         {:+}. Trained in {}.",
        c.name,
        c.level,
        words::species(lang, c.species),
        class,
        c.hp,
        c.max_hp,
        c.ac,
        condition(c, lang),
        m(Ability::Str),
        m(Ability::Dex),
        m(Ability::Con),
        m(Ability::Int),
        m(Ability::Wis),
        m(Ability::Cha),
        skills.join(", "),
    )
}

/// The DM gets the names the tools want as well.
pub(crate) fn bag(c: &Character, lang: Lang, for_dm: bool) -> String {
    let call =
        |name: &str| if for_dm { words::coded(lang, name) } else { words::plain(lang, name).to_owned() };
    let mut lines: Vec<String> =
        c.items.iter().map(|i| format!("{} x{}", call(i.kind.name()), i.count)).collect();
    lines.extend(c.story_items.iter().map(|i| match i.note.trim() {
        "" => i.name.clone(),
        note => format!("{} ({note})", i.name),
    }));
    if lines.is_empty() {
        return lang.pick("Çanta boş.", "The bag is empty.").to_owned();
    }
    let worn: Vec<&str> = c.worn.iter().map(|w| words::plain(lang, &w.item)).collect();
    let worn =
        if worn.is_empty() { lang.pick("hiçbir şey", "nothing").to_owned() } else { worn.join(", ") };
    say!(
        lang,
        "Çantada tam olarak şunlar var, başka hiçbir şey yok: {}. Üstünde ya da elinde: {worn}.",
        "The bag holds exactly this and nothing else: {}. Worn or in hand: {worn}.",
        lines.join("; ")
    )
}

pub(crate) fn person(n: &Npc, lang: Lang) -> String {
    let dead = if n.alive { "" } else { lang.pick(" (ÖLÜ)", " (DEAD)") };
    say!(
        lang,
        "{}{dead}. Yeri: {}. Tavrı: {}. {}{}",
        "{}{dead}. Place: {}. Attitude: {}. {}{}",
        n.name,
        n.place,
        n.attitude,
        n.note,
        if n.alive { n.bond.describe(lang) } else { String::new() }
    )
}

pub(crate) fn map(map: &Map, player: &str, lang: Lang) -> String {
    let used: Vec<Ground> =
        Ground::ALL.iter().copied().filter(|g| map.cells.iter().any(|c| c.ground == *g)).collect();
    let letter = |g: Ground| char::from(b'a' + used.iter().position(|u| *u == g).unwrap_or(0) as u8);
    let legend: Vec<String> = used.iter().map(|&g| format!("{} = {}", letter(g), g.name())).collect();
    let mut out = say!(
        lang,
        "{}, eni {}, boyu {}. Zemin, ilk satır y = 0; {}",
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
    let at = |name: &str, s: Spot| say!(lang, "{name}: ({}, {})", "{name} at ({}, {})", s.x, s.y);
    let Spot { x, y } = map.player;
    out.push_str(&say!(lang, "\n{player}: ({x}, {y}).", "\n{player} is at ({x}, {y})."));
    for p in &map.people {
        let _ = write!(out, " {}.", at(&p.name, p.at));
    }
    let objects: Vec<String> =
        map.spots().filter_map(|s| map.cell(s).object.map(|o| at(o.name(), s))).collect();
    if !objects.is_empty() {
        out.push_str(&say!(lang, "\nNesneler: {}.", "\nObjects: {}.", objects.join(", ")));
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
    let lang = state.lang;
    let mut out = vec![];
    for f in state.facts.iter().filter(|f| score(&f.text) > 0) {
        let over = if f.open { "" } else { lang.pick(", kapandı", ", settled") };
        let (id, turn, text) = (f.id, f.turn, &f.text);
        out.push(say!(
            lang,
            "Kayıt {id}, {turn}. tur{over}: {text}",
            "Record {id} from turn {turn}{over}: {text}"
        ));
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
        out.push(say!(
            lang,
            "{}. tur. Oyuncu: {}\nAnlatıcı: {}",
            "Turn {}. Player: {}\nDM: {}",
            i + 1,
            t.player,
            t.narration
        ));
    }
    if out.is_empty() {
        return lang
            .pick(
                "Geçmişte buna uyan bir şey yok. Kayıtlara göre yaşanmadı, o yüzden yaşandığını söyleme.",
                "Nothing in the past matches. It did not happen on record, so do not claim that it did.",
            )
            .to_owned();
    }
    out.join("\n")
}
