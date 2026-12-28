use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use zar_ai::ToolCall;
use zar_rules::{
    Character, Class, Dice, Item, ItemIcon, ItemKind, Life, Monster, RuleError, Species, StoryItem, damage,
    heal, rest,
};

use crate::{
    Cell, Fact, FactKind, GameEvent, GameState, Ground, Lang, Map, Npc, Object, Person, Scene, Secret, Spot,
    bonds::{self, Bond, Strength, Tie, Way},
    fight,
    map::{MAX_HEIGHT, MAX_WIDTH},
    party::{self, Companion, Story},
    records::condition,
    state::{fold, same_name},
    words::{self, say},
};

/// How many maps are kept besides the one on the table.
const MAX_PLACES: usize = 40;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Area {
    texture: String,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MapInput {
    name: String,
    width: usize,
    height: usize,
    ground: Ground,
    areas: Vec<Area>,
    player: Spot,
    people: Vec<PlaceInput>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PaintInput {
    areas: Vec<Area>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceInput {
    name: String,
    x: usize,
    y: usize,
}

fn paint(map: &mut Map, areas: &[Area], lang: Lang) -> Result<(), String> {
    for a in areas {
        let ends = (a.x.checked_add(a.width), a.y.checked_add(a.height));
        let (Some(right), Some(bottom)) = ends else {
            return Err(lang.pick("alanlardan biri fazla büyük", "an area is too large").to_owned());
        };
        if a.width == 0 || a.height == 0 || right > map.width || bottom > map.height {
            return Err(say!(
                lang,
                "{}, ({}, {}) noktasında {}x{} boyutuyla {}x{} haritaya sığmıyor",
                "{} at ({}, {}) with size {}x{} does not fit the {}x{} map",
                a.texture,
                a.x,
                a.y,
                a.width,
                a.height,
                map.width,
                map.height
            ));
        }
        let ground = Ground::ALL.iter().find(|g| g.name() == a.texture);
        let object = Object::ALL.iter().find(|o| o.name() == a.texture);
        for spot in (a.y..bottom).flat_map(|y| (a.x..right).map(move |x| Spot { x, y })) {
            let cell = map.cell_mut(spot);
            match (ground, object) {
                (Some(&ground), _) => *cell = Cell { ground, object: None },
                (None, Some(&object)) => cell.object = Some(object),
                (None, None) => {
                    return Err(say!(
                        lang,
                        "{} diye bir doku yok",
                        "there is no texture named {}",
                        a.texture
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Keeps the current map for when the character comes back.
fn put_away(state: &mut GameState) {
    let Some(mut map) = state.map.clone() else { return };
    if map.place.is_empty() {
        map.place.clone_from(&state.scene.title);
    }
    if map.place.trim().is_empty() {
        return;
    }
    state.places.retain(|p| !same_name(&p.place, &map.place));
    state.places.push(map);
    if state.places.len() > MAX_PLACES {
        state.places.remove(0);
    }
}

/// Puts the map of the place the character goes to on the table, if there is
/// one. Returns whether they have been there before.
fn change_place(state: &mut GameState, title: &str, turn: u32) -> bool {
    // A map drawn just before belongs to the place they are going to.
    let ahead = state.map.as_ref().is_some_and(|m| m.drawn == turn);
    if !ahead && state.map.as_ref().is_some_and(|m| same_name(&m.place, title)) {
        return true;
    }
    let Some(at) = state.places.iter().position(|p| same_name(&p.place, title)) else {
        if let Some(map) = state.map.as_mut().filter(|_| ahead) {
            title.clone_into(&mut map.place);
        }
        return false;
    };
    let mut map = state.places.remove(at);
    if !ahead {
        put_away(state);
    }
    map.since = turn;
    let title = fold(title);
    map.people.retain(|p| {
        let place = state.npcs.iter().find(|n| same_name(&n.name, &p.name)).map(|n| fold(n.place.trim()));
        place.is_none_or(|place| !place.is_empty() && (place.contains(&title) || title.contains(&place)))
    });
    state.map = Some(map);
    true
}

fn no_map(lang: Lang) -> String {
    lang.pick("henüz harita yok; `draw_map` çağır", "there is no map yet; call draw_map").to_owned()
}

/// Works on a copy so that a refused change leaves the map as it was.
fn change_map(
    state: &mut GameState,
    change: impl FnOnce(&mut Map) -> Result<(), String>,
) -> Result<(), String> {
    let mut map = state.map.clone().ok_or_else(|| no_map(state.lang))?;
    change(&mut map)?;
    map.check_places(state.lang)?;
    map.look();
    state.map = Some(map);
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DiceInput {
    reason: String,
    count: u32,
    sides: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FoeInput {
    name: String,
    kind: Monster,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FightInput {
    foes: Vec<FoeInput>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RestInput {
    long: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NpcInput {
    name: String,
    place: String,
    attitude: String,
    note: String,
    alive: bool,
    #[serde(default)]
    adult: Option<bool>,
    #[serde(default)]
    tie: Tie,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FeelInput {
    name: String,
    way: Way,
    strength: Strength,
    reason: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RomanceInput {
    name: String,
    begins: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NameInput {
    name: String,
}

/// Everything but the name belongs to somebody the program knows nothing about.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JoinInput {
    name: String,
    #[serde(default)]
    species: String,
    #[serde(default)]
    class: String,
    #[serde(default)]
    past: String,
    #[serde(default)]
    wish: String,
    #[serde(default)]
    secret: String,
    #[serde(default)]
    quest: String,
}

impl JoinInput {
    /// None when something is missing.
    fn companion(&self, manner: &str, lang: Lang) -> Option<Companion> {
        let is = |text: &str, id: String, word: String| {
            same_name(text.trim(), &id) || same_name(text.trim(), &word)
        };
        let species = Species::ALL
            .into_iter()
            .find(|&s| is(&self.species, format!("{s:?}"), words::species(lang, s)))?;
        let class =
            Class::ALL.into_iter().find(|&c| is(&self.class, format!("{c:?}"), words::class(lang, c)))?;
        let all = [&self.past, &self.wish, &self.secret, &self.quest].map(|t| t.trim().to_owned());
        if all.iter().any(String::is_empty) {
            return None;
        }
        let [past, wish, secret, quest] = all;
        let story = Story { parts: [past, wish, secret], quest };
        Some(Companion::new(&self.name, species, class, manner, story))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SceneInput {
    title: String,
    description: String,
    #[serde(default)]
    way: String,
    #[serde(default)]
    with: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SecretInput {
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RevealInput {
    id: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SettleInput {
    id: u32,
    #[serde(default)]
    achieved: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemInput {
    item: String,
    count: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StoryItemInput {
    name: String,
    note: String,
    #[serde(default)]
    icon: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FactInput {
    kind: FactKind,
    text: String,
}

/// Accepts "dungeoneers pack" as well as "dungeoneers_pack", and the Turkish
/// word for it.
pub(crate) fn item_kind(name: &str) -> Option<ItemKind> {
    ItemKind::ALL.into_iter().find(|k| words::means(name, k.name()))
}

/// The name on record of something the model mentions. What the story brought
/// goes first, for it may be called like something the rules know.
pub(crate) fn on_record(c: &Character, name: &str) -> String {
    let story = c.story_items.iter().find(|i| same_name(&i.name, name.trim())).map(|i| i.name.clone());
    story.or_else(|| Some(item_kind(name)?.name().to_owned())).unwrap_or_else(|| name.trim().to_owned())
}

pub(crate) fn parse<T: DeserializeOwned>(input: Value, lang: Lang) -> Result<T, String> {
    serde_json::from_value(input).map_err(|e| say!(lang, "çağrının alanları şemaya uymuyor: `{e}`", "{e}"))
}

pub(crate) fn filled(value: &str, field: &str, lang: Lang) -> Result<String, String> {
    match value.trim() {
        "" => Err(say!(lang, "`{field}` boş olamaz", "{field} must not be empty")),
        text => Ok(text.to_owned()),
    }
}

/// Compares the words and leaves out case and punctuation.
fn same_text(a: &str, b: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        fold(text)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect()
    };
    words(a) == words(b)
}

fn health(c: &Character, lang: Lang) -> String {
    let (name, hp, max, condition) = (&c.name, c.hp, c.max_hp, condition(c, lang));
    say!(lang, "{name} şimdi {hp}/{max} can, {condition}.", "{name} is now at {hp}/{max} HP, {condition}.")
}

/// What one mishap outside a fight may cost at worst: a third of the hit points.
fn worst_mishap(c: &Character) -> u32 {
    (c.max_hp / 3).max(4) as u32
}

fn roll_dice(
    c: &Character,
    input: &DiceInput,
    limit: u32,
    dice: &mut Dice,
    lang: Lang,
) -> Result<Vec<u32>, String> {
    if !(1..=4).contains(&input.count) || ![4, 6, 8, 10, 12].contains(&input.sides) {
        let en = "use 1 to 4 dice with 4, 6, 8, 10 or 12 sides";
        return Err(lang.pick("4, 6, 8, 10 ya da 12 yüzlü 1 ile 4 arası zar kullan", en).to_owned());
    }
    if input.count * input.sides > limit {
        return Err(say!(
            lang,
            "bu karakter için `count` çarpı `sides` en çok {limit} olabilir",
            "count times sides may be at most {limit} for this character"
        ));
    }
    if c.life == Life::Dead {
        return Err(words::rule_error(lang, RuleError::Dead));
    }
    Ok((0..input.count).map(|_| dice.roll(input.sides)).collect())
}

/// Validates and carries out one call. On an error the state is unchanged and
/// the text goes back to the model.
pub(crate) fn apply(
    state: &mut GameState,
    call: &ToolCall,
    dice: &mut Dice,
    turn: u32,
) -> Result<(String, Option<GameEvent>), String> {
    let lang = state.lang;
    let input = call.input.clone()?;
    let already = |id: u32| say!(lang, "Zaten kayıtlı, numarası {id}.", "Already on record with id {id}.");
    match call.name.as_str() {
        "damage" => {
            let input: DiceInput = parse(input, lang)?;
            let limit = worst_mishap(&state.character);
            let rolls = roll_dice(&state.character, &input, limit, dice, lang)?;
            let total = rolls.iter().sum::<u32>() as i32;
            damage(&mut state.character, total).map_err(|e| words::rule_error(lang, e))?;
            let text = say!(lang, "{total} hasar. {}", "{total} damage. {}", health(&state.character, lang));
            Ok((text, Some(GameEvent::Damage { reason: input.reason, rolls, total })))
        }
        "heal" => {
            let input: DiceInput = parse(input, lang)?;
            let limit = 10 * u32::from(state.character.level);
            let rolls = roll_dice(&state.character, &input, limit, dice, lang)?;
            let total = rolls.iter().sum::<u32>() as i32;
            heal(&mut state.character, total).map_err(|e| words::rule_error(lang, e))?;
            let text = say!(
                lang,
                "{total} can geri geldi. {}",
                "{total} healed. {}",
                health(&state.character, lang)
            );
            Ok((text, Some(GameEvent::Heal { reason: input.reason, rolls, total })))
        }
        "start_fight" => {
            let FightInput { foes } = parse(input, lang)?;
            let foes: Vec<(String, Monster)> = foes.into_iter().map(|f| (f.name, f.kind)).collect();
            let foes = fight::start(state, &foes)?;
            Ok((fight::begins(lang, &foes), Some(GameEvent::FightBegins { foes })))
        }
        "rest" => {
            let RestInput { long } = parse(input, lang)?;
            if state.fight.is_some() {
                let en = "nobody rests in a fight";
                return Err(lang.pick("dövüşte dinlenilmez", en).to_owned());
            }
            let healed = rest(&mut state.character, long, dice).map_err(|e| words::rule_error(lang, e))?;
            for p in &mut state.party {
                let _ = rest(&mut p.c, long, dice);
            }
            let time = if long {
                lang.pick("Uzun bir dinlenme", "A long rest")
            } else {
                lang.pick("Kısa bir dinlenme", "A short rest")
            };
            let text = say!(
                lang,
                "{time}: {healed} can geri geldi. {}",
                "{time}: {healed} healed. {}",
                health(&state.character, lang)
            );
            Ok((text, Some(GameEvent::Rested { long, healed })))
        }
        "upsert_npc" => {
            let input: NpcInput = parse(input, lang)?;
            let name = filled(&input.name, "name", lang)?;
            let traveller = party::stranger(state, &name).is_some();
            let known = state.npcs.iter_mut().find(|n| same_name(&n.name, &name));
            let name = match &known {
                Some(old) if !old.alive && input.alive => {
                    return Err(say!(
                        lang,
                        "{} öldü, geri gelemez",
                        "{} is dead and cannot come back",
                        old.name
                    ));
                }
                Some(old) => old.name.clone(),
                None => name,
            };
            let joined = state.party.iter().any(|p| same_name(&p.c.name, &name));
            if joined && !input.alive {
                return Err(say!(
                    lang,
                    "{name} karakterin yoldaşı ve ancak bir dövüşte ölebilir",
                    "{name} is a companion of the character and can only die in a fight"
                ));
            }
            let place = if joined { state.scene.title.clone() } else { input.place };
            // Who somebody is to the character is said once, and a child stays one.
            let mut bond = known.as_ref().map(|n| n.bond.clone()).unwrap_or_else(|| Bond::tied(input.tie));
            let adult = match &known {
                // Travellers the program makes up are all grown.
                None if traveller => Some(true),
                Some(n) if n.adult == Some(false) => Some(false),
                _ => input.adult.or(known.as_ref().and_then(|n| n.adult)),
            };
            bond.romance &= adult == Some(true);
            let npc = Npc {
                name: name.clone(),
                place,
                attitude: input.attitude,
                note: input.note,
                alive: input.alive,
                adult,
                bond,
            };
            match known {
                Some(old) => *old = npc,
                None => state.npcs.push(npc),
            }
            Ok((say!(lang, "Kaydedildi: {name}.", "Saved {name}."), Some(GameEvent::NpcChanged { name })))
        }
        "join_party" => {
            let input: JoinInput = parse(input, lang)?;
            let npc = state.npcs.iter().find(|n| same_name(&n.name, input.name.trim()));
            let made = input.companion(npc.map_or("", |n| &n.attitude), lang);
            let name = party::join(state, &input.name, made, turn)?;
            let text = say!(
                lang,
                "{name} artık karakterin yoldaşı ve onunla geliyor.",
                "{name} is now a companion of the character and comes along."
            );
            Ok((text, Some(GameEvent::Joined { name })))
        }
        "leave_party" => {
            let NameInput { name } = parse(input, lang)?;
            let name = party::leave(state, &name)?;
            let text =
                say!(lang, "{name} karakterin yanından ayrılıyor.", "{name} parts from the character.");
            Ok((text, Some(GameEvent::Left { name })))
        }
        "feel" => {
            let FeelInput { name, way, strength, reason } = parse(input, lang)?;
            let reason = filled(&reason, "reason", lang)?;
            let text = match way {
                Way::Closer => say!(
                    lang,
                    "{name} karaktere yakınlaştı: {reason}",
                    "{name} feels closer to the character: {reason}"
                ),
                Way::Apart => say!(
                    lang,
                    "{name} karakterden uzaklaştı: {reason}",
                    "{name} feels less close to the character: {reason}"
                ),
            };
            Ok((text, Some(bonds::feel(state, &name, way, strength, reason)?)))
        }
        "romance" => {
            let RomanceInput { name, begins } = parse(input, lang)?;
            let event = bonds::romance(state, &name, begins)?;
            let text = if begins {
                say!(lang, "{name} ile karakter artık sevgili.", "{name} and the character are a couple now.")
            } else {
                say!(
                    lang,
                    "{name} ile karakter artık sevgili değil.",
                    "{name} and the character are no longer a couple."
                )
            };
            Ok((text, Some(event)))
        }
        "tell_story" => {
            let NameInput { name } = parse(input, lang)?;
            let event = party::tell(state, &name, turn)?;
            let text = lang.pick("Bunu anlatıyor.", "They tell it.");
            Ok((text.to_owned(), Some(event)))
        }
        "set_scene" => {
            let SceneInput { title, description, way, mut with } = parse(input, lang)?;
            with.extend(state.party.iter().map(|p| p.c.name.clone()));
            let title = filled(&title, "title", lang)?;
            let moved = !same_name(state.scene.title.trim(), &title);
            for name in &with {
                let known = state.npcs.iter_mut().find(|n| n.alive && same_name(&n.name, name.trim()));
                known.into_iter().for_each(|n| n.place.clone_from(&title));
            }
            let back = moved && change_place(state, &title, turn);
            if let Some(map) = state.map.as_mut().filter(|_| back) {
                let player = state.character.name.clone();
                for npc in state.npcs.iter().filter(|n| with.iter().any(|w| same_name(w.trim(), &n.name))) {
                    if npc.alive && !map.people.iter().any(|p| same_name(&p.name, &npc.name)) {
                        map.approach(&npc.name, &player, &player);
                    }
                }
            }
            state.scene = Scene { title: title.clone(), description };
            let way = way.trim().to_owned();
            Ok((
                lang.pick("Sahne kaydedildi.", "Scene saved.").to_owned(),
                moved.then_some(GameEvent::SceneChanged { title, way, back }),
            ))
        }
        "record_secret" => {
            let SecretInput { text } = parse(input, lang)?;
            let text = filled(&text, "text", lang)?;
            if let Some(s) = state.secrets.iter().find(|s| same_text(&s.text, &text)) {
                return Ok((already(s.id), None));
            }
            let id = state.secrets.iter().map(|s| s.id).max().unwrap_or(0) + 1;
            state.secrets.push(Secret { id, text, revealed: false });
            Ok((say!(lang, "Sır kaydedildi, numarası {id}.", "Secret saved with id {id}."), None))
        }
        "reveal_secret" => {
            let RevealInput { id } = parse(input, lang)?;
            let missing = lang.pick("bu numarada bir sır yok", "there is no secret with that id");
            let secret = state.secrets.iter_mut().find(|s| s.id == id).ok_or(missing)?;
            if secret.revealed {
                return Err(lang
                    .pick("bu sır zaten açığa çıktı", "that secret is already revealed")
                    .to_owned());
            }
            secret.revealed = true;
            let event = GameEvent::SecretRevealed { text: secret.text.clone() };
            Ok((
                lang.pick("Oyuncu artık bunu biliyor.", "The player now knows this.").to_owned(),
                Some(event),
            ))
        }
        "give_item" => {
            let ItemInput { item, count } = parse(input, lang)?;
            let kind = item_kind(&item).ok_or(lang.pick(
                "kurallar bu eşyayı tanımıyor; `give_story_item` kullan",
                "the rules do not know that item; use give_story_item",
            ))?;
            let limit = if kind == ItemKind::Gold { 50 * u32::from(state.character.level) } else { 20 };
            if !(1..=limit).contains(&count) {
                return Err(say!(
                    lang,
                    "{} için `count` 1 ile {limit} arasında olmalı",
                    "count must be 1 to {limit} for {}",
                    words::plain(lang, kind.name())
                ));
            }
            let items = &mut state.character.items;
            match items.iter_mut().find(|i| i.kind == kind) {
                Some(pile) => pile.count = pile.count.saturating_add(count),
                None => items.push(Item { kind, count }),
            }
            let word = words::plain(lang, kind.name());
            let text = say!(lang, "Çantaya girdi: {count} {word}.", "Put {count} {word} into the bag.");
            Ok((text, Some(GameEvent::ItemGained { item: kind.name().to_owned(), count })))
        }
        "give_story_item" => {
            let StoryItemInput { name, note, icon } = parse(input, lang)?;
            let name = filled(&name, "name", lang)?;
            if item_kind(&name).is_some() {
                let en = "the rules know that item; use give_item";
                return Err(lang.pick("kurallar bu eşyayı tanıyor; `give_item` kullan", en).to_owned());
            }
            let items = &mut state.character.story_items;
            if items.iter().any(|i| same_name(&i.name, &name)) {
                return Err(say!(lang, "{name} zaten çantada", "{name} is already in the bag"));
            }
            let icon = ItemIcon::ALL.into_iter().find(|i| i.name() == icon.trim()).unwrap_or_default();
            items.push(StoryItem { name: name.clone(), note, icon });
            let text = say!(lang, "Çantaya girdi: {name}.", "Put {name} into the bag.");
            Ok((text, Some(GameEvent::ItemGained { item: name, count: 1 })))
        }
        "take_item" => {
            let ItemInput { item, count } = parse(input, lang)?;
            let c = &mut state.character;
            let missing =
                || say!(lang, "çantada {count} tane {item} yok", "the bag does not hold {count} of {item}");
            if count == 0 {
                return Err(lang.pick("`count` en az 1 olmalı", "count must be at least 1").to_owned());
            }
            let item = on_record(c, &item);
            let story = c.story_items.iter().any(|i| i.name == item);
            let item = if let Some(kind) = item_kind(&item).filter(|_| !story) {
                let pile = c.items.iter_mut().find(|i| i.kind == kind && i.count >= count);
                pile.ok_or_else(missing)?.count -= count;
                c.items.retain(|i| i.count > 0);
                kind.name().to_owned()
            } else {
                let at = c.story_items.iter().position(|i| count == 1 && same_name(&i.name, item.trim()));
                c.story_items.remove(at.ok_or_else(missing)?).name
            };
            c.check_gear();
            let word = words::plain(lang, &item);
            let text = say!(lang, "Çantadan çıktı: {count} {word}.", "Took {count} {word} out of the bag.");
            Ok((text, Some(GameEvent::ItemLost { item, count })))
        }
        "remember" => {
            let FactInput { kind, text } = parse(input, lang)?;
            let text = filled(&text, "text", lang)?;
            if let Some(f) = state.facts.iter().find(|f| f.open && same_text(&f.text, &text)) {
                return Ok((already(f.id), None));
            }
            let id = state.facts.iter().map(|f| f.id).max().unwrap_or(0) + 1;
            state.facts.push(Fact { id, turn, kind, text, open: true });
            Ok((say!(lang, "Kaydedildi, numarası {id}.", "Recorded with id {id}."), None))
        }
        "settle" => {
            let SettleInput { id, achieved } = parse(input, lang)?;
            let fact = state.facts.iter_mut().find(|f| f.id == id && f.open);
            let missing = lang.pick("bu numarada açık bir kayıt yok", "there is no open record with that id");
            let fact = fact.ok_or(missing)?;
            fact.open = false;
            // What begins and ends in the same breath was no task.
            let earned = achieved && fact.turn < turn;
            let event = earned.then(|| GameEvent::Settled { kind: fact.kind, text: fact.text.clone() });
            Ok((lang.pick("Kapandı.", "Settled.").to_owned(), event))
        }
        "draw_map" => {
            let input: MapInput = parse(input, lang)?;
            let name = filled(&input.name, "name", lang)?;
            if state.map.as_ref().is_some_and(|m| m.since == turn && m.drawn != turn) {
                let text = lang.pick(
                    "Bu yerin zaten bir haritası var ve o kalıyor. Değişenler için `paint_map` kullan.",
                    "This place already has its map, which stays. Use paint_map for what changed.",
                );
                return Ok((text.to_owned(), None));
            }
            if !(1..=MAX_WIDTH).contains(&input.width) || !(1..=MAX_HEIGHT).contains(&input.height) {
                return Err(say!(
                    lang,
                    "harita en çok {MAX_WIDTH} kare en, {MAX_HEIGHT} kare boy olabilir",
                    "the map may be at most {MAX_WIDTH} wide and {MAX_HEIGHT} high"
                ));
            }
            let mut map = Map::new(name.clone(), input.width, input.height, input.ground);
            paint(&mut map, &input.areas, lang)?;
            map.player = input.player;
            for p in input.people {
                let person = Person { name: filled(&p.name, "name", lang)?, at: Spot { x: p.x, y: p.y } };
                // Models tend to list the player among the people as well.
                if !same_name(&person.name, &state.character.name) {
                    map.people.push(person);
                }
            }
            map.check_places(lang)?;
            map.look();
            if state.map.as_ref().is_some_and(|m| m.drawn != turn) {
                put_away(state);
            }
            map.place.clone_from(&state.scene.title);
            (map.drawn, map.since) = (turn, turn);
            state.map = Some(map);
            Ok((lang.pick("Harita çizildi.", "Map drawn.").to_owned(), Some(GameEvent::MapDrawn { name })))
        }
        "paint_map" => {
            let PaintInput { areas } = parse(input, lang)?;
            change_map(state, |map| paint(map, &areas, lang))?;
            Ok((lang.pick("Harita değişti.", "Map changed.").to_owned(), None))
        }
        other => Err(say!(lang, "{other} diye bir araç yok", "there is no tool named {other}")),
    }
}
