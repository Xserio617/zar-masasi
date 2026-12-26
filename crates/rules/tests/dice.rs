use zar_rules::Dice;

#[test]
fn same_seed_same_rolls() {
    let (mut a, mut b) = (Dice::from_seed(7), Dice::from_seed(7));
    for _ in 0..100 {
        assert_eq!(a.roll(20), b.roll(20));
    }
}

#[test]
fn each_die_consumes_one_draw() {
    let (mut a, mut b) = (Dice::from_seed(7), Dice::from_seed(7));
    a.roll(4);
    b.roll(12);
    assert_eq!(a.roll(20), b.roll(20));
}

#[test]
fn d20_stays_in_range_and_hits_both_ends() {
    let mut d = Dice::from_seed(1);
    let r: Vec<u32> = (0..2000).map(|_| d.roll(20)).collect();
    assert_eq!((*r.iter().min().unwrap(), *r.iter().max().unwrap()), (1, 20));
}
