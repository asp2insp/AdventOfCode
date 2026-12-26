use aoc::{
    utils::{gimme_nums, gimme_usizes_once, IterUtils},
    *,
};
use itertools::Itertools;

pub fn part1(input: String) -> String {
    gimme_usizes_once(&input)
        .iter()
        .counting_set()
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .map(|t| t.0)
        .take(3)
        .product::<usize>()
        .to_string()
}

pub fn part2(input: String) -> String {
    gimme_usizes_once(&input)
        .iter()
        .counting_set()
        .into_iter()
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .map(|t| t.0)
        .take(3)
        .product::<usize>()
        .to_string()
}
