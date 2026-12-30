//! A fight is played by the program alone.
use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::{Value, json};
use zar_ai::*;
use zar_rules::{Character, Class, Dice, Life, Species};
use zar_session::*;

struct Dm {
    script: Mutex<Vec<Vec<(&'static str, Value)>>>,
    seen: Mutex<Vec<Request>>,
}
#[async_trait]
impl Model for Dm {
    async fn reply(&self, r: &Request, _: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError> {
        self.seen.lock().unwrap().push(r.clone());
        let mut script = self.script.lock().unwrap();
        let calls = if script.is_empty() { vec![] } else { script.remove(0) };
        let done = calls.is_empty();
        let tool_calls = calls
            .into_iter()
            .enumerate()
            .map(|(i, (n, v))| ToolCall { id: format!("c{i}"), name: n.into(), input: Ok(v) })
            .collect();
        let text = if done { "Tamam.".into() } else { String::new() };
        let stop = if done { Stop::End } else { Stop::ToolUse };
        Ok(Reply { message: AssistantMessage { text, tool_calls, raw: json!([]) }, stop, usage: None })
    }
}
fn resolve() -> (&'static str, Value) {
    let v = json!({"attempt":"x","uses_items":false,"relies_on_past":false,"present":[],"items":[],"people":[],"outcome":"x"});
    ("resolve", v)
}
async fn turn(
    s: &GameState,
    calls: Vec<(&'static str, Value)>,
) -> (Result<TurnOutcome, TurnError>, Vec<Request>) {
    let mut calls: Vec<_> = calls
        .into_iter()
        .map(|(n, mut v)| {
            v["when"] = "always".into();
            (n, v)
        })
        .collect();
    calls.push(resolve());
    let m = Dm { script: Mutex::new(vec![calls]), seen: Mutex::default() };
    let o = run_turn(s, &[], "Saldırıyorum", 1, &m, &|_| {}).await;
    (o, m.seen.into_inner().unwrap())
}
fn yard() -> (&'static str, Value) {
    (
        "draw_map",
        json!({"name":"Avlu","width":14,"height":10,"ground":"grass","areas":[],"player":{"x":2,"y":5},"people":[]}),
    )
}
fn foes(list: &[(&str, &str)]) -> (&'static str, Value) {
    let list: Vec<_> = list.iter().map(|(n, k)| json!({"name":n,"kind":k})).collect();
    ("start_fight", json!({"foes": list}))
}
async fn against(class: Class, list: &[(&str, &str)]) -> GameState {
    let s = GameState::new(Lang::Tr, "", Character::create("Ada", Species::Human, class));
    let (o, _) = turn(&s, vec![yard(), foes(list)]).await;
    o.unwrap().state
}
fn act(s: &mut GameState, action: FightAction, seed: u64) -> Result<Vec<FightEvent>, FightError> {
    fight_act(s, &action, &mut Dice::from_seed(seed))
}
fn view(s: &GameState) -> FightView {
    s.player_view().fight.expect("a fight")
}
/// Plays like a sensible beginner until it is over.
fn play_out(s: &mut GameState, seed: u64) -> Outcome {
    let mut dice = Dice::from_seed(seed);
    fight_act(s, &FightAction::Begin, &mut dice).unwrap();
    for _ in 0..200 {
        let v = view(s);
        if let Some(result) = v.result {
            return result;
        }
        let c = &s.character;
        let low = c.hp * 2 < c.max_hp;
        let score = |a: &Choice, t: &Target| {
            let dice: u32 = a.dice.iter().map(|(n, of)| n * (of + 1)).sum();
            t.chance as i32 * (dice as i32 + 2 * a.plus)
        };
        let best = v
            .attacks
            .iter()
            .flat_map(|a| a.targets.iter().map(move |t| (score(a, t), a, t)))
            .max_by_key(|x| x.0);
        let action = if low && v.others.contains(&"second_wind") {
            FightAction::SecondWind
        } else if low && v.aid.iter().any(|a| a.what == "lay_on_hands") {
            FightAction::LayOnHands { target: None }
        } else if low && v.aid.iter().any(|a| a.what == "cure") {
            FightAction::Cure { target: None }
        } else if v.others.contains(&"smite") {
            FightAction::Smite
        } else if v.others.contains(&"rage") {
            FightAction::Rage
        } else if v.others.contains(&"brace") && v.foes.iter().any(|f| f.away == Some(1)) {
            FightAction::Brace
        } else if v.others.contains(&"rune_edge") {
            FightAction::RuneEdge
        } else if v.others.contains(&"sacred_weapon") {
            FightAction::SacredWeapon
        } else if v.others.contains(&"evil_eye") {
            let near = v.foes.iter().filter(|f| f.fate == Fate::Standing).min_by_key(|f| f.away).unwrap();
            FightAction::EvilEye { target: near.name.clone() }
        } else if v.action && v.others.contains(&"sorcery") {
            FightAction::Sorcery
        } else if v.others.contains(&"mark") {
            let near = v.foes.iter().filter(|f| f.fate == Fate::Standing).min_by_key(|f| f.away).unwrap();
            FightAction::Mark { target: near.name.clone() }
        } else if let Some((_, a, t)) = best {
            FightAction::Attack { with: a.with.clone(), target: t.name.clone() }
        } else if v.others.contains(&"approach") {
            let near = v.foes.iter().filter(|f| f.fate == Fate::Standing).min_by_key(|f| f.away).unwrap();
            FightAction::Approach { target: near.name.clone() }
        } else {
            FightAction::End
        };
        if fight_act(s, &action, &mut dice).is_err() {
            fight_act(s, &FightAction::End, &mut dice).unwrap();
        }
    }
    panic!("the fight does not end: {:?}", view(s));
}

#[tokio::test]
async fn the_model_starts_a_fight_and_the_program_places_everyone() {
    let s = against(Class::Fighter, &[("Haydut", "bandit"), ("Haydut", "bandit")]).await;
    let v = view(&s);
    assert_eq!(v.foes.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Haydut 1", "Haydut 2"]);
    assert_eq!((v.round, v.result, v.attacks.len(), v.others.len()), (0, None, 0, 0));
    assert!(v.foes.iter().all(|f| (3..=5).contains(&f.away.unwrap())), "{:?}", v.foes);
    let people = s.player_view().map.unwrap().people;
    assert!(people.iter().all(|p| p.foe.is_some()));
}

#[tokio::test]
async fn too_strong_foes_and_fights_without_a_map_are_refused() {
    let s = GameState::new(Lang::Tr, "", Character::starter("Ada"));
    for calls in
        [vec![yard(), foes(&[("Dev", "ogre")])], vec![foes(&[("Kurt", "wolf")])], vec![yard(), foes(&[])]]
    {
        let (_, seen) = turn(&s, calls).await;
        let Some(Item::ToolResults(r)) = seen[1].items.last() else { panic!() };
        assert!(r.iter().any(|r| r.is_error));
    }
}

#[tokio::test]
async fn the_story_waits_until_the_fight_is_over() {
    let mut s = against(Class::Fighter, &[("Kurt", "wolf")]).await;
    assert_eq!(turn(&s, vec![]).await.0, Err(TurnError::Fighting));
    play_out(&mut s, 3);
    assert!(s.character.life != Life::Dead);
    let (o, seen) = turn(&s, vec![]).await;
    let after = o.unwrap().state;
    assert!(after.fight.is_none());
    let Item::User(text) = &seen[0].items[0] else { panic!() };
    assert!(text.contains("Dövüş az önce bitti") && text.contains("Kurt (kurt)"), "{text}");
}

#[tokio::test]
async fn nothing_happens_before_the_dice_are_rolled() {
    let mut s = against(Class::Fighter, &[("Kurt", "wolf")]).await;
    let hit = FightAction::Attack { with: "greatsword".into(), target: "Kurt".into() };
    assert_eq!(act(&mut s, hit, 1), Err(FightError::NotNow));
    let events = act(&mut s, FightAction::Begin, 1).unwrap();
    assert!(matches!(&events[0], FightEvent::Initiative { order } if order.len() == 2));
    assert_eq!(act(&mut s, FightAction::Begin, 1), Err(FightError::NotNow));
    let mut calm = GameState::new(Lang::Tr, "", Character::starter("Ada"));
    assert_eq!(act(&mut calm, FightAction::End, 1), Err(FightError::NoFight));
}

#[tokio::test]
async fn an_attack_walks_up_and_uses_the_action() {
    let mut s = against(Class::Fighter, &[("Zombi", "zombie")]).await;
    act(&mut s, FightAction::Begin, 1).unwrap();
    let before = view(&s);
    let sword = before.attacks.iter().find(|a| a.with == "greatsword").unwrap();
    assert_eq!((sword.dice.clone(), sword.plus), (vec![(2, 6)], 3));
    assert_eq!(sword.targets[0].chance, 90, "18 of 20 beat AC 8 with +5");
    let events =
        act(&mut s, FightAction::Attack { with: "greatsword".into(), target: "zombi".into() }, 2).unwrap();
    let blow = events.iter().find(|e| matches!(e, FightEvent::Attack { name, .. } if name == "Ada"));
    assert!(blow.is_some(), "{events:?}");
    assert!(!sword.targets[0].walks || matches!(events[0], FightEvent::Moved { .. }));
}

#[tokio::test]
async fn unknown_targets_and_weapons_change_nothing() {
    let mut s = against(Class::Rogue, &[("Kurt", "wolf")]).await;
    act(&mut s, FightAction::Begin, 1).unwrap();
    let before = s.clone();
    for (with, target) in [("greatsword", "Kurt"), ("shortsword", "Ayı"), ("", "")] {
        let a = FightAction::Attack { with: with.into(), target: target.into() };
        assert_eq!(act(&mut s, a, 1), Err(FightError::NotNow));
    }
    for a in [FightAction::Surge, FightAction::Cure { target: None }, FightAction::SecondWind] {
        assert_eq!(act(&mut s, a, 1), Err(FightError::NotNow));
    }
    assert_eq!(s, before);
}

#[tokio::test]
async fn arrows_are_used_up_and_half_are_found_again() {
    let mut s = against(Class::Rogue, &[("Zombi", "zombie")]).await;
    act(&mut s, FightAction::Begin, 1).unwrap();
    let arrows = |s: &GameState| s.character.items.iter().find(|i| i.kind.name() == "arrows").unwrap().count;
    act(&mut s, FightAction::Attack { with: "shortbow".into(), target: "Zombi".into() }, 1).unwrap();
    assert_eq!(arrows(&s), 19);
    assert!(s.character.worn.iter().any(|w| w.item == "shortbow"));
}

#[tokio::test]
async fn whoever_wins_gains_experience_and_named_dead_stay_dead() {
    let mut s = against(Class::Fighter, &[("Haydut", "bandit")]).await;
    s.npcs.push(Npc {
        name: "Haydut".into(),
        place: "Avlu".into(),
        attitude: "".into(),
        note: "".into(),
        alive: true,
        adult: None,
        bond: Bond::default(),
    });
    let seed = (0..).find(|&seed| {
        let mut t = s.clone();
        play_out(&mut t, seed) == Outcome::Won && view(&t).foes[0].fate == Fate::Down
    });
    play_out(&mut s, seed.unwrap());
    assert_eq!(s.character.xp, 25);
    assert!(!s.npcs[0].alive);
    let v = view(&s);
    assert!(v.attacks.is_empty() && v.others.is_empty() && v.reach.is_empty());
    assert!(v.foes[0].fell.is_some());
}

/// Every class should win most fights they are allowed to get into, but not
/// without a scratch.
#[tokio::test]
async fn fights_are_dangerous_but_fair() {
    let crowd: [&[(&str, &str)]; 4] =
        [&[("A", "wolf")], &[("A", "goblin")], &[("A", "bandit"), ("B", "bandit")], &[("A", "skeleton")]];
    for class in Class::ALL {
        for list in crowd {
            let start = against(class, list).await;
            let (mut won, mut dead, mut lost_hp) = (0, 0, 0);
            for seed in 0..200 {
                let mut s = start.clone();
                won += u32::from(play_out(&mut s, seed) == Outcome::Won);
                dead += u32::from(s.character.life == Life::Dead);
                lost_hp += s.character.max_hp - s.character.hp;
            }
            println!(
                "{class:?} {list:?}: won {}%, killed {}%, hp lost {:.1}",
                won / 2,
                dead / 2,
                f64::from(lost_hp) / 200.0
            );
            assert!(dead < 10, "{class:?} {list:?}");
            if list.len() == 1 {
                assert!(won >= 100, "{class:?} {list:?} {won}");
            }
        }
    }
}

/// Begins a fight in which the hero acts, whatever the dice say.
async fn begun(species: Species, class: Class, list: &[(&str, &str)]) -> GameState {
    let mut s = GameState::new(Lang::Tr, "", Character::create("Ada", species, class));
    s = turn(&s, vec![yard(), foes(list)]).await.0.unwrap().state;
    act(&mut s, FightAction::Begin, 1).unwrap();
    (s.character.hp, s.character.life) = (s.character.max_hp, Life::Awake);
    s
}
fn others(s: &GameState) -> Vec<&'static str> {
    view(s).others
}
fn hit(s: &mut GameState, with: &str, target: &str, seed: u64) -> Vec<FightEvent> {
    act(s, FightAction::Attack { with: with.into(), target: target.into() }, seed).unwrap()
}

#[tokio::test]
async fn a_raging_barbarian_hits_harder_and_is_hurt_less() {
    let mut s = begun(Species::Human, Class::Barbarian, &[("Zombi", "zombie")]).await;
    let axe = |s: &GameState| view(s).attacks.iter().find(|a| a.with == "greataxe").unwrap().plus;
    let before = axe(&s);
    act(&mut s, FightAction::Rage, 1).unwrap();
    assert_eq!(axe(&s), before + 2);
    assert!(view(&s).team[0].states.contains(&"raging") && !others(&s).contains(&"rage"));
    let mut softened = false;
    for seed in 0..60 {
        let events = act(&mut s, FightAction::End, seed).unwrap();
        softened |= events.iter().any(|e| matches!(e, FightEvent::Softened { what, .. } if what == "rage"));
        s.character.hp = s.character.max_hp;
    }
    assert!(softened);
}

#[tokio::test]
async fn a_paladin_smites_only_after_a_hit() {
    let start = begun(Species::Human, Class::Paladin, &[("Zombi", "zombie")]).await;
    assert_eq!(act(&mut start.clone(), FightAction::Smite, 1), Err(FightError::NotNow));
    let mut smitten = false;
    for seed in 0..60 {
        let mut s = start.clone();
        hit(&mut s, "longsword", "Zombi", seed);
        if others(&s).contains(&"smite") {
            let events = act(&mut s, FightAction::Smite, seed).unwrap();
            let blow = |e: &FightEvent| matches!(e, FightEvent::Attack { with, strike, .. } if with == "smite" && strike.damage.len() >= 3);
            assert!(events.iter().any(blow), "undead take a die more: {events:?}");
            smitten = true;
        }
    }
    assert!(smitten);
}

#[tokio::test]
async fn a_mark_adds_to_every_hit_and_costs_nothing_to_move() {
    for class in [Class::Ranger, Class::Warlock] {
        let mut s = begun(Species::Human, class, &[("Zombi", "zombie")]).await;
        act(&mut s, FightAction::Mark { target: "Zombi".into() }, 1).unwrap();
        assert!(view(&s).foes[0].marked && !others(&s).contains(&"mark"));
        let with = view(&s)
            .attacks
            .iter()
            .find(|a| a.with == "longbow" || a.with == "eldritch_blast")
            .unwrap()
            .with
            .clone();
        let strikes: Vec<usize> = (0..40)
            .flat_map(|seed| hit(&mut s.clone(), &with, "Zombi", seed))
            .filter_map(|e| match e {
                FightEvent::Attack { name, strike, .. } if name == "Ada" && strike.hit && !strike.crit => {
                    Some(strike.damage.len())
                }
                _ => None,
            })
            .collect();
        assert!(!strikes.is_empty() && strikes.iter().all(|&n| n == 2), "{class:?} {strikes:?}");
    }
}

#[tokio::test]
async fn an_orc_does_not_stay_down_the_first_time() {
    let mut s = begun(Species::Orc, Class::Wizard, &[("Kurt", "wolf")]).await;
    let mut events = vec![];
    for seed in 0..200 {
        if view(&s).result.is_some() {
            break;
        }
        events.extend(act(&mut s, FightAction::End, seed).unwrap());
    }
    let at = |f: &dyn Fn(&FightEvent) -> bool| events.iter().position(f);
    let stood = at(&|e| matches!(e, FightEvent::Did { what, .. } if what == "relentless")).unwrap();
    let fell = at(&|e| matches!(e, FightEvent::Down { name } if name == "Ada")).unwrap();
    assert!(stood < fell);
}

#[tokio::test]
async fn dragon_fire_burns_once_and_hurts_even_those_who_dodge() {
    let mut s = begun(Species::Dragonborn, Class::Fighter, &[("Zombi", "zombie")]).await;
    let mut tries = 0;
    while !view(&s).attacks.iter().any(|a| a.with == "breath") {
        act(&mut s, FightAction::End, tries).unwrap();
        s.character.hp = s.character.max_hp;
        tries += 1;
        assert!(tries < 20);
    }
    let events = hit(&mut s, "breath", "Zombi", 1);
    assert!(events.iter().any(
        |e| matches!(e, FightEvent::Attack { with, strike, .. } if with == "breath" && strike.total > 0)
    ));
    assert_eq!(s.character.breaths_left(), 1);
}

#[tokio::test]
async fn a_monk_strikes_again_with_bare_hands() {
    let mut s = begun(Species::Human, Class::Monk, &[("Zombi", "zombie")]).await;
    let first = view(&s).attacks.iter().find(|a| a.with == "spear").is_some();
    assert!(first);
    hit(&mut s, "spear", "Zombi", 1);
    if view(&s).foes[0].fate == Fate::Standing && !view(&s).action {
        let fists = view(&s).attacks.into_iter().find(|a| a.with == "fists").unwrap();
        assert!(fists.off_hand && fists.plus == 3);
    }
}

// --- the paths of level three, and our own classes ---

/// Like `begun`, but with somebody of a level, and full of life.
async fn at_level(class: Class, level: u8, list: &[(&str, &str)]) -> GameState {
    let mut s = GameState::new(Lang::Tr, "", Character::at_level("Ada", Species::Human, class, level));
    s = turn(&s, vec![yard(), foes(list)]).await.0.unwrap().state;
    act(&mut s, FightAction::Begin, 1).unwrap();
    (s.character.hp, s.character.life) = (s.character.max_hp, Life::Awake);
    s
}
/// The blows of the hero among the events.
fn blows(events: &[FightEvent]) -> Vec<(String, String, zar_rules::Strike)> {
    let blow = |e: &FightEvent| match e {
        FightEvent::Attack { name, target, with, strike, .. } if name == "Ada" => {
            Some((with.clone(), target.clone(), strike.clone()))
        }
        _ => None,
    };
    events.iter().filter_map(blow).collect()
}
fn did(events: &[FightEvent], deed: &str) -> bool {
    events.iter().any(|e| matches!(e, FightEvent::Did { what, .. } if what == deed))
}
fn states(s: &GameState) -> Vec<&'static str> {
    view(s).team[0].states.clone()
}
fn choice(s: &GameState, with: &str) -> Choice {
    let v = view(s);
    v.attacks.iter().find(|a| a.with == with).unwrap_or_else(|| panic!("{with}: {v:?}")).clone()
}
/// Puts everybody where a test wants them, by way of the save file.
fn place(s: &mut GameState, hero: (usize, usize), others: &[(&str, (usize, usize))]) {
    let mut map = serde_json::to_value(s.map.as_ref().unwrap()).unwrap();
    map["player"] = json!({"x": hero.0, "y": hero.1});
    for p in map["people"].as_array_mut().unwrap() {
        if let Some((_, at)) = others.iter().find(|o| p["name"] == o.0) {
            (p["x"], p["y"]) = (at.0.into(), at.1.into());
        }
    }
    s.map = Some(serde_json::from_value(map).unwrap());
}
/// Walks up to the foe, however many turns it takes.
fn beside(s: &mut GameState, target: &str) {
    for seed in 0..20 {
        if view(s).foes[0].away == Some(1) && view(s).action {
            return;
        }
        if act(s, FightAction::Approach { target: target.into() }, seed).is_err() || !view(s).action {
            let _ = act(s, FightAction::End, seed);
        }
        (s.character.hp, s.character.life) = (s.character.max_hp, Life::Awake);
    }
    panic!("never got there");
}

#[tokio::test]
async fn a_rogue_who_stands_still_can_aim() {
    let young = at_level(Class::Rogue, 2, &[("Zombi", "zombie")]).await;
    assert!(!others(&young).contains(&"aim"));
    let mut s = at_level(Class::Rogue, 3, &[("Zombi", "zombie")]).await;
    let before = choice(&s, "shortbow").targets[0].chance;
    act(&mut s, FightAction::Aim, 1).unwrap();
    assert_eq!(view(&s).moves, 0);
    assert!(choice(&s, "shortbow").targets[0].chance > before);
    let shot = blows(&hit(&mut s, "shortbow", "Zombi", 1));
    assert_eq!(shot[0].2.rolls.len(), 2, "advantage");
}

#[tokio::test]
async fn a_berserker_in_a_frenzy_hits_much_harder_once() {
    let mut s = at_level(Class::Barbarian, 5, &[("Dev", "ogre")]).await;
    beside(&mut s, "Dev");
    if others(&s).contains(&"rage") {
        act(&mut s, FightAction::Rage, 1).unwrap();
    }
    act(&mut s, FightAction::Reckless, 1).unwrap();
    let dice: Vec<usize> = (0..60)
        .flat_map(|seed| {
            let mut t = s.clone();
            let mut all = blows(&hit(&mut t, "greataxe", "Dev", seed));
            if view(&t).attacks.iter().any(|a| a.with == "greataxe") {
                all.extend(blows(&hit(&mut t, "greataxe", "Dev", seed + 100)));
            }
            let hits: Vec<_> = all.into_iter().filter(|b| b.2.hit).map(|b| b.2).collect();
            let plain = |s: &zar_rules::Strike| if s.crit { 2 } else { 1 };
            assert!(hits.iter().skip(1).all(|s| s.damage.len() == plain(s)));
            hits.first().filter(|s| !s.crit).map(|s| s.damage.len())
        })
        .collect();
    assert!(!dice.is_empty() && dice.iter().all(|&n| n == 3), "{dice:?}");
}

#[tokio::test]
async fn a_hunter_goes_for_the_wounded() {
    let mut s = at_level(Class::Ranger, 3, &[("Zombi", "zombie")]).await;
    let dice = |s: &GameState| -> Vec<usize> {
        let all = (0..40).flat_map(|seed| blows(&hit(&mut s.clone(), "longbow", "Zombi", seed)));
        all.filter(|b| b.2.hit && !b.2.crit).map(|b| b.2.damage.len()).collect()
    };
    assert!(dice(&s).iter().all(|&n| n == 1));
    s.fight.as_mut().unwrap().foes[0].hp -= 1;
    assert!(dice(&s).iter().all(|&n| n == 2));
}

#[tokio::test]
async fn an_open_hand_throws_foes_off_balance() {
    let mut s = at_level(Class::Monk, 3, &[("Zombi", "zombie")]).await;
    beside(&mut s, "Zombi");
    let tries = (0..40).filter(|&seed| did(&hit(&mut s.clone(), "flurry", "Zombi", seed), "toppled"));
    assert!(tries.count() > 5);
}

#[tokio::test]
async fn a_devoted_paladin_blesses_the_blade() {
    let mut s = at_level(Class::Paladin, 3, &[("Zırh", "animated_armor")]).await;
    let before = choice(&s, "javelin").targets[0].chance;
    act(&mut s, FightAction::SacredWeapon, 1).unwrap();
    assert!(view(&s).action, "it is part of the attack");
    assert_eq!(choice(&s, "javelin").targets[0].chance, before + 10, "+2 for Charisma");
    assert!(states(&s).contains(&"blessed") && !others(&s).contains(&"sacred_weapon"));
    assert_eq!(s.character.channels_left(), 1);
}

#[tokio::test]
async fn a_fiend_rewards_every_fall() {
    let mut s = at_level(Class::Warlock, 3, &[("Fare", "giant_rat"), ("Dev", "zombie")]).await;
    s.fight.as_mut().unwrap().foes[0].hp = 1;
    let done = (0..60).find_map(|seed| {
        let mut t = s.clone();
        let events = hit(&mut t, "eldritch_blast", "Fare", seed);
        did(&events, "blessing").then_some((t, events))
    });
    let (_, events) = done.expect("a hit");
    let at = |f: &dyn Fn(&FightEvent) -> bool| events.iter().position(f).unwrap();
    let down = at(&|e| matches!(e, FightEvent::Down { name } if name == "Fare"));
    assert!(down < at(&|e| matches!(e, FightEvent::Did { what, .. } if what == "blessing")));
}

#[tokio::test]
async fn cutting_words_turn_a_hit_into_a_miss() {
    let start = at_level(Class::Bard, 3, &[("Haydut", "bandit")]).await;
    let (mut saved, mut spent) = (0, 0);
    for seed in 0..200 {
        let mut s = start.clone();
        s.character.spent.inspiration = 0;
        let events = act(&mut s, FightAction::End, seed).unwrap();
        if did(&events, "cutting") {
            spent += 1;
            assert_eq!(s.character.spent.inspiration, 1);
            let missed = |e: &FightEvent| matches!(e, FightEvent::Attack { target, strike, .. } if target == "Ada" && !strike.hit && strike.total == 0 && strike.damage.is_empty());
            saved += u32::from(events.iter().any(missed));
        }
    }
    assert!(spent > 0 && saved > 0 && saved <= spent, "{saved} of {spent}");
}

#[tokio::test]
async fn the_land_burns_foes_and_heals_a_friend() {
    let mut s = at_level(Class::Druid, 3, &[("A", "zombie"), ("B", "zombie")]).await;
    place(&mut s, (2, 5), &[("A", (6, 5)), ("B", (7, 5))]);
    s.character.hp = 5;
    let events = hit(&mut s, "lands_aid", "A", 1);
    let struck: Vec<_> = blows(&events).into_iter().map(|b| b.1).collect();
    assert_eq!(struck, ["A", "B"]);
    assert!(
        events.iter().any(
            |e| matches!(e, FightEvent::Healed { name, with, .. } if name == "Ada" && with == "lands_aid")
        )
    );
    assert_eq!((s.character.channels_left(), s.character.spent.slots), (1, 0));
}

#[tokio::test]
async fn fire_catches_all_who_stand_together_but_never_a_friend() {
    let mut s = at_level(Class::Alchemist, 1, &[("A", "bandit"), ("B", "bandit")]).await;
    place(&mut s, (2, 5), &[("A", (6, 5)), ("B", (7, 5))]);
    let struck: Vec<_> = blows(&hit(&mut s.clone(), "fire_flask", "A", 1)).into_iter().map(|b| b.1).collect();
    assert_eq!(struck, ["A", "B"]);
    place(&mut s, (5, 5), &[]);
    let targets = choice(&s, "fire_flask").targets;
    assert_eq!(targets.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["B"], "A stands too close");
}

#[tokio::test]
async fn a_witch_drinks_life_and_casts_the_evil_eye() {
    let mut s = at_level(Class::Witch, 1, &[("Zombi", "zombie")]).await;
    act(&mut s, FightAction::EvilEye { target: "Zombi".into() }, 1).unwrap();
    let foe = view(&s).foes[0].clone();
    assert!(foe.open && foe.shaken && !others(&s).contains(&"evil_eye"));
    assert_eq!(s.character.eyes_left(), 2);
    s.character.hp = 1;
    let events = hit(&mut s, "life_drain", "Zombi", 1);
    let dealt = blows(&events)[0].2.total;
    let healed = events.iter().find_map(|e| match e {
        FightEvent::Healed { name, with, total, .. } if name == "Ada" && with == "life_drain" => Some(*total),
        _ => None,
    });
    assert_eq!(healed, Some(dealt.min(15) / 2));
}

#[tokio::test]
async fn an_old_evil_eye_falls_on_two() {
    for (level, eyed) in [(2, 1), (3, 2)] {
        let mut s = at_level(Class::Witch, level, &[("A", "zombie"), ("B", "zombie")]).await;
        place(&mut s, (2, 5), &[("A", (6, 5)), ("B", (8, 5))]);
        act(&mut s, FightAction::EvilEye { target: "A".into() }, 1).unwrap();
        assert_eq!(view(&s).foes.iter().filter(|f| f.shaken).count(), eyed);
    }
}

#[tokio::test]
async fn runes_light_the_blade_or_guard_the_skin() {
    let mut s = at_level(Class::Runeblade, 1, &[("Zombi", "zombie")]).await;
    beside(&mut s, "Zombi");
    let mut lit = s.clone();
    act(&mut lit, FightAction::RuneEdge, 1).unwrap();
    assert!(states(&lit).contains(&"runed") && !others(&lit).contains(&"rune_edge"));
    assert_eq!(choice(&lit, "longsword").dice, [(1, 10), (1, 4)]);
    assert_eq!(lit.character.runes_left(), 1);
    act(&mut s, FightAction::RuneWard, 1).unwrap();
    assert!(view(&s).team[0].spare >= 3 && s.character.runes_left() == 1);
}

#[tokio::test]
async fn an_echoing_rune_shakes_the_foe() {
    let mut s = at_level(Class::Runeblade, 3, &[("Dev", "animated_armor")]).await;
    beside(&mut s, "Dev");
    if others(&s).contains(&"rune_edge") {
        act(&mut s, FightAction::RuneEdge, 1).unwrap();
    }
    let shaken = (0..40).any(|seed| {
        let mut t = s.clone();
        // The turn goes on, because there is still a bonus action or a way to go.
        let landed = blows(&hit(&mut t, "longsword", "Dev", seed)).iter().any(|b| b.2.hit);
        landed && (view(&t).foes[0].shaken || view(&t).round > view(&s).round)
    });
    assert!(shaken);
}

#[tokio::test]
async fn a_shieldbearer_braces_and_bashes() {
    let mut s = at_level(Class::Shieldbearer, 1, &[("Zombi", "zombie")]).await;
    beside(&mut s, "Zombi");
    let bash = choice(&s, "shield_bash");
    assert!(bash.off_hand);
    let falls = (0..40).filter(|&seed| did(&hit(&mut s.clone(), "shield_bash", "Zombi", seed), "toppled"));
    assert!(falls.count() > 5);
    act(&mut s, FightAction::Brace, 1).unwrap();
    assert_eq!(view(&s).team[0].spare, 5, "level, proficiency and Constitution");
}

/// The strongest fights a hero of level three may get into alone.
#[tokio::test]
async fn paths_keep_fights_fair() {
    for class in Class::ALL {
        for list in [&[("A", "ghoul")][..], &[("A", "wolf"), ("B", "wolf"), ("C", "wolf")][..]] {
            let start = at_level(class, 3, list).await;
            // A fight that has not begun.
            let mut fresh = start.clone();
            fresh.fight = None;
            fresh.character.spent = Default::default();
            let fresh = turn(&fresh, vec![yard(), foes(list)]).await.0.unwrap().state;
            let (mut won, mut dead) = (0, 0);
            for seed in 0..100 {
                let mut s = fresh.clone();
                won += u32::from(play_out(&mut s, seed) == Outcome::Won);
                dead += u32::from(s.character.life == Life::Dead);
            }
            println!("{class:?} {list:?}: won {won}%, killed {dead}%");
            assert!(dead < 10, "{class:?} {list:?} {won} {dead}");
        }
    }
}
