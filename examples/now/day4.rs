use aoc::utils::ToCharArray;
use itertools::Itertools;

fn matches_across(needle: &dyn ToCharArray, haystack: &dyn ToCharArray) -> bool {
    let needle = needle.to_char_array();
    let haystack = haystack.to_char_array();
    for window in haystack.chunks(needle.len()) {
        for (n, h) in needle.iter().zip(window.iter()) {
            if n != h && h != &'?' {
                return false;
            }
        }
    }
    true
}

fn combine_filters(haystack: &dyn ToCharArray, len: usize) -> Option<Vec<char>> {
    let mut res = vec!['?'; len];
    for window in haystack.to_char_array().chunks(len) {
        for (i, &c) in window.into_iter().enumerate() {
            if res[i] == c || res[i] == '?' {
                res[i] = c;
            } else if c != '?' {
                return None;
            }
        }
    }
    Some(res)
}

fn smallest_pat(l: &str) -> usize {
    for len in 1..l.len() {
        if let Some(pat) = combine_filters(&l, len) {
            if matches_across(&pat, &l) {
                return len;
            }
        }
    }
    l.len()
}

pub fn part1(input: String) -> String {
    input.lines().map(smallest_pat).sum::<usize>().to_string()
}

pub fn part2(input: String) -> String {
    smallest_pat(&input.split_whitespace().join("")).to_string()
}

#[test]
fn test() {
    assert_eq!("3", part1("rgbrgbrgbr".to_string()));
    assert_eq!("2", part1("?rv".to_string()));
    assert_eq!("5", part1("o??v???y".to_string()));
    assert_eq!("4", part1("??bg?v??".to_string()));
    assert_eq!("1", part1("??b?????".to_string()));
    assert_eq!("1", part1("???".to_string()));

    assert_eq!(
        "16",
        part2("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r".to_string())
    );
}
