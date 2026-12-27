//! Every class and species a new character can have.
use zar_rules::*;

fn new(species: Species, class: Class) -> Character {
    Character::create("Ada", species, class)
}
fn worn(c: &Character, slot: Slot) -> Option<&str> {
    c.worn.iter().find(|w| w.slot == slot).map(|w| w.item.as_str())
}
fn count(c: &Character, kind: ItemKind) -> u32 {
    c.items.iter().find(|i| i.kind == kind).map_or(0, |i| i.count)
}

#[test]
fn every_class_starts_with_its_own_gear() {
    let of = |class| new(Species::Elf, class);
    let f = of(Class::Fighter);
    assert_eq!((f.max_hp, f.ac, worn(&f, Slot::MainHand)), (12, 16, Some("greatsword")));
    let r = of(Class::Rogue);
    assert_eq!((r.max_hp, r.ac, worn(&r, Slot::MainHand)), (10, 14, Some("shortsword")));
    assert_eq!((count(&r, ItemKind::Dagger), count(&r, ItemKind::Arrows)), (2, 20));
    assert_eq!((worn(&r, Slot::Body), worn(&r, Slot::Belt)), (Some("leather_armor"), Some("thieves_tools")));
    let w = of(Class::Wizard);
    assert_eq!((w.max_hp, w.ac, worn(&w, Slot::MainHand)), (8, 12, Some("quarterstaff")));
    assert_eq!((worn(&w, Slot::Body), worn(&w, Slot::Belt)), (Some("robe"), Some("spellbook")));
    let p = of(Class::Cleric);
    assert_eq!((p.max_hp, p.ac, worn(&p, Slot::MainHand)), (9, 15, Some("mace")));
    assert_eq!((worn(&p, Slot::OffHand), worn(&p, Slot::Neck)), (Some("shield"), Some("holy_symbol")));
}

#[test]
fn everything_worn_is_in_the_bag_and_nobody_starts_wounded() {
    for class in Class::ALL {
        for species in Species::ALL {
            let mut c = new(species, class);
            assert_eq!(c.hp, c.max_hp);
            let before = c.clone();
            c.check_gear();
            assert_eq!(c, before, "{species:?} {class:?}");
            let mut skills: Vec<String> = c.skills.iter().map(|s| format!("{s:?}")).collect();
            skills.sort();
            skills.dedup();
            assert_eq!(skills.len(), c.skills.len(), "{species:?} {class:?}");
        }
    }
}

#[test]
fn a_shield_and_light_armour_count() {
    let mut p = new(Species::Elf, Class::Cleric);
    take_off(&mut p, Slot::OffHand);
    assert_eq!(p.ac, 13);
    take_off(&mut p, Slot::Body);
    assert_eq!(p.ac, 10);
    put_on(&mut p, "shield").unwrap();
    assert_eq!(p.ac, 12);
}

#[test]
fn a_bow_needs_both_hands() {
    let mut r = new(Species::Elf, Class::Rogue);
    r.items.push(Item { kind: ItemKind::Shield, count: 1 });
    put_on(&mut r, "shield").unwrap();
    put_on(&mut r, "shortbow").unwrap();
    assert_eq!((worn(&r, Slot::MainHand), worn(&r, Slot::OffHand)), (Some("shortbow"), None));
}

#[test]
fn each_species_brings_something() {
    let skills = |s| new(s, Class::Rogue).skills.len();
    assert_eq!((skills(Species::Human), skills(Species::Elf)), (7, 7));
    assert_eq!((skills(Species::Dwarf), skills(Species::Halfling)), (6, 6));
    assert_eq!(new(Species::Dwarf, Class::Wizard).max_hp, 9);
    let mut d = new(Species::Dwarf, Class::Wizard);
    gain(&mut d, 300);
    // 6 + 2 at first, then 4 + 2, and one more on every level.
    assert_eq!(d.max_hp, 16);
}

#[test]
fn a_halfling_never_keeps_a_one() {
    let r = CheckRequest { ability: Ability::Dex, skill: None, dc: 10, mode: RollMode::Normal };
    let ones = |s: Species| {
        let c = new(s, Class::Rogue);
        (0..2000)
            .filter(|&seed| ability_check(&c, &r, &mut Dice::from_seed(seed)).unwrap().rolls[0] == 1)
            .count()
    };
    assert!(ones(Species::Halfling) * 5 < ones(Species::Elf), "{}", ones(Species::Halfling));
}

#[test]
fn abilities_grow_where_the_class_needs_them() {
    let mut w = new(Species::Elf, Class::Wizard);
    gain(&mut w, 2700);
    assert_eq!((w.level, w.abilities.int), (4, 19));
}

#[test]
fn names_on_record_stay_as_they_were() {
    let json = serde_json::to_value(Character::starter("Ada")).unwrap();
    assert_eq!((&json["species"], &json["class"]), (&"Human".into(), &"Fighter".into()));
}
