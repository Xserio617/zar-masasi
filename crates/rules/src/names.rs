//! Names for people and places. Putting two halves together gives far more
//! names than a list of the same size.

use crate::Dice;

const MEN: ([&str; 22], [&str; 8]) = (
    [
        "Al", "Bram", "Cal", "Dar", "Ed", "Fen", "Gar", "Hal", "Iv", "Jor", "Kel", "Leof", "Mar", "Nor",
        "Os", "Per", "Quin", "Ro", "Sten", "Thar", "Var", "Wil",
    ],
    ["ric", "win", "dan", "mund", "ton", "den", "bert", "gar"],
);
const WOMEN: ([&str; 20], [&str; 7]) = (
    [
        "Ael", "Bryn", "Cor", "Dor", "El", "Fal", "Gwen", "Hal", "Is", "Jas", "Kat", "Lor", "Mir", "Nel",
        "Or", "Ros", "Sel", "Tam", "Ver", "Wen",
    ],
    ["wyn", "ena", "ora", "ia", "ira", "ara", "elin"],
);
const PLACES: ([&str; 18], [&str; 12]) = (
    [
        "Ash", "Bramble", "Cold", "Dun", "Elder", "Fox", "Gloom", "Grey", "Iron", "Mist", "Oak", "Raven",
        "Red", "Salt", "Stone", "Thorn", "Wolf", "Wyrm",
    ],
    ["brook", "ford", "gate", "haven", "hollow", "mere", "moor", "reach", "vale", "wick", "wood", "watch"],
);

/// Names nobody in the story has yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    pub women: Vec<String>,
    pub men: Vec<String>,
    pub places: Vec<String>,
}

fn initial(name: &str) -> Option<char> {
    name.trim().chars().next().and_then(|c| c.to_uppercase().next())
}

impl Names {
    /// Draws two of each. People get a first letter nobody in `taken` has, as
    /// long as there is one.
    pub fn draw(dice: &mut Dice, taken: &[&str]) -> Self {
        let mut used: Vec<String> = taken.iter().map(|&t| t.to_owned()).collect();
        let mut pick = |starts: &[&str], ends: &[&str], person: bool| {
            let mut tries = 0;
            loop {
                let mut one = |from: &[&str]| from[dice.roll(from.len() as u32) as usize - 1].to_owned();
                let name = one(starts) + &one(ends);
                tries += 1;
                let same_start = person && used.iter().any(|u| initial(u) == initial(&name));
                if tries < 1000 && (used.contains(&name) || (same_start && tries < 200)) {
                    continue;
                }
                used.push(name.clone());
                return name;
            }
        };
        let mut two = |(starts, ends): (&[&str], &[&str]), person| {
            (0..2).map(|_| pick(starts, ends, person)).collect::<Vec<_>>()
        };
        Self {
            women: two((&WOMEN.0, &WOMEN.1), true),
            men: two((&MEN.0, &MEN.1), true),
            places: two((&PLACES.0, &PLACES.1), false),
        }
    }
}
