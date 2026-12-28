//! The two requests of a turn. What stays the same comes first, so that
//! providers can reuse their work on it.

use std::fmt::Write;

use zar_ai::{Item, Request};
use zar_rules::{Gender, Life, Names};

use crate::{
    Fallen, GameEvent, GameState, Lang, Object, PastTurn, Scene,
    decide::Decision,
    party, records, specs,
    state::same_name,
    text_en, text_tr,
    words::{self, say},
};

/// Turns before a summary that are still sent word for word.
const OVERLAP: usize = 2;
/// How many tiles away something counts as near.
const NEAR: usize = 3;

/// The part that changes only when a chapter ends.
fn frame(out: &mut String, state: &GameState) {
    let (c, lang) = (&state.character, state.lang);
    let (species, class) = (words::species(lang, c.species), words::class(lang, c.class));
    out.push_str(lang.pick("\n\n# Oyuncunun karakteri\n", "\n\n# The player's character\n"));
    let _ = write!(out, "{}, {species} {class}", c.name);
    out.push_str(match c.about.gender {
        Gender::Woman => lang.pick(", kadın", ", a woman"),
        Gender::Man => lang.pick(", erkek", ", a man"),
        Gender::Nonbinary => lang.pick(", ne kadın ne erkek", ", neither a man nor a woman"),
        Gender::Open => "",
    });
    if let Some(age) = c.about.age {
        out.push_str(&say!(lang, ", {age} yaşında", ", {age} years old"));
    }
    let traits = words::traits(lang, c.species);
    if !traits.is_empty() {
        out.push_str(&say!(lang, "\nDoğuştan: {traits}", "\nBy birth: {traits}"));
    }
    let cantrips = words::cantrips(lang, c.class).join(", ");
    if !cantrips.is_empty() {
        out.push_str(&say!(
            lang,
            "\nBüyü: {cantrips}. Bu küçük büyüleri istediği kadar yapar, biri karşı koymadıkça yoklama gerekmez. \
             Henüz başka büyü bilmez",
            "\nMagic: {cantrips}. These small spells work as often as they like, without a check unless somebody \
             resists. They know no other spells yet"
        ));
    }
    let personality = lang.pick("Kişiliği", "Personality");
    let past = lang.pick("Geçmişi", "Past");
    for (title, text) in [(personality, &c.about.personality), (past, &c.about.past)] {
        if !text.trim().is_empty() {
            let _ = write!(out, "\n{title}: {}", text.trim());
        }
    }
    if !state.fallen.is_empty() {
        out.push_str(lang.pick(
            "\n\n# Oyuncunun eski karakterleri\nBunlar öldü. Eski turlarda \"sen\" onlardır, şimdiki karakter değil: \
             yaptıkları, sözleri, geçmişleri ve kişisel bağları onlarda kalır.",
            "\n\n# Characters the player had before\nThey are dead. In the old turns \"you\" is them, not the character of \
             today: their deeds, words, past and personal ties stay theirs.",
        ));
        for f in &state.fallen {
            let Fallen { name, kind, last_turn } = f;
            out.push_str(&say!(
                lang,
                "\n- {name}, {kind}: {last_turn}. tura kadar",
                "\n- {name}, {kind}: until turn {last_turn}"
            ));
        }
    }
    if !state.premise.trim().is_empty() {
        out.push_str(lang.pick("\n\n# Oyuncunun istediği dünya\n", "\n\n# The world the player asked for\n"));
        out.push_str(state.premise.trim());
    }
    if !state.chapters.is_empty() {
        out.push_str(lang.pick(
            "\n\n# Önceki bölümler, kısaca. İkisi ayrışırsa kayıtlar doğrudur",
            "\n\n# Earlier chapters, in short. Records win where the two differ",
        ));
        for c in &state.chapters {
            out.push_str(&say!(lang, "\n- {}. tura kadar: {}", "\n- Until turn {}: {}", c.last_turn, c.text));
        }
    }
}

fn transcript(lang: Lang, turns: &[PastTurn], first: usize) -> String {
    let mut out = String::new();
    for (i, t) in turns.iter().enumerate() {
        out.push_str(&say!(
            lang,
            "\n\n[{}. tur]\nOyuncu: {}\nAnlatıcı: {}",
            "\n\n[Turn {}]\nPlayer: {}\nDM: {}",
            first + i,
            t.player,
            t.narration
        ));
    }
    out
}

/// How many of the first turns are no longer sent.
pub(crate) fn out_of_sight(state: &GameState) -> usize {
    (state.summarized as usize).saturating_sub(OVERLAP)
}

fn story(state: &GameState, history: &[PastTurn]) -> String {
    let from = out_of_sight(state).min(history.len());
    if from == history.len() {
        let first = "# The story so far\nThis is the first turn.";
        return state.lang.pick("# Şimdiye kadarki hikâye\nBu ilk tur.", first).to_owned();
    }
    let title = state.lang.pick("# Şimdiye kadarki hikâye", "# The story so far");
    format!("{title}{}", transcript(state.lang, &history[from..], from + 1))
}

/// Where things stand. The narrator gets only what the player can see.
fn now(state: &GameState, turn: usize, for_dm: bool) -> String {
    let (c, lang) = (&state.character, state.lang);
    let mut out = lang.pick("\n\n# Şu an", "\n\n# Now").to_owned();
    if c.life != Life::Awake {
        out.push_str(&say!(lang, "\n{}: {}.", "\n{} is {}.", c.name, records::condition(c, lang)));
    }
    if !state.scene.title.is_empty() {
        let Scene { title, description } = &state.scene;
        out.push_str(&say!(lang, "\nYer: {title}. {description}", "\nPlace: {title}. {description}"));
    }
    let view = state.player_view();
    if let (Some(map), Some(seen)) = (&state.map, &view.map) {
        let away = |x: usize, y: usize| x.abs_diff(seen.player.x).max(y.abs_diff(seen.player.y));
        let tiles = |name: &str, x, y| say!(lang, "{name} ({} kare)", "{name} ({} tiles)", away(x, y));
        let near: Vec<String> = map
            .spots()
            .filter(|s| away(s.x, s.y) <= NEAR)
            .filter_map(|s| {
                let object = seen.cells[s.y * seen.width + s.x]?.object?.name();
                let object =
                    if for_dm { words::coded(lang, object) } else { words::plain(lang, object).to_owned() };
                Some(tiles(&object, s.x, s.y))
            })
            .chain(seen.people.iter().map(|p| tiles(&p.name, p.x, p.y)))
            .collect();
        if !near.is_empty() {
            out.push_str(&say!(lang, "\nGörünürde: {}.", "\nIn view: {}.", near.join(", ")));
        }
        if for_dm {
            let mut places: Vec<&str> = state.places.iter().map(|p| p.place.as_str()).collect();
            if !map.place.is_empty() {
                places.retain(|p| !same_name(p, &map.place));
                places.push(&map.place);
            }
            if !places.is_empty() {
                let places = places.join(", ");
                out.push_str(&say!(
                    lang,
                    "\nHaritası olan yerler: {places}.",
                    "\nPlaces that have a map: {places}."
                ));
            }
            let mut on_map: Vec<&str> = map.people.iter().map(|p| p.name.as_str()).collect();
            for object in map.spots().filter_map(|s| map.cell(s).object).map(Object::name) {
                if !on_map.contains(&object) {
                    on_map.push(object);
                }
            }
            if !on_map.is_empty() {
                out.push_str(&say!(lang, "\nHaritada: {}.", "\nOn the map: {}.", on_map.join(", ")));
            }
        }
    }
    if for_dm && !state.npcs.is_empty() {
        let names: Vec<String> = state
            .npcs
            .iter()
            .map(|n| if n.alive { n.name.clone() } else { say!(lang, "{} (ÖLÜ)", "{} (DEAD)", n.name) })
            .collect();
        out.push_str(&say!(lang, "\nKayıtlı kişiler: {}.", "\nPeople on record: {}.", names.join(", ")));
    }
    out.push_str(&party::told(state, turn as u32, for_dm));
    let open: Vec<_> = state.facts.iter().filter(|f| f.open).collect();
    if !open.is_empty() {
        out.push_str(lang.pick("\n\n# Açık kayıtlar", "\n\n# Open records"));
        for f in open {
            let (id, turn, kind, text) = (f.id, f.turn, words::fact(lang, f.kind), &f.text);
            out.push_str(&say!(
                lang,
                "\n- {id} [{turn}. tur, {kind}] {text}",
                "\n- {id} [turn {turn}, {kind}] {text}"
            ));
        }
    }
    let known: Vec<_> = state.secrets.iter().filter(|s| s.revealed).collect();
    if !known.is_empty() {
        out.push_str(lang.pick("\n\n# Oyuncunun öğrendikleri", "\n\n# What the player has learned"));
        known.iter().for_each(|s| _ = write!(out, "\n- {}", s.text));
    }
    out
}

/// Asks for a short version of the turns, the first of which has this number.
pub(crate) fn summarize(state: &GameState, turns: &[PastTurn], first: usize) -> Request {
    let lang = state.lang;
    let mut system = lang.pick(text_tr::SUMMARIZE, text_en::SUMMARIZE).to_owned();
    frame(&mut system, state);
    let title = lang.pick("# Özetlenecek turlar", "# The turns to sum up");
    let text = format!("{title}{}", transcript(lang, turns, first));
    Request { system, tools: vec![], items: vec![Item::User(text)], think: false }
}

/// Asks what the player's text means and what follows. `read` was looked up
/// in advance.
pub(crate) fn decide(
    state: &GameState,
    history: &[PastTurn],
    input: &str,
    note: Option<&str>,
    read: &str,
    names: &Names,
) -> Request {
    let lang = state.lang;
    let mut system = lang.pick(text_tr::DECIDE, text_en::DECIDE).to_owned();
    frame(&mut system, state);
    let mut text = story(state, history);
    text.push_str(&now(state, history.len() + 1, true));
    text.push_str(&party::offer(state, input));
    let hidden: Vec<_> = state.secrets.iter().filter(|s| !s.revealed).collect();
    if !hidden.is_empty() {
        text.push_str(lang.pick(
            "\n\n# YALNIZ SANA: oyuncu bunları bilmiyor",
            "\n\n# DM ONLY: the player does not know these",
        ));
        hidden.iter().for_each(|h| _ = write!(text, "\n- {}: {}", h.id, h.text));
    }
    if !read.is_empty() {
        text.push_str(&say!(lang, "\n\n# Senin için okundu\n{read}", "\n\n# Already read for you\n{read}"));
    }
    text.push_str(&say!(
        lang,
        "\n\n# Yeni kişiler ve yerler için isimler\nKadın: {}. Erkek: {}. Yer: {}.",
        "\n\n# Names for new people and places\nWomen: {}. Men: {}. Places: {}.",
        names.women.join(", "),
        names.men.join(", "),
        names.places.join(", ")
    ));
    if let Some(note) = note {
        text.push_str(&say!(
            lang,
            "\n\n# Bu turun başında\n{note}",
            "\n\n# At the start of this turn\n{note}"
        ));
    }
    text.push_str(&say!(lang, "\n\n# Oyuncu yazıyor\n{input}", "\n\n# The player writes\n{input}"));
    Request { system, tools: specs::all(lang), items: vec![Item::User(text)], think: true }
}

/// Asks for the text the player reads, after everything has happened.
pub(crate) fn narrate(
    state: &GameState,
    history: &[PastTurn],
    input: &str,
    note: Option<&str>,
    decision: Option<&Decision>,
    results: &[String],
    events: &[GameEvent],
) -> Request {
    let lang = state.lang;
    let mut system = lang.pick(text_tr::NARRATE, text_en::NARRATE).to_owned();
    if events.iter().any(|e| matches!(e, GameEvent::SceneChanged { .. })) {
        system.push_str(lang.pick(text_tr::NEW_PLACE, text_en::NEW_PLACE));
    }
    if events.iter().any(GameEvent::is_blow) {
        system.push_str(lang.pick(text_tr::BLOW, text_en::BLOW));
    }
    system.push_str(lang.pick("\n\nTürkçe yaz.", "\n\nWrite in English."));
    frame(&mut system, state);
    let mut text = story(state, history);
    text.push_str(&now(state, history.len() + 1, false));
    if let Some(d) = decision {
        let people = state.npcs.iter().filter(|n| d.people.iter().any(|p| same_name(p, &n.name)));
        let mut involved: Vec<String> = people.map(|n| records::person(n, lang)).collect();
        if d.shows_bag {
            involved.push(records::bag(&state.character, lang, false));
        }
        if !involved.is_empty() {
            text.push_str(lang.pick("\n\n# Kimler ve neler var\n", "\n\n# Who and what is involved\n"));
            text.push_str(&involved.join("\n"));
        }
    }
    text.push_str(&say!(
        lang,
        "\n\n# Oyuncunun yazdığı\n{input}\n\n# Ne oldu",
        "\n\n# The player wrote\n{input}\n\n# What happened"
    ));
    if let Some(d) = decision {
        text.push_str(&say!(lang, "\nKarakterin denediği: {}", "\nThe character tries: {}", d.attempt));
    }
    for line in note.into_iter().chain(results.iter().map(String::as_str)) {
        let _ = write!(text, "\n{line}");
    }
    // What stands last is kept best, above all by small models.
    text.push_str(lang.pick(
        "\n\n# Şimdi anlat\n\"Ne oldu\" altındaki bilgilerin hepsi metinde geçsin; birinin söylediğini ya da istediğini \
         onun ağzından söylet. Konuşan herkes kendi paragrafında, adı ve iki noktayla başlar.",
        "\n\n# Tell it now\nEvery fact under \"What happened\" is in your text; what somebody says or wants comes from \
         their own mouth. Whoever speaks has a paragraph of their own that starts with their name and a colon.",
    ));
    Request { system, tools: vec![], items: vec![Item::User(text)], think: false }
}
