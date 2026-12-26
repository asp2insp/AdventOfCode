use aoc::utils::IterUtils;
use itertools::Itertools;

fn dist(curr: char, next: char) -> usize {
    let s = "roygbvroygbv";
    let d1 = s.find(curr).unwrap();
    let d2 = s.split_at(d1 + 1).1.find(next).unwrap() + 1;
    // println!("{} {} {}", curr, next, d2);
    d2
}

pub fn part1(input: String) -> String {
    let mut c = 'r';
    let mut d = 0;
    for n in input.chars() {
        d += dist(c, n);
        c = n;
    }
    d.to_string()
}

pub fn part2(input: String) -> String {
    let mut total = 0;
    let mut c = 'r';
    let mut ammo = input.chars().counting_set();
    let candidates = ['r', 'o', 'y', 'g', 'b', 'v'];
    while !ammo.is_empty() {
        let n = candidates
            .iter()
            .cloned()
            .filter(|a| ammo.contains_key(&a))
            .sorted_by(|a, b| dist(c, *b).cmp(&dist(c, *a)))
            .next()
            .unwrap();
        let ndist = dist(c, n);
        let ncount = ammo.get_mut(&n).unwrap();
        *ncount -= 1;
        // println!("{c} -> {n} ({ndist}, {ncount} remain)");
        if *ncount == 0 {
            ammo.remove(&n);
        }
        total += ndist;
        c = n;
    }
    total.to_string()
}

#[test]
fn tests() {
    assert_eq!("11", part1("roygbv".to_string()));
    assert_eq!("30", part1("vbgyor".to_string()));
    assert_eq!("35", part1("vvvvvv".to_string()));

    assert_eq!("32", part2("rybryb".to_string()));
    assert_eq!("33", part2("vrvbvg".to_string()));
    assert_eq!("55", part2("groovyyoyo".to_string()));
    assert_eq!("103", part2("roygbvroygbvroygbv".to_string()));
}
