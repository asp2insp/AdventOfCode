use aoc::{
    makeset,
    utils::{DIRECTIONS, Grid, Point, a_star, all_pairings},
};
use fnv::{FnvHashMap, FnvHashSet};
use itertools::Itertools;

type G = Grid<()>;

fn parse(s: &str) -> Vec<G> {
    let mut ret = vec![];
    let mut rem = s;
    while let Some(d) = rem.rfind("\n\n") {
        let (s, l) = rem.split_at(d);
        ret.push(Grid::new(l, ()).with_wall('#'));
        rem = s;
    }
    ret.push(Grid::new(rem, ()).with_wall('#'));
    ret
}

fn min_solve(g: &G) -> isize {
    let starts = g.find_all('@');
    let ends = g.find_all('S');
    let dists = g.bfs_generic(starts.iter().cloned().collect(), None, None);
    ends.iter()
        .flat_map(|e| dists.get(e))
        .map(|(d, _)| d)
        .sum::<isize>()
}

pub fn part1(input: String) -> String {
    parse(&input)
        .iter()
        .map(min_solve)
        .product::<isize>()
        .to_string()
}

fn simul_solve(g: G) -> isize {
    let starts = g.find_all('@');
    let mut ends = g.find_all('S');
    ends.sort();
    let dists = g.bfs_generic(ends.iter().cloned().collect(), None, None);
    a_star(
        starts,
        |s| {
            s.iter()
                .flat_map(|r| dists.get(r).map(|(d, _)| *d))
                .max()
                .unwrap()
        },
        |s| {
            DIRECTIONS
                .iter()
                .map(|d| {
                    (
                        s.iter()
                            .map(|r| g.drive(*r, *d).unwrap_or(*r))
                            .collect_vec(),
                        1,
                    )
                })
                .collect()
        },
        |s| s.iter().sorted().eq(ends.iter()),
    )
    .unwrap()
}

pub fn part2(input: String) -> String {
    parse(&input)
        .into_iter()
        .map(simul_solve)
        .product::<isize>()
        .to_string()
}

#[cfg(test)]
const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

#[test]
fn test_part1() {
    // Regions: 28 * 36 * 48
    assert_eq!("48384", part1(EXAMPLE.to_string()));
}

#[test]
fn test_part2() {
    // Regions: 21 * 16 * 34
    assert_eq!("11424", part2(EXAMPLE.to_string()));
}
