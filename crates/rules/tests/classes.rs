//! What each class and species can do in a fight.
use zar_rules::*;

fn new(species: Species, class: Class) -> Character {
    Character::create("Ada", species, class)
}
fn of(class: Class) -> Character {
    new(Species::Human, class)
}
fn at_level(mut c: Character, level: u8) -> Character {
    while c.level < level {
        let need = progress(&c);
        gain(&mut c, need.need - need.have);
    }
    c
}
fn way(c: &Character, name: &str) -> Attack {
    let names: Vec<_> = c.attacks().iter().map(|a| a.name).collect();
    c.attacks().into_iter().find(|a| a.name == name).unwrap_or_else(|| panic!("{name} in {names:?}"))
}
fn has(c: &Character, name: &str) -> bool {
    c.attacks().iter().any(|a| a.name == name)
}

#[test]
fn there_are_sixteen_classes_and_nine_species() {
    assert_eq!((Class::ALL.len(), Species::ALL.len()), (16, 9));
}

#[test]
fn hit_points_and_armour_follow_the_class() {
    let start = |class| {
        let c = of(class);
        (c.max_hp, c.ac)
    };
    assert_eq!(start(Class::Barbarian), (14, 14), "bare skin: Dexterity and Constitution");
    assert_eq!(start(Class::Bard), (10, 13));
    assert_eq!(start(Class::Druid), (10, 15), "leather and a shield");
    assert_eq!(start(Class::Monk), (9, 15), "bare skin: Dexterity and Wisdom");
    assert_eq!(start(Class::Paladin), (12, 18), "chain mail and a shield");
    assert_eq!(start(Class::Ranger), (12, 15), "studded leather");
    assert_eq!(start(Class::Sorcerer), (8, 12));
    assert_eq!(start(Class::Warlock), (10, 13));
}

#[test]
fn bare_skin_stops_counting_under_armour_and_for_monks_with_a_shield() {
    let give = |class, kind: ItemKind| {
        let mut c = of(class);
        c.items.push(Item { kind, count: 1 });
        put_on(&mut c, kind.name()).unwrap();
        c.ac
    };
    assert_eq!(give(Class::Barbarian, ItemKind::Shield), 16);
    assert_eq!(give(Class::Barbarian, ItemKind::LeatherArmor), 13);
    assert_eq!(give(Class::Monk, ItemKind::Shield), 15, "10 + 3 for Dexterity + 2 for the shield");
}

#[test]
fn magic_runs_on_the_right_ability_and_the_right_number_of_slots() {
    let slots = |class, level| at_level(of(class), level).slots_left();
    for class in [Class::Bard, Class::Druid, Class::Sorcerer, Class::Wizard, Class::Cleric] {
        assert_eq!([1, 2, 3, 4, 5].map(|l| slots(class, l)), [2, 3, 6, 7, 9], "{class:?}");
    }
    for class in [Class::Paladin, Class::Ranger] {
        assert_eq!([1, 2, 3, 4, 5].map(|l| slots(class, l)), [2, 2, 3, 3, 6], "{class:?}");
    }
    assert_eq!([1, 2, 5].map(|l| slots(Class::Warlock, l)), [1, 2, 2]);
    assert_eq!((slots(Class::Barbarian, 5), slots(Class::Monk, 5)), (0, 0));

    let mock = way(&of(Class::Bard), "vicious_mockery");
    assert_eq!((mock.dc, mock.wisdom, mock.dice, mock.mastery), (Some(13), true, (1, 6), Some(Mastery::Sap)));
    let whispers = way(&of(Class::Bard), "dissonant_whispers");
    assert!(whispers.slot && whispers.half && whispers.dice == (3, 6));
    let knife = way(&of(Class::Druid), "ice_knife");
    assert_eq!((knife.bonus, knife.dice, knife.burst, knife.slot), (5, (1, 10), Some(((2, 6), 13)), true));
    assert_eq!(way(&of(Class::Druid), "starry_wisp").dice, (1, 8));
    let orb = way(&of(Class::Sorcerer), "chromatic_orb");
    assert_eq!((orb.bonus, orb.dice, orb.range, orb.slot), (5, (3, 8), Some((18, 18)), true));
    let blast = way(&at_level(of(Class::Warlock), 5), "eldritch_blast");
    assert_eq!((blast.dice, blast.beams), ((1, 10), 2));
}

#[test]
fn weapons_of_the_new_classes_follow_the_rules() {
    let b = of(Class::Barbarian);
    let axe = way(&b, "greataxe");
    assert_eq!((axe.bonus, axe.dice, axe.plus, axe.mastery), (5, (1, 12), 3, Some(Mastery::Cleave)));
    let small = way(&b, "handaxe");
    assert_eq!((small.range, small.mastery, small.light), (Some((4, 12)), Some(Mastery::Vex), true));
    let r = of(Class::Ranger);
    let bow = way(&r, "longbow");
    assert_eq!(
        (bow.bonus, bow.dice, bow.range, bow.mastery),
        (5, (1, 8), Some((30, 120)), Some(Mastery::Slow))
    );
    assert_eq!(way(&r, "scimitar").mastery, Some(Mastery::Nick));
    let mut p = of(Class::Paladin);
    assert_eq!(way(&p, "longsword").dice, (1, 8));
    take_off(&mut p, Slot::OffHand);
    assert_eq!(way(&p, "longsword").dice, (1, 10), "both hands are free");
    let d = way(&of(Class::Druid), "sickle");
    assert_eq!((d.dice, d.mastery), ((1, 4), None), "druids master no weapons");
    let staff = way(&of(Class::Druid), "quarterstaff");
    assert_eq!((staff.dice, staff.bonus, staff.plus), ((1, 8), 5, 3), "shillelagh");
}

#[test]
fn a_monk_fights_with_bare_hands() {
    let m = of(Class::Monk);
    let fists = way(&m, "fists");
    assert_eq!((fists.bonus, fists.dice, fists.plus), (5, (1, 6), 3));
    assert_eq!(way(&m, "spear").plus, 3, "Dexterity moves the spear as well");
    assert!(!has(&m, "flurry"));
    let m = at_level(m, 2);
    assert_eq!((m.focus_left(), way(&m, "flurry").beams, m.speed()), (2, 2, 8));
    let m = at_level(m, 5);
    assert_eq!((way(&m, "fists").dice, m.strikes()), ((1, 8), 2));
}

#[test]
fn trained_fighters_strike_twice_from_level_five() {
    use Class::*;
    let twice = |class| at_level(of(class), 5).strikes() == 2;
    assert!([Fighter, Barbarian, Monk, Paladin, Ranger, Runeblade, Shieldbearer].into_iter().all(twice));
    assert!(
        ![Rogue, Wizard, Cleric, Bard, Druid, Sorcerer, Warlock, Alchemist, Witch].into_iter().any(twice)
    );
}

#[test]
fn healers_heal_and_others_do_not() {
    let mut p = of(Class::Paladin);
    assert_eq!(p.lay_on_hands_left(), 5);
    assert_eq!(lay_on_hands(&mut p, 3), Ok(3));
    assert_eq!(lay_on_hands(&mut p, 9), Ok(2), "only what is left of the pool");
    assert_eq!(lay_on_hands(&mut p, 9), Err(RuleError::NothingLeft));
    for class in Class::ALL {
        use Class::*;
        let d = &mut Dice::from_seed(1);
        let cures = matches!(class, Cleric | Bard | Druid | Paladin | Ranger | Alchemist);
        assert_eq!(cure(&mut of(class), d).is_ok(), cures, "{class:?}");
        let calls = matches!(class, Cleric | Bard | Druid);
        assert_eq!(healing_word(&mut of(class), d).is_ok(), calls, "{class:?}");
    }
    let mut b = of(Class::Bard);
    let (rolls, total) = healing_word(&mut b, &mut Dice::from_seed(1)).unwrap();
    assert_eq!((rolls.len(), total, b.slots_left()), (2, rolls.iter().sum::<u32>() as i32 + 3, 1));
}

#[test]
fn powers_come_back_with_the_right_rest() {
    let rested = |mut c: Character, long| {
        c.spent =
            Spent { rage: 2, slots: 1, focus: 2, inspiration: 2, rush: 2, breath: 2, ..Spent::default() };
        rest(&mut c, long, &mut Dice::from_seed(1)).unwrap();
        c
    };
    let short = |class, level| rested(at_level(of(class), level), false);
    assert_eq!(short(Class::Barbarian, 1).rages_left(), 1);
    assert_eq!(rested(of(Class::Barbarian), true).rages_left(), 2);
    assert_eq!((short(Class::Warlock, 1).slots_left(), short(Class::Bard, 1).slots_left()), (1, 1));
    assert_eq!(short(Class::Monk, 2).focus_left(), 2);
    assert_eq!(
        (short(Class::Bard, 1).inspirations_left(), short(Class::Bard, 5).inspirations_left()),
        (1, 4)
    );
    assert_eq!(rested(new(Species::Orc, Class::Fighter), false).rushes_left(), 2);
    assert_eq!(rested(new(Species::Dragonborn, Class::Fighter), false).breaths_left(), 0);
    assert_eq!(rested(new(Species::Dragonborn, Class::Fighter), true).breaths_left(), 2);
}

#[test]
fn species_bring_their_own_powers() {
    let c = new(Species::Dragonborn, Class::Fighter);
    let breath = way(&c, "breath");
    assert_eq!((breath.dc, breath.dice, breath.half, breath.cone), (Some(12), (1, 10), true, true));
    let mut empty = c;
    empty.spent.breath = 2;
    assert!(!has(&empty, "breath"));
    assert_eq!(new(Species::Goliath, Class::Fighter).speed(), 7);
    assert_eq!(new(Species::Goliath, Class::Fighter).endurances_left(), 2);
    assert_eq!(new(Species::Orc, Class::Fighter).rushes_left(), 2);
    let t = way(&new(Species::Tiefling, Class::Warlock), "fire_bolt");
    assert_eq!((t.bonus, t.dice), (5, (1, 10)));
    let wizard = new(Species::Tiefling, Class::Wizard);
    assert_eq!(wizard.attacks().iter().filter(|a| a.name == "fire_bolt").count(), 1);
}

#[test]
fn a_halfling_rolls_a_one_again_when_attacking() {
    let ones = |species| {
        let sword = way(&new(species, Class::Fighter), "greatsword");
        let roll = |seed| roll_attack(&sword, 10, RollMode::Normal, &mut Dice::from_seed(seed)).kept;
        (0..2000).filter(|&seed| roll(seed) == 1).count()
    };
    assert!(ones(Species::Halfling) * 5 < ones(Species::Elf));
}

#[test]
fn a_dodged_spell_may_still_hurt_by_half() {
    let whispers = way(&of(Class::Bard), "dissonant_whispers");
    let mock = way(&of(Class::Bard), "vicious_mockery");
    let s = roll_spell(&whispers, 100, &mut Dice::from_seed(3));
    assert_eq!((s.hit, s.total), (false, s.damage.iter().sum::<u32>() as i32 / 2));
    assert_eq!(roll_spell(&mock, 100, &mut Dice::from_seed(3)).total, 0);
}

#[test]
fn a_sorcerous_burst_bursts_on_an_eight() {
    let burst = way(&of(Class::Sorcerer), "sorcerous_burst");
    assert_eq!(burst.explodes, 3);
    let hits: Vec<Strike> = (0..500)
        .map(|seed| roll_attack(&burst, 1, RollMode::Normal, &mut Dice::from_seed(seed)))
        .filter(|s| s.hit && !s.crit)
        .collect();
    assert!(hits.iter().all(|s| (s.damage.len() > 1) == (s.damage[0] == 8) && s.damage.len() <= 4));
    assert!(hits.iter().any(|s| s.damage.len() > 1));
}

#[test]
fn inspiration_can_turn_a_miss_into_a_hit() {
    let sword = way(&of(Class::Fighter), "greatsword");
    let miss = Strike { kept: 9, modifier: 5, sum: 14, against: 15, rolls: vec![9], ..Strike::default() };
    let better = inspired(&sword, miss.clone(), 6, &mut Dice::from_seed(1));
    assert!(better.hit && better.sum > 14 && better.total > 0);
    let one = Strike { kept: 1, ..miss };
    assert!(!inspired(&sword, one, 6, &mut Dice::from_seed(1)).hit, "a one never hits");
}

#[test]
fn a_party_meets_more_foes() {
    use Monster::*;
    assert_eq!(foes_allowed(1, 1), (2, 50));
    assert_eq!(foes_allowed(1, 3), (4, 150));
    assert!(fair(1, 3, &[Goblin, Goblin, Goblin]) && !fair(1, 1, &[Goblin, Goblin]));
    assert!(foes_allowed(5, 4).0 <= 7);
    assert_eq!((foes_allowed(1, 4), foes_allowed(1, 5)), ((5, 250), (6, 375)));
}

#[test]
fn monsters_have_a_will_of_their_own() {
    assert_eq!(
        (Monster::Mastiff.wisdom(), Monster::AnimatedArmor.wisdom(), Monster::Kobold.wisdom()),
        (3, -4, -2)
    );
}
