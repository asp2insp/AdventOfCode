use aoc::{utils::Grid, *};
use itertools::Itertools;

pub fn part1(input: String) -> String {
    let g = Grid::new(&input, ());
    let poss = g.find_all('#');
    let mut count = 0;
    for p in poss.iter().cloned() {
        for q in poss.iter().cloned() {
            // Find upper two corners, p is always the left one
            if p == q || p.y != q.y || p.x >= q.x {
                continue;
            }
            let sidelen = q.x - p.x;
            if g.get(p.offset((0, sidelen))).map(|a| a.0).unwrap_or('.') == '#'
                && g.get(q.offset((0, sidelen))).map(|a| a.0).unwrap_or('.') == '#'
            {
                count += 1;
            }
        }
    }
    count.to_string()
}

// Turn the offset vector 90 degrees clockwise
fn rotate(offsets: (isize, isize)) -> (isize, isize) {
    (-offsets.1, offsets.0)
}

pub fn part2(input: String) -> String {
    let g = Grid::new(&input, ());
    let poss = g.find_all('#');
    let mut count = 0;
    for p in poss.iter().cloned() {
        for q in poss.iter().cloned() {
            // Find upper two corners, p is always the left one
            if p == q || p.y < q.y || p.x >= q.x {
                continue;
            }
            let side = p.manhattan_offset(&q);
            let r = q.offset(rotate(side));
            let s = r.offset(rotate(rotate(side)));
            if g.char_at(r) == '#' && g.char_at(s) == '#' {
                count += 1;
            }
        }
    }
    count.to_string()
}

#[test]
fn tests() {
    let s = r#"#.###
    .##.#
    ##.##
    .#.#.
    .##.#"#
        .to_string();
    assert_eq!("5", part2(s));
}
