use zar_rules::*;

fn with(hp: i32, life: Life) -> Character {
    let mut c = Character::starter("A");
    assert_eq!(c.max_hp, 12);
    c.hp = hp;
    c.life = life;
    c
}
fn dying(successes: u8, failures: u8) -> Life {
    Life::Dying { successes, failures }
}
fn hurt(hp: i32, life: Life, amount: i32) -> (i32, Life) {
    let mut c = with(hp, life);
    damage(&mut c, amount).unwrap();
    (c.hp, c.life)
}
/// Runs a death save with a seed whose first d20 falls in `lo..=hi`.
fn save(life: Life, lo: u32, hi: u32) -> (i32, Life) {
    let seed = (0..).find(|s| (lo..=hi).contains(&Dice::from_seed(*s).roll(20))).unwrap();
    let mut c = with(0, life);
    let roll = death_save(&mut c, &mut Dice::from_seed(seed)).unwrap();
    assert!((lo..=hi).contains(&roll));
    (c.hp, c.life)
}

#[test]
fn damage_reduces_hp() {
    assert_eq!(hurt(12, Life::Awake, 5), (7, Life::Awake));
}
#[test]
fn damage_to_zero_starts_dying() {
    assert_eq!(hurt(5, Life::Awake, 8), (0, dying(0, 0)));
}
#[test]
fn massive_damage_kills() {
    assert_eq!(hurt(5, Life::Awake, 16), (0, dying(0, 0)));
    assert_eq!(hurt(5, Life::Awake, 17), (0, Life::Dead));
}
#[test]
fn damage_while_dying_adds_failure() {
    assert_eq!(hurt(0, dying(1, 1), 1), (0, dying(1, 2)));
}
#[test]
fn damage_while_dying_can_kill() {
    assert_eq!(hurt(0, dying(0, 2), 1), (0, Life::Dead));
    assert_eq!(hurt(0, dying(0, 0), 12), (0, Life::Dead));
}
#[test]
fn damage_wakes_stable_into_dying() {
    assert_eq!(hurt(0, Life::Stable, 1), (0, dying(0, 1)));
}
#[test]
fn heal_revives_and_caps() {
    let mut c = with(0, dying(1, 2));
    heal(&mut c, 50).unwrap();
    assert_eq!((c.hp, c.life), (12, Life::Awake));
}
#[test]
fn dead_cannot_heal_or_be_hurt() {
    let mut c = with(0, Life::Dead);
    assert_eq!(heal(&mut c, 5), Err(RuleError::Dead));
    assert_eq!(damage(&mut c, 5), Err(RuleError::Dead));
}
#[test]
fn nonpositive_amount_rejected() {
    let mut c = with(5, Life::Awake);
    assert_eq!(damage(&mut c, 0), Err(RuleError::AmountOutOfRange));
    assert_eq!(heal(&mut c, -1), Err(RuleError::AmountOutOfRange));
    assert_eq!(c.hp, 5);
}
#[test]
fn death_save_outcomes() {
    assert_eq!(save(dying(0, 0), 1, 1), (0, dying(0, 2)));
    assert_eq!(save(dying(0, 0), 2, 9), (0, dying(0, 1)));
    assert_eq!(save(dying(0, 0), 10, 19), (0, dying(1, 0)));
    assert_eq!(save(dying(0, 2), 20, 20), (1, Life::Awake));
}
#[test]
fn natural_one_on_two_failures_kills() {
    assert_eq!(save(dying(2, 2), 1, 1), (0, Life::Dead));
}
#[test]
fn third_success_stabilizes() {
    assert_eq!(save(dying(2, 0), 10, 19), (0, Life::Stable));
}
#[test]
fn death_save_needs_dying() {
    let mut c = with(12, Life::Awake);
    assert_eq!(death_save(&mut c, &mut Dice::from_seed(1)), Err(RuleError::NotDying));
}
