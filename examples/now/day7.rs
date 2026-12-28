use aoc::utils::{gimme_isizes_once, solve_linear, LinearEq, Point};
use aoc::{dict, rematch};
use fnv::FnvHashMap;
use itertools::Itertools;

fn place_rec<'a>(
    target: &'a str,
    instructions: &FnvHashMap<&'a str, &'a str>,
    pos: &mut FnvHashMap<&'a str, Point>,
) -> Point {
    if pos.contains_key(target) {
        return pos[target];
    }
    let instr = instructions
        .get(target)
        .expect(&format!("Could not find {}", target));
    let nums = gimme_isizes_once(instr);
    if instr.contains("at") {
        let p = Point::new(nums[0], nums[1]);
        pos.insert(target, p);
        return p;
    } else if instr.contains("from") {
        let offset = (nums[0], nums[1]);
        let base = place_rec(
            instr.split_ascii_whitespace().last().unwrap(),
            instructions,
            pos,
        );
        let p = base.offset(offset);
        pos.insert(target, p);
        return p;
    } else if instr.contains("between") {
        // is between X and Y
        let (_, _, x, _, y) = instr.split_ascii_whitespace().collect_tuple().unwrap();
        let base_x = place_rec(x, instructions, pos);
        let base_y = place_rec(y, instructions, pos);
        let offset = base_x.manhattan_offset(&base_y);
        let midpoint = base_x.offset((offset.0 / 2, offset.1 / 2));
        pos.insert(target, midpoint);
        return midpoint;
    } else {
        panic!("Unknown instruction {}", instr);
    }
}

pub fn part1(input: String) -> String {
    let lines: FnvHashMap<_, _> = input
        .lines()
        .map(|l| l.split_at(l.find(" is").unwrap()))
        .collect();
    format!("{:?}", place_rec("SHOVEL", &lines, &mut dict! {}))
}

fn parse(l: &str) -> LinearEq<&str> {
    rematch!(match l {
        r"(\w+) is between (\w+) and (\w+)" =>
            |n, a, b| LinearEq::new([(n, 2), (a, -1), (b, -1)], []),
        r"(\w+) is at (-?\d+),(-?\d+)" =>
            |n, x: isize, y: isize| LinearEq::new([(n, 1)], [("x", -x), ("y", -y)]),
        r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)" =>
            |n, x: isize, y: isize, r| LinearEq::new([(n, 1), (r, -1)], [("x", -x), ("y", -y)]),
        _ => panic!("bad line {l}"),
    })
}

fn locate(input: &str, target: &str) -> String {
    let pos = solve_linear(input.lines().map(parse), &target).expect("No unique solution");
    format!("{},{}", pos["x"], pos["y"])
}

pub fn part2(input: String) -> String {
    locate(&input, "X")
}

#[test]
fn test() {
    let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    assert_eq!("Point { x: 10185, y: 13797 }", part1(input.to_string()));
    assert_eq!("10185,13797", locate(input, "SHOVEL"));
}
