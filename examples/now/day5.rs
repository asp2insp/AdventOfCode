use aoc::{
    makeset, parse,
    utils::{FromDigits, ToDigits},
};

use fnv::FnvHashSet;
use itertools::Itertools;

enum Op {
    Const(usize),
    Rep(usize, usize),
    Mult(usize),
    Div(usize),
    Oct,
    Bksp,
}

impl Op {
    fn apply(&self, curr: usize) -> Option<usize> {
        use Op::*;
        let n = match self {
            Const(a) => curr * 10 + a,
            Rep(a, b) => curr
                .to_digits()
                .into_iter()
                .map(|d| if d == *a { *b } else { d })
                .collect_vec()
                .from_digits(),
            Mult(a) => curr * a,
            Div(a) => curr / a,
            Oct => parse!(format!("{:o}", curr), usize),
            Bksp => {
                if curr > 0 {
                    curr / 10
                } else {
                    return None;
                }
            }
        };
        Some(n)
    }
}

fn parse(s: &str) -> Vec<Op> {
    s.split_whitespace()
        .map(|p| {
            let pat = p.trim_start_matches('[').trim_end_matches(']');
            if pat == "bksp" {
                Op::Bksp
            } else if pat == "oct" {
                Op::Oct
            } else if pat.starts_with("/") {
                Op::Div(parse!(pat.trim_start_matches('/'), usize))
            } else if pat.starts_with('*') {
                Op::Mult(parse!(pat.trim_start_matches('*'), usize))
            } else if pat.contains("->") {
                let (l, r) = pat.split_at(pat.find("->").unwrap());
                Op::Rep(parse!(l, usize), parse!(r.split_at(2).1, usize))
            } else {
                Op::Const(parse!(pat))
            }
        })
        .collect_vec()
}

fn reachable(curr: usize, ops: &Vec<Op>, depth: usize, r: &mut FnvHashSet<usize>) {
    if !r.contains(&curr) {
        r.insert(curr);
    }
    if depth == 0 {
        return;
    }
    for o in ops.iter() {
        if let Some(n) = o.apply(curr) {
            reachable(n, ops, depth - 1, r);
        }
    }
}

pub fn part1(input: String) -> String {
    let ops = parse(&input);
    let mut r = makeset! {};
    reachable(0, &ops, 3, &mut r);
    r.into_iter().sum::<usize>().to_string()
}

fn reachable_2(curr: usize, ops: &Vec<Op>, r: &mut FnvHashSet<usize>) {
    if curr >= 1_0000 {
        return;
    }
    if !r.contains(&curr) {
        r.insert(curr);
    } else {
        return;
    }
    for o in ops.iter() {
        if let Some(n) = o.apply(curr) {
            reachable_2(n, ops, r);
        }
    }
}

pub fn part2(input: String) -> String {
    let ops = parse(&input);
    let mut r = makeset! {};
    reachable_2(0, &ops, &mut r);
    r.into_iter().sum::<usize>().to_string()
}

#[test]
fn test() {
    assert_eq!(
        "4268",
        part1("[9] [*9] [/2] [1->9] [oct] [bksp]".to_string())
    )
}
