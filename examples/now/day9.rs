use aoc::makeset;
use aoc::utils::Direction;
use aoc::utils::Direction::*;
use aoc::utils::Grid;
use aoc::utils::Point;
use fnv::FnvHashSet;
use itertools::Itertools;

fn cost(c: char) -> isize {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn conn_up(c: Option<char>) -> bool {
    match c {
        None => false,
        Some('F') | Some('|') | Some('7') => true,
        Some(_) => false,
    }
}

fn conn_down(c: Option<char>) -> bool {
    match c {
        None => false,
        Some('J') | Some('|') | Some('L') => true,
        Some(_) => false,
    }
}

fn conn_left(c: Option<char>) -> bool {
    match c {
        None => false,
        Some('L') | Some('-') | Some('F') => true,
        Some(_) => false,
    }
}

fn conn_right(c: Option<char>) -> bool {
    match c {
        None => false,
        Some('7') | Some('-') | Some('J') => true,
        Some(_) => false,
    }
}

fn blocked_up(c: Option<char>) -> bool {
    match c {
        None => true,
        Some('.') => false,
        Some('J') | Some('L') | Some('-') | Some('#') => true,
        Some(_) => false,
    }
}

fn blocked_down(c: Option<char>) -> bool {
    match c {
        None => true,
        Some('.') => false,
        Some('F') | Some('7') | Some('-') | Some('#') => true,
        Some(_) => false,
    }
}

fn blocked_left(c: Option<char>) -> bool {
    match c {
        None => true,
        Some('.') => false,
        Some('7') | Some('J') | Some('|') | Some('#') => true,
        Some(_) => false,
    }
}

fn blocked_right(c: Option<char>) -> bool {
    match c {
        None => true,
        Some('.') => false,
        Some('F') | Some('L') | Some('|') | Some('#') => true,
        Some(_) => false,
    }
}

fn reachable(p: Point, g: &Grid<isize>) -> FnvHashSet<Point> {
    g.flood_search_by_pred(p, |from, to| {
        match (to.dir_rel_to(&from), g.char_at(from), g.char_at(to)) {
            (E, '-', a) if ['7', '-', 'J'].contains(&a) => true,
            (W, '-', a) if ['L', '-', 'F'].contains(&a) => true,

            (S, '|', a) if ['|', 'J', 'L'].contains(&a) => true,
            (N, '|', a) if ['|', 'F', '7'].contains(&a) => true,

            (E, 'F', a) if ['-', '7', 'J'].contains(&a) => true,
            (S, 'F', a) if ['|', 'J', 'L'].contains(&a) => true,

            (W, 'J', a) if ['-', 'L', 'F'].contains(&a) => true,
            (N, 'J', a) if ['|', '7', 'F'].contains(&a) => true,

            (W, '7', a) if ['-', 'L', 'F'].contains(&a) => true,
            (S, '7', a) if ['|', 'J', 'L'].contains(&a) => true,

            (E, 'L', a) if ['-', '7', 'J'].contains(&a) => true,
            (N, 'L', a) if ['|', '7', 'F'].contains(&a) => true,
            _ => false,
        }
    })
}

fn same_id(p: Point, d1: Direction, d2: Direction, g: &Grid<isize>) -> bool {
    g.drive(p, d1).and_then(|pd1| g.get_item(pd1)) == g.drive(p, d2).and_then(|pd2| g.get_item(pd2))
        && !g
            .iter_contents()
            .filter(|(q, _)| *q != p)
            .map(|(_, id)| *id)
            .filter(|&id| id != 0isize)
            .all_equal()
}

fn fill_known(mut g: Grid<isize>) -> Option<Grid<isize>> {
    let mut done = false;
    while !done {
        done = true;
        for p in g.find_all('.') {
            let (u, d, r, l) = g
                .maybe_neighbors(p)
                .map(|q| q.and_then(|qi| g.get(qi)).map(|(c, _)| *c))
                .collect_tuple()
                .unwrap();

            // First rule out contradictions
            let num_conns = [conn_up(u), conn_down(d), conn_left(l), conn_right(r)]
                .into_iter()
                .filter(|b| *b)
                .count();
            if num_conns > 2 {
                return None;
            }

            let num_blocked = [
                blocked_down(d),
                blocked_up(u),
                blocked_left(l),
                blocked_right(r),
            ]
            .into_iter()
            .filter(|b| *b)
            .count();
            if num_blocked > 2 {
                return None;
            }

            // Make connections
            let (c, unchanged) = if conn_up(u) && conn_down(d) {
                if same_id(p, N, S, &g) {
                    return None;
                }
                ('|', false)
            } else if conn_right(r) && conn_left(l) {
                if same_id(p, E, W, &g) {
                    return None;
                }
                ('-', false)
            } else if conn_down(d) && conn_right(r) {
                if same_id(p, S, E, &g) {
                    return None;
                }
                ('F', false)
            } else if conn_down(d) && conn_left(l) {
                if same_id(p, S, W, &g) {
                    return None;
                }
                ('7', false)
            } else if conn_up(u) && conn_left(l) {
                if same_id(p, N, W, &g) {
                    return None;
                }
                ('J', false)
            } else if conn_up(u) && conn_right(r) {
                if same_id(p, N, E, &g) {
                    return None;
                }
                ('L', false)
            }
            // Blocked corners
            else if blocked_up(u) && blocked_left(l) {
                ('F', false)
            } else if blocked_up(u) && blocked_right(r) {
                ('7', false)
            } else if blocked_down(d) && blocked_right(r) {
                ('J', false)
            } else if blocked_down(d) && blocked_left(l) {
                ('L', false)
            }
            // Pipes
            else if blocked_up(u) && blocked_down(d) {
                ('-', false)
            } else if blocked_left(l) && blocked_right(r) {
                ('|', false)
            }
            // Unknown, leave it
            else {
                ('.', true)
            };
            done &= unchanged;
            let id = *g.get(p).map(|(_, id)| id).unwrap();
            g.set(p, c, id);
            if !unchanged {
                // Flood with our id
                reachable(p, &g).iter().for_each(|&p2| {
                    g.set_item(p2, id);
                });
            }
        }
    }
    Some(g)
}

fn cost_grid(g: &Grid<isize>) -> isize {
    g.iter_chars()
        .map(|(p, c)| cost(c) * (1 + (g.top_bound - p.y) + 1000 * p.x))
        .sum::<isize>()
}

pub fn part1(input: String) -> String {
    let mut g = Grid::new(&input, 0);
    g = fill_known(g).unwrap();
    cost_grid(&g).to_string()
}

fn possibilities(p: Point, g: &Grid<isize>) -> FnvHashSet<char> {
    let (u, d, r, l) = g
        .maybe_neighbors(p)
        .map(|q| q.and_then(|qi| g.get(qi)).map(|(c, _)| *c))
        .collect_tuple()
        .unwrap();
    let mut set = makeset!('F', 'J', 'L', '7', '|', '-');
    if blocked_up(u) {
        set.remove(&'J');
        set.remove(&'|');
        set.remove(&'L');
    }
    if blocked_down(d) {
        set.remove(&'|');
        set.remove(&'7');
        set.remove(&'F');
    }
    if blocked_left(l) {
        set.remove(&'-');
        set.remove(&'7');
        set.remove(&'J');
    }
    if blocked_right(r) {
        set.remove(&'-');
        set.remove(&'F');
        set.remove(&'L');
    }

    if conn_down(d) {
        set.remove(&'-');
        set.remove(&'J');
        set.remove(&'L');
    }
    if conn_up(u) {
        set.remove(&'-');
        set.remove(&'F');
        set.remove(&'7');
    }
    if conn_left(l) {
        set.remove(&'|');
        set.remove(&'F');
        set.remove(&'L');
    }
    if conn_right(r) {
        set.remove(&'|');
        set.remove(&'J');
        set.remove(&'7');
    }

    set
}

fn solve_rec(g: Grid<isize>) -> Option<Grid<isize>> {
    if let Some(next) = g.find('.') {
        for c in possibilities(next, &g).into_iter() {
            let mut g2 = g.clone();
            g2.set_char(next, c);
            let next_id = *g.get_item(next).unwrap();
            reachable(next, &g2).iter().for_each(|&p2| {
                g2.set_item(p2, next_id);
            });
            let g3 = fill_known(g2);
            if let Some(gfinal) = g3.and_then(|g4| solve_rec(g4)) {
                return Some(gfinal);
            }
        }
        None
    } else if g
        .iter_contents()
        .map(|(_, id)| *id)
        .filter(|&id| id != 0isize)
        .unique()
        .count()
        == 1
    {
        Some(g)
    } else {
        None
    }
}

pub fn part2(input: String) -> String {
    let mut g = Grid::new(&input, 0);
    g.for_each_mut(None, None, |p, ct| {
        if ct.0 == '#' {
            ct.1 = 0;
        } else {
            ct.1 = p.x * 1000 + p.y;
        }
    });
    g = fill_known(g).unwrap();
    let gfinal = solve_rec(g).expect("Could not find a solution");
    cost_grid(&gfinal).to_string()
}

#[test]
fn test() {
    assert_eq!("50104", part1("F-7\n|#|\nL-J".to_string()));
    let input = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    assert_eq!("290521", part1(input.to_string()));
}
