use aoc::parse;
use itertools::Itertools;

fn round(s: &str, n: usize) -> String {
    let mut tail: Vec<char> = s.chars().skip(n - 1).take(n).collect();
    tail.reverse();
    format!("{}{}", s, tail.into_iter().collect::<String>())
}

pub fn part1(input: String) -> String {
    let (seed, start, len) = input
        .lines()
        .flat_map(|l| l.split_ascii_whitespace().last())
        .collect_tuple()
        .unwrap();

    let start = parse!(start, usize);
    let len = parse!(len, usize);
    let mut antipass = seed.to_string();
    let mut n = 1;
    while antipass.len() < start + len {
        antipass = round(&antipass, n);
        n += 1;
    }
    antipass.chars().skip(start - 1).take(len).collect()
}

fn find_letter(seed: &str, p: usize) -> char {
    if p <= seed.len() {
        seed.chars()
            .nth(p - 1)
            .expect(&format!("tried to get {} of {}", p, seed))
    } else {
        let seed_len = seed.len();
        let mut n = 1;
        while seed_len + (n * n + n) / 2 < p {
            n += 1;
        }
        let k = p - (seed_len + (n * n - n) / 2);
        find_letter(seed, 2 * n - k)
    }
}

pub fn part2(input: String) -> String {
    let (seed, start, len) = input
        .lines()
        .flat_map(|l| l.split_ascii_whitespace().last())
        .collect_tuple()
        .unwrap();

    let start = parse!(start, usize) + 100000000000000;
    let len = parse!(len, usize);

    (0..len).map(|i| find_letter(seed, start + i)).collect()
}

#[test]
fn test() {
    assert_eq!(
        "dceacbed",
        part1(
            r#"Seed: abcde
    Password start: 60
    Password length: 8"#
                .to_string()
        )
    );
}
