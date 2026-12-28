use zar_rules::*;

fn hero(class: Class) -> Character {
    Character::create("Ada", Species::Human, class)
}
/// Dice whose first d20 shows this.
fn first(roll: u32) -> Dice {
    Dice::from_seed((0..).find(|s| Dice::from_seed(*s).roll(20) == roll).unwrap())
}
fn weapon(c: &Character, name: &str) -> Attack {
    c.attacks().into_iter().find(|a| a.name == name).unwrap_or_else(|| panic!("{name}"))
}

#[test]
fn weapons_follow_the_rules() {
    let fighter = hero(Class::Fighter);
    let sword = weapon(&fighter, "greatsword");
    assert_eq!((sword.bonus, sword.dice, sword.plus, sword.range), (5, (2, 6), 3, None));
    let javelin = weapon(&fighter, "javelin");
    assert_eq!((javelin.dice, javelin.range), ((1, 6), Some((6, 24))));
    let rogue = hero(Class::Rogue);
    let (short, bow) = (weapon(&rogue, "shortsword"), weapon(&rogue, "shortbow"));
    assert_eq!((short.bonus, short.plus), (5, 3), "finesse uses Dexterity");
    assert_eq!((bow.range, bow.dice), (Some((16, 64)), (1, 6)));
    let bolt = weapon(&hero(Class::Wizard), "fire_bolt");
    assert_eq!((bolt.bonus, bolt.dice, bolt.plus, bolt.range), (5, (1, 10), 0, Some((24, 24))));
    let hurl = Attack { range: None, ..javelin };
    assert_eq!((hurl.bonus, hurl.plus), (5, 3), "Strength, near or far");
}

#[test]
fn nobody_shoots_without_arrows_and_everybody_has_fists() {
    let mut rogue = hero(Class::Rogue);
    rogue.items.retain(|i| i.kind != ItemKind::Arrows);
    assert!(rogue.attacks().iter().all(|a| a.name != "shortbow"));
    rogue.items.clear();
    assert_eq!(rogue.attacks().iter().map(|a| a.name).collect::<Vec<_>>(), ["fists"]);
}

#[test]
fn a_twenty_hits_and_doubles_the_dice_and_a_one_misses() {
    let sword = weapon(&hero(Class::Fighter), "greatsword");
    let strike = roll_attack(&sword, 30, RollMode::Normal, &mut first(20));
    assert!(strike.hit && strike.crit);
    assert_eq!(strike.damage.len(), 4);
    assert_eq!(strike.total, strike.damage.iter().sum::<u32>() as i32 + 3, "the bonus is not doubled");
    let miss = roll_attack(&sword, 1, RollMode::Normal, &mut first(1));
    assert!(!miss.hit && miss.damage.is_empty() && miss.total == 0);
}

#[test]
fn an_attack_hits_when_it_reaches_the_armour_class() {
    let sword = weapon(&hero(Class::Fighter), "greatsword");
    assert!(roll_attack(&sword, 15, RollMode::Normal, &mut first(10)).hit);
    assert!(!roll_attack(&sword, 16, RollMode::Normal, &mut first(10)).hit);
}

#[test]
fn advantage_keeps_the_better_die() {
    let sword = weapon(&hero(Class::Fighter), "greatsword");
    for seed in 0..50 {
        let up = roll_attack(&sword, 10, RollMode::Advantage, &mut Dice::from_seed(seed));
        let down = roll_attack(&sword, 10, RollMode::Disadvantage, &mut Dice::from_seed(seed));
        assert_eq!(up.kept, *up.rolls.iter().max().unwrap());
        assert_eq!(down.kept, *down.rolls.iter().min().unwrap());
        assert_eq!(up.rolls.len(), 2);
    }
}

#[test]
fn every_monster_can_fight() {
    for m in Monster::ALL {
        let s = m.stats();
        assert!(s.ac >= 8 && s.hp > 0 && s.speed >= 4 && s.xp > 0, "{}", m.name());
        assert!(s.melee.is_some(), "{} needs something for close quarters", m.name());
        assert!(s.melee.unwrap().range.is_none());
        assert!(s.ranged.is_none_or(|r| r.range.is_some()));
        assert!((1..=2).contains(&s.strikes));
    }
    let wolf = Monster::Wolf.stats();
    assert_eq!((wolf.ac, wolf.hp, wolf.speed, wolf.xp, wolf.pack), (12, 11, 8, 50, true));
}

#[test]
fn a_lone_hero_meets_foes_they_can_beat() {
    use Monster::*;
    assert_eq!(foes_allowed(1, 1), (2, 50));
    assert_eq!(foes_allowed(5, 1), (5, 750));
    let fits = |level, foes: &[Monster]| fair(level, 1, foes);
    assert!(fits(1, &[Wolf]) && fits(1, &[Bandit, Bandit]) && fits(1, &[Goblin]));
    assert!(!fits(1, &[Bandit, Bandit, Bandit]), "too many at once");
    assert!(!fits(1, &[Goblin, Goblin]), "too strong together");
    assert!(!fits(1, &[Ogre]) && !fits(1, &[]));
    assert!(fits(3, &[Goblin, Goblin, GiantRat, Goblin]) && fits(4, &[GoblinBoss, Goblin, Goblin]));
}

#[test]
fn second_wind_comes_back_with_rest() {
    let mut c = hero(Class::Fighter);
    c.hp = 1;
    let (rolls, total) = second_wind(&mut c, &mut Dice::from_seed(3)).unwrap();
    assert_eq!(total, rolls[0] as i32 + 1);
    assert_eq!(c.hp, 1 + total);
    second_wind(&mut c, &mut Dice::from_seed(3)).unwrap();
    assert_eq!(second_wind(&mut c, &mut Dice::from_seed(3)), Err(RuleError::NothingLeft));
    rest(&mut c, false, &mut Dice::from_seed(1)).unwrap();
    assert!(second_wind(&mut c, &mut Dice::from_seed(3)).is_ok());
    assert_eq!(second_wind(&mut hero(Class::Rogue), &mut Dice::from_seed(1)), Err(RuleError::NothingLeft));
}

#[test]
fn a_short_rest_spends_hit_dice_and_a_long_one_heals_all() {
    let mut c = hero(Class::Fighter);
    c.hp = 2;
    let healed = rest(&mut c, false, &mut Dice::from_seed(5)).unwrap();
    assert_eq!(c.hp, 2 + healed);
    assert!(healed >= 3 && c.spent.hit_dice == 1);
    let now = c.hp;
    assert_eq!(rest(&mut c, false, &mut Dice::from_seed(5)).unwrap(), 0, "no dice left");
    assert_eq!(c.hp, now);
    rest(&mut c, true, &mut Dice::from_seed(5)).unwrap();
    assert_eq!((c.hp, c.spent), (c.max_hp, Spent::default()));
    c.life = Life::Dying { successes: 0, failures: 0 };
    assert_eq!(rest(&mut c, true, &mut Dice::from_seed(5)), Err(RuleError::NotAwake));
}

#[test]
fn spells_run_out() {
    let mut c = hero(Class::Cleric);
    assert_eq!(c.slots_left(), 2);
    c.hp = 1;
    let (rolls, total) = cure(&mut c, &mut Dice::from_seed(4)).unwrap();
    assert_eq!((rolls.len(), total), (2, rolls.iter().sum::<u32>() as i32 + 3));
    cure(&mut c, &mut Dice::from_seed(4)).unwrap();
    assert_eq!(cure(&mut c, &mut Dice::from_seed(4)), Err(RuleError::NothingLeft));
    assert_eq!(hero(Class::Fighter).slots_left(), 0);
}

#[test]
fn saves_from_before_there_were_fights_still_open() {
    let mut old = serde_json::to_value(hero(Class::Wizard)).unwrap();
    old.as_object_mut().unwrap().remove("spent");
    assert_eq!(serde_json::from_value::<Character>(old).unwrap(), hero(Class::Wizard));
}
