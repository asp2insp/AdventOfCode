#[macro_export]
macro_rules! veci {
    ( $( $e:expr, if $b:expr),*$(,)* ) => ({
        vec![
            $(
                if $b {Some($e)} else {None}
            ),*
        ].into_iter()
        .flat_map(|a| a)
        .collect()
    })
}

#[macro_export]
macro_rules! parse {
    ( $e:expr , $t:ty) => {
        ($e).parse::<$t>()
            .expect(format!("Failed to parse {}", &$e).as_ref())
    };
    ( $e:expr ) => {
        ($e).parse()
            .expect(format!("Failed to parse {}", &$e).as_ref())
    };
}

#[macro_export]
macro_rules! ppush {
    ($v:expr, $arg:expr) => {
        ($v).last_mut().unwrap().push($arg)
    };
}

#[macro_export]
macro_rules! makeset {
    ( $( $e:expr),*$(,)* ) => {
        {
            let mut set = fnv::FnvHashSet::default();
            $(
                set.insert($e);
            )*
            set
        }
    };
}

#[macro_export]
macro_rules! dict {
    ($($i:expr => $e:expr),* $(,)?) => {
        {
            use fnv::FnvHashMap;
            let mut m = FnvHashMap::default();
            $(
                m.insert($i, $e);
            )*
            m
        }
    };
}

#[macro_export]
macro_rules! make_ord {
    ($t:ty, |$this:ident, $other:ident| $body:expr) => {
        impl std::cmp::PartialOrd for $t {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }

        impl std::cmp::Ord for $t {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                (|$this: &Self, $other: &Self| $body)(self, other)
            }
        }
    };
}

#[test]
fn test_dict() {
    use fnv::FnvHashMap;
    use itertools::*;
    assert_eq!(
        (0..3)
            .zip(['a', 'b', 'c'])
            .collect::<FnvHashMap<usize, char>>(),
        dict! {0 => 'a', 1 => 'b', 2 => 'c'}
    );
}

// Match a string against regexes, binding capture groups in order.
// Captures are &str unless given a type, in which case they are parsed:
//   rematch!(match s { r"(\w+)=(\d+)" => |k, v: usize| (k, v), _ => panic!() })
// Anything longer than a single token needs parens: rematch!(match (s.trim()) { ... })
#[macro_export]
macro_rules! rematch {
    ( match $s:tt { $($re:literal => |$($v:ident $(: $t:ty)?),*| $e:expr,)* _ => $default:expr $(,)? } ) => {
        'found: {
            $({
                static RE: std::sync::LazyLock<regex::Regex> =
                    std::sync::LazyLock::new(|| regex::Regex::new($re).unwrap());
                if let Some(cap) = RE.captures($s) {
                    let (_, [$($v),*]) = cap.extract();
                    $($(let $v = $crate::parse!($v, $t);)?)*
                    break 'found $e;
                }
            })*
            $default
        }
    };
}

#[test]
fn test_rematch() {
    let haystack = r#"HFCQK is between RVSQ and JMG
    FFD is +25,+214 from GSGPW
    PMVTRP is at 3425,5232"#;

    #[derive(Debug, PartialEq)]
    enum Op<'a> {
        Between(&'a str, &'a str),
        From((isize, isize), &'a str),
        At((isize, isize)),
    }

    let res: Vec<(&str, Op)> = haystack
        .lines()
        .map(|l| {
            rematch!(match l {
                r"(\w+) is between (\w+) and (\w+)" => |n, a, b| (n, Op::Between(a, b)),
                r"(\w+) is at (-?\d+),(-?\d+)" => |n, x: isize, y: isize| (n, Op::At((x, y))),
                r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)" =>
                    |n, x: isize, y: isize, r| (n, Op::From((x, y), r)),
                _ => panic!("bad line {l}"),
            })
        })
        .collect();

    assert_eq!(
        vec![
            ("HFCQK", Op::Between("RVSQ", "JMG")),
            ("FFD", Op::From((25, 214), "GSGPW")),
            ("PMVTRP", Op::At((3425, 5232))),
        ],
        res
    );
}
