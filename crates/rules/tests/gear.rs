use zar_rules::*;

fn hero() -> Character {
    Character::starter("Ada")
}
fn thing(name: &str, icon: ItemIcon) -> StoryItem {
    StoryItem { name: name.into(), note: String::new(), icon }
}
fn at(c: &Character, slot: Slot) -> Option<&str> {
    c.worn.iter().find(|w| w.slot == slot).map(|w| w.item.as_str())
}

#[test]
fn the_starter_is_dressed() {
    let c = hero();
    assert_eq!(at(&c, Slot::Body), Some("chain_mail"));
    assert_eq!(at(&c, Slot::MainHand), Some("greatsword"));
    assert_eq!(at(&c, Slot::Back), Some("dungeoneers_pack"));
    assert_eq!(c.ac, 16);
}

#[test]
fn armour_counts_only_while_it_is_worn() {
    let mut c = hero();
    take_off(&mut c, Slot::Body);
    assert_eq!(c.ac, 11);
    put_on(&mut c, "chain_mail").unwrap();
    assert_eq!(c.ac, 16);
}

#[test]
fn what_leaves_the_bag_is_no_longer_worn() {
    let mut c = hero();
    c.items.retain(|i| i.kind != ItemKind::ChainMail);
    c.check_gear();
    assert_eq!((at(&c, Slot::Body), c.ac), (None, 11));
}

#[test]
fn a_greatsword_needs_both_hands() {
    let mut c = hero();
    c.story_items.push(thing("Eski kalkan", ItemIcon::Shield));
    put_on(&mut c, "eski KALKAN").unwrap();
    assert_eq!((at(&c, Slot::MainHand), at(&c, Slot::OffHand)), (None, Some("Eski kalkan")));
    put_on(&mut c, "flail").unwrap();
    assert_eq!((at(&c, Slot::MainHand), at(&c, Slot::OffHand)), (Some("flail"), Some("Eski kalkan")));
    put_on(&mut c, "greatsword").unwrap();
    assert_eq!((at(&c, Slot::MainHand), at(&c, Slot::OffHand)), (Some("greatsword"), None));
}

#[test]
fn only_what_fits_and_is_there_can_be_put_on() {
    let mut c = hero();
    c.story_items.push(thing("Mektup", ItemIcon::Letter));
    let before = c.clone();
    assert_eq!(put_on(&mut c, "Mektup"), Err(RuleError::NotWearable));
    assert_eq!(put_on(&mut c, "gold"), Err(RuleError::NotWearable));
    assert_eq!(put_on(&mut c, "Yüzük"), Err(RuleError::NotInBag));
    assert_eq!(c, before);
}

#[test]
fn chain_mail_is_loud() {
    let mut c = hero();
    let mode = |c: &Character, skill, mode| c.roll_mode(skill, mode);
    assert_eq!(mode(&c, Some(Skill::Stealth), RollMode::Normal), RollMode::Disadvantage);
    assert_eq!(mode(&c, Some(Skill::Stealth), RollMode::Advantage), RollMode::Normal);
    assert_eq!(mode(&c, Some(Skill::Perception), RollMode::Normal), RollMode::Normal);
    take_off(&mut c, Slot::Body);
    assert_eq!(mode(&c, Some(Skill::Stealth), RollMode::Normal), RollMode::Normal);
}

#[test]
fn old_saves_open_dressed() {
    let mut json = serde_json::to_value(hero()).unwrap();
    for key in ["worn", "xp"] {
        json.as_object_mut().unwrap().remove(key);
    }
    assert_eq!(serde_json::from_value::<Character>(json).unwrap(), hero());
}
