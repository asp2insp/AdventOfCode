use std::collections::VecDeque;
use std::usize;

use aoc::dict;
use aoc::utils::{gimme_usize_nums, IterUtils, Point};
use fnv::{FnvHashMap, FnvHashSet};
use itertools::*;

fn bfs(start: usize, edges: &FnvHashMap<usize, Vec<usize>>) -> FnvHashMap<usize, isize> {
    let mut q = VecDeque::new();
    q.push_back((start, 0));
    let mut dists = dict! {};
    while let Some((n, dist)) = q.pop_front() {
        if dists.contains_key(&n) {
            continue;
        }
        dists.insert(n, dist);
        for e in edges.get(&n).unwrap() {
            if !dists.contains_key(e) {
                q.push_back((*e, dist + 1));
            }
        }
    }
    dists
}

fn parse(s: &str) -> FnvHashMap<usize, Vec<usize>> {
    let mut m = dict! {};
    // Build the adjacency list
    for line in gimme_usize_nums(s) {
        for n in line[1..].iter() {
            m.entry(line[0]).or_insert(vec![]).push(*n);
            m.entry(*n).or_insert(vec![]).push(line[0]);
        }
    }
    m
}

pub fn part1(input: String) -> String {
    let m = parse(&input);
    // Find the corners
    let corners = m
        .iter()
        .filter(|(_k, edges)| edges.len() == 2)
        .map(|(k, _e)| *k)
        .collect_vec();
    assert_eq!(4, corners.len());

    for k in m.keys() {
        let dists = bfs(*k, &m);
        if corners.iter().map(|c| dists.get(c)).all_equal() {
            return k.to_string();
        }
    }
    "N/A".to_string()
}

fn intersect(s1: &[usize], s2: &[usize]) -> Vec<usize> {
    let mut ret = vec![];
    for a in s1.iter() {
        if s2.contains(a) {
            ret.push(*a);
        }
    }
    ret
}

fn triangulate(
    target: usize,
    left_top: usize,
    left_bottom: usize,
    corner_dists: &FnvHashMap<usize, FnvHashMap<usize, isize>>,
) -> Point {
    let da = corner_dists[&left_bottom][&target];
    let db = corner_dists[&left_top][&target];
    let left = corner_dists[&left_top][&left_bottom];
    // Left bottom is 0,0, left top is 0,left
    let x = (da - db + left) / 2;
    let y = da - x;
    Point::new(x, y)
}

fn place_all<'a>(
    pts: impl Iterator<Item = &'a usize>,
    left_top: usize,
    left_bottom: usize,
    corner_dists: &FnvHashMap<usize, FnvHashMap<usize, isize>>,
) -> FnvHashMap<usize, Point> {
    pts.into_iter()
        .map(|p| (*p, triangulate(*p, left_top, left_bottom, corner_dists)))
        .collect()
}

fn shift_and_check(
    values: &FnvHashMap<usize, Point>,
    answers: &FnvHashMap<usize, Point>,
) -> Option<(isize, isize)> {
    let offset = values[&1].manhattan_offset(&answers[&1]);
    if (values[&2].offset(offset) == answers[&2]) && (values[&3].offset(offset) == answers[&3]) {
        Some(offset)
    } else {
        None
    }
}

fn apply(
    places: &FnvHashMap<usize, Point>,
    negate: (isize, isize),
    swap: bool,
) -> FnvHashMap<usize, Point> {
    places
        .iter()
        .map(|(k, v)| {
            (
                *k,
                if swap {
                    Point::new(v.y * negate.0, v.x * negate.1)
                } else {
                    Point::new(v.x * negate.0, v.y * negate.1)
                },
            )
        })
        .collect()
}

pub fn part2(input: String) -> String {
    let m = parse(&input);
    let coords = dict! {
        1 => Point::new(47, 30),
        2 => Point::new(29, 59),
        3 => Point::new(56, 35),
    };
    // Find the corners
    let corners = m
        .iter()
        .filter(|(_k, edges)| edges.len() == 2)
        .map(|(k, _e)| *k)
        .map(|c| (c, bfs(c, &m)))
        .collect::<FnvHashMap<usize, FnvHashMap<usize, isize>>>();
    assert_eq!(4, corners.len());

    // Find the "left" side, just pick arbitrarily
    let left_top = *corners.keys().next().unwrap();
    let left_bottom = *corners
        .keys()
        .filter(|&&c| c != left_top)
        .min_by_key(|c| corners[c][&left_top])
        .unwrap();

    let places = place_all(m.keys(), left_top, left_bottom, &corners);
    for negate in [(-1, 1), (-1, -1), (1, -1), (1, 1)] {
        for swap in [true, false] {
            let shifted_places = apply(&places, negate, swap);
            if let Some(offset) = shift_and_check(&shifted_places, &coords) {
                return format!("{:?}", shifted_places[&2026].offset(offset));
            }
        }
    }
    "boooooo".to_string()
}
