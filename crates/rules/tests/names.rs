//! Names come from the program, so that the model spends no thought on them.
use std::collections::HashSet;

use zar_rules::{Dice, Names};

fn all(n: &Names) -> Vec<&String> {
    n.women.iter().chain(&n.men).chain(&n.places).collect()
}

#[test]
fn the_same_seed_gives_the_same_names() {
    let draw = |seed| Names::draw(&mut Dice::from_seed(seed), &[]);
    assert_eq!(draw(5), draw(5));
    let different: HashSet<_> = (0..200).map(|s| draw(s).women[0].clone()).collect();
    assert!(different.len() > 60, "only {} names", different.len());
}

#[test]
fn names_are_plain_english_words_and_never_repeat() {
    for seed in 0..500 {
        let n = Names::draw(&mut Dice::from_seed(seed), &[]);
        assert_eq!((n.women.len(), n.men.len(), n.places.len()), (2, 2, 2));
        let unique: HashSet<_> = all(&n).into_iter().collect();
        assert_eq!(unique.len(), 6, "{n:?}");
        for name in all(&n) {
            assert!(name.chars().next().unwrap().is_ascii_uppercase(), "{name}");
            assert!(name.chars().skip(1).all(|c| c.is_ascii_lowercase()), "{name}");
            assert!((4..=13).contains(&name.len()), "{name}");
        }
    }
}

/// The map shows people by their first letter.
#[test]
fn people_get_a_free_name_and_first_letter() {
    for seed in 0..200 {
        let first = Names::draw(&mut Dice::from_seed(seed), &[]);
        let taken = [first.women[0].as_str(), first.men[0].as_str()];
        let next = Names::draw(&mut Dice::from_seed(seed), &taken);
        for name in next.women.iter().chain(&next.men) {
            assert!(taken.iter().all(|t| t[..1] != name[..1]), "{name} next to {taken:?}");
        }
    }
    let crowd: Vec<String> = ('A'..='Z').map(String::from).collect();
    let crowd: Vec<&str> = crowd.iter().map(String::as_str).collect();
    assert_eq!(Names::draw(&mut Dice::from_seed(1), &crowd).men.len(), 2, "letters run out, names do not");
}
