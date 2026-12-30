//! What each class becomes at level 3, and the classes that are our own.
use zar_rules::*;

fn of(class: Class, level: u8) -> Character {
    Character::at_level("Ada", Species::Human, class, level)
}
fn way(c: &Character, name: &str) -> Attack {
    c.attacks().into_iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no {name}"))
}

#[test]
fn everybody_finds_their_path_at_level_three() {
    for class in Class::ALL {
        assert!(!of(class, 2).on_path(class) && of(class, 3).on_path(class), "{class:?}");
    }
    assert!(!of(Class::Fighter, 3).on_path(Class::Rogue));
}

#[test]
fn a_champion_scores_a_critical_hit_on_nineteen() {
    let crits = |level| {
        let sword = way(&of(Class::Fighter, level), "greatsword");
        let strikes = (0..4000).map(|s| roll_attack(&sword, 10, RollMode::Normal, &mut Dice::from_seed(s)));
        let mut kept: Vec<u32> = strikes.filter(|s| s.crit).map(|s| s.kept).collect();
        kept.sort_unstable();
        kept.dedup();
        kept
    };
    assert_eq!((crits(2), crits(3)), (vec![20], vec![19, 20]));
    // Only a twenty hits whatever the armour.
    let sword = way(&of(Class::Fighter, 3), "greatsword");
    let all = (0..2000).map(|s| roll_attack(&sword, 30, RollMode::Normal, &mut Dice::from_seed(s)));
    assert!(all.filter(|s| s.hit).all(|s| s.kept == 20));
}

#[test]
fn an_evokers_cantrip_hurts_even_when_it_misses() {
    let miss = |level| {
        let bolt = way(&of(Class::Wizard, level), "fire_bolt");
        let mut all = (0..500).map(|s| roll_attack(&bolt, 25, RollMode::Normal, &mut Dice::from_seed(s)));
        all.find(|s| !s.hit && s.damage != [1]).unwrap()
    };
    assert_eq!(miss(2).total, 0);
    let s = miss(3);
    assert_eq!(s.total, s.damage.iter().sum::<u32>() as i32 / 2);
    assert!(s.total > 0);
}

#[test]
fn a_life_cleric_heals_more() {
    let heals = |level| {
        let mut c = of(Class::Cleric, level);
        let (rolls, total) = healing_word(&mut c, &mut Dice::from_seed(1)).unwrap();
        total - rolls.iter().sum::<u32>() as i32 - c.modifier(Ability::Wis)
    };
    assert_eq!((heals(2), heals(3)), (0, 3));
}

#[test]
fn dragon_blood_makes_tougher() {
    let (before, after) = (of(Class::Sorcerer, 2), of(Class::Sorcerer, 3));
    assert_eq!((before.ac, after.ac), (12, 15), "10 + Dexterity + Charisma");
    assert_eq!(after.max_hp - before.max_hp, 4 + 2 + 3);
    let later = of(Class::Sorcerer, 5);
    assert_eq!(later.max_hp, 6 + 2 + 4 * (4 + 2) + 5);
}

#[test]
fn powers_of_the_paths_come_with_level_three() {
    let has = |class, level, name: &str| of(class, level).attacks().iter().any(|a| a.name == name);
    assert!(!has(Class::Druid, 2, "lands_aid") && has(Class::Druid, 3, "lands_aid"));
    let aid = way(&of(Class::Druid, 3), "lands_aid");
    assert_eq!((aid.dice, aid.area, aid.half, aid.body, aid.mends), ((2, 6), 2, true, true, true));
    assert_eq!([2, 3].map(|l| way(&of(Class::Monk, l), "flurry").topples), [None, Some(12)]);
    assert_eq!([2, 3].map(|l| of(Class::Paladin, l).channels_left()), [0, 2]);
    assert_eq!([2, 3].map(|l| of(Class::Druid, l).channels_left()), [0, 2]);
    let mut c = of(Class::Paladin, 3);
    c.spent.channel = 2;
    rest(&mut c, false, &mut Dice::from_seed(1)).unwrap();
    assert_eq!(c.channels_left(), 1, "a short rest brings one back");
}

#[test]
fn our_own_classes_start_whole() {
    let start = |class| {
        let c = of(class, 1);
        (c.max_hp, c.ac)
    };
    assert_eq!(start(Class::Alchemist), (10, 13));
    assert_eq!(start(Class::Runeblade), (12, 14));
    assert_eq!(start(Class::Witch), (10, 12));
    assert_eq!(start(Class::Shieldbearer), (12, 18));
    let slots = |class| of(class, 3).slots_left();
    assert_eq!([Class::Alchemist, Class::Witch].map(slots), [6, 6]);
    assert_eq!([Class::Runeblade, Class::Shieldbearer].map(slots), [0, 0]);
    assert_eq!([Class::Runeblade, Class::Shieldbearer].map(|c| of(c, 5).strikes()), [2, 2]);
}

#[test]
fn an_alchemist_throws_flasks_and_mends() {
    let a = of(Class::Alchemist, 1);
    let acid = way(&a, "acid_flask");
    assert_eq!((acid.dc, acid.dice, acid.slot), (Some(13), (1, 8), false));
    let fire = way(&a, "fire_flask");
    assert_eq!((fire.dc, fire.dice, fire.area, fire.half, fire.slot), (Some(13), (3, 8), 1, true, true));
    assert_eq!((fire.plus, way(&of(Class::Alchemist, 3), "fire_flask").plus), (0, 3));
    assert!(a.cures() && !a.has_healing_word());
}

#[test]
fn a_witch_withers_and_drains() {
    let w = of(Class::Witch, 1);
    let wither = way(&w, "wither");
    assert_eq!((wither.dc, wither.dice, wither.body), (Some(13), (1, 10), true));
    let drain = way(&w, "life_drain");
    assert_eq!((drain.dice, drain.half, drain.drains, drain.slot), ((3, 6), true, true, true));
    assert_eq!((w.eyes_left(), of(Class::Rogue, 1).eyes_left()), (3, 0));
}

#[test]
fn runes_and_bracing_come_back_after_an_hour() {
    let mut r = of(Class::Runeblade, 1);
    assert_eq!((r.runes_left(), of(Class::Runeblade, 5).runes_left()), (2, 3));
    r.spent.rune = 2;
    rest(&mut r, false, &mut Dice::from_seed(1)).unwrap();
    assert_eq!(r.runes_left(), 2);
    let mut s = of(Class::Shieldbearer, 1);
    assert_eq!(s.braces_left(), 2);
    s.spent.brace = 2;
    rest(&mut s, false, &mut Dice::from_seed(1)).unwrap();
    assert_eq!(s.braces_left(), 2);
}

#[test]
fn a_shield_strikes_only_while_it_is_held() {
    let mut s = of(Class::Shieldbearer, 1);
    let bash = way(&s, "shield_bash");
    assert_eq!((bash.bonus, bash.dice, bash.plus, bash.topples), (5, (1, 4), 3, Some(13)));
    assert_eq!(bash.mastery, None);
    assert_eq!(way(&of(Class::Shieldbearer, 3), "shield_bash").mastery, Some(Mastery::Sap));
    take_off(&mut s, Slot::OffHand);
    assert!(!s.attacks().iter().any(|a| a.name == "shield_bash"));
}
