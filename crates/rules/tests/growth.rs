use zar_rules::*;

fn hero() -> Character {
    Character::starter("Ada")
}

#[test]
fn enough_experience_brings_a_level() {
    let mut c = hero();
    c.hp = 5;
    assert_eq!(gain(&mut c, 299), 0);
    assert_eq!((c.level, c.max_hp), (1, 12));
    assert_eq!(gain(&mut c, 1), 1);
    // A fighter adds 6 and the Constitution modifier.
    assert_eq!((c.level, c.max_hp, c.hp), (2, 20, 13));
}

#[test]
fn several_levels_at_once() {
    let mut c = hero();
    assert_eq!(gain(&mut c, 2700), 3);
    assert_eq!((c.level, c.abilities.str, c.abilities.con), (4, 18, 16));
    // The better Constitution counts for the earlier levels too.
    assert_eq!(c.max_hp, 13 + 3 * 9);
}

#[test]
fn twenty_is_the_end() {
    let mut c = hero();
    gain(&mut c, u32::MAX);
    gain(&mut c, u32::MAX);
    assert_eq!((c.level, c.abilities.str, c.abilities.con), (20, 20, 20));
    assert_eq!(progress(&c).part, 100);
}

#[test]
fn growing_does_not_wake_the_fallen() {
    let mut c = hero();
    (c.hp, c.life) = (0, Life::Stable);
    gain(&mut c, 300);
    assert_eq!((c.hp, c.life, c.max_hp), (0, Life::Stable, 20));
}

#[test]
fn progress_runs_from_level_to_level() {
    let mut c = hero();
    gain(&mut c, 450);
    assert_eq!(progress(&c), Progress { have: 150, need: 600, part: 25 });
}
