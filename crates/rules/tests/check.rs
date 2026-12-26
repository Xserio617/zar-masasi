use zar_rules::*;

fn request(ability: Ability, skill: Option<Skill>, dc: u8, mode: RollMode) -> CheckRequest {
    CheckRequest { ability, skill, dc, mode }
}

#[test]
fn modifiers_round_down() {
    let mut c = Character::starter("A");
    for (score, m) in [(1, -5), (8, -1), (9, -1), (10, 0), (15, 2), (20, 5)] {
        c.abilities.wis = score;
        assert_eq!(c.modifier(Ability::Wis), m, "score {score}");
    }
}

#[test]
fn proficiency_by_level() {
    let mut c = Character::starter("A");
    for (l, p) in [(1, 2), (4, 2), (5, 3)] {
        c.level = l;
        assert_eq!(c.proficiency(), p);
    }
}

#[test]
fn skill_adds_proficiency_and_meets_dc() {
    let c = Character::starter("A");
    let r = request(Ability::Wis, Some(Skill::Perception), 10, RollMode::Normal);
    for seed in 0..200 {
        let x = ability_check(&c, &r, &mut Dice::from_seed(seed)).unwrap();
        assert_eq!(x.rolls, vec![x.kept]);
        assert_eq!(x.modifier, 3);
        assert_eq!(x.total, x.kept as i32 + 3);
        assert_eq!(x.success, x.total >= 10);
    }
}

#[test]
fn untrained_skill_uses_only_the_ability() {
    let c = Character::starter("A");
    let r = request(Ability::Dex, Some(Skill::Stealth), 10, RollMode::Normal);
    assert_eq!(ability_check(&c, &r, &mut Dice::from_seed(1)).unwrap().modifier, 1);
}

#[test]
fn advantage_keeps_high_disadvantage_keeps_low() {
    let c = Character::starter("A");
    for seed in 0..50 {
        for (mode, high) in [(RollMode::Advantage, true), (RollMode::Disadvantage, false)] {
            let r = request(Ability::Str, None, 10, mode);
            let x = ability_check(&c, &r, &mut Dice::from_seed(seed)).unwrap();
            assert_eq!(x.rolls.len(), 2);
            let want = if high { x.rolls.iter().max() } else { x.rolls.iter().min() };
            assert_eq!(&x.kept, want.unwrap());
        }
    }
}

#[test]
fn dc_outside_5_to_30_is_rejected() {
    let c = Character::starter("A");
    for (dc, ok) in [(4, false), (5, true), (30, true), (31, false)] {
        let r = request(Ability::Str, None, dc, RollMode::Normal);
        let x = ability_check(&c, &r, &mut Dice::from_seed(1));
        assert_eq!(x.is_ok(), ok, "dc {dc}");
        if !ok {
            assert_eq!(x, Err(RuleError::DcOutOfRange));
        }
    }
}

#[test]
fn unconscious_cannot_check() {
    let mut c = Character::starter("A");
    c.life = Life::Stable;
    let r = request(Ability::Str, None, 10, RollMode::Normal);
    assert_eq!(ability_check(&c, &r, &mut Dice::from_seed(1)), Err(RuleError::NotAwake));
}
