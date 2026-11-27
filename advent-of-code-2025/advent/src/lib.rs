use num::Complex;
use regex::Regex;
use std::collections::HashMap;
use std::fmt;
use std::fs;

/// All 8 directions: N, NE, E, SE, S, SW, W, NW.
/// Convention: real = x (right), imaginary = y (down).
pub const ALL_DIRS: [Complex<i32>; 8] = [
    Complex::new(0, -1),  // N  (Python: -1j)
    Complex::new(1, -1),  // NE (Python: 1-1j)
    Complex::new(1, 0),   // E  (Python: 1)
    Complex::new(1, 1),   // SE (Python: 1+1j)
    Complex::new(0, 1),   // S  (Python: 1j)
    Complex::new(-1, 1),  // SW (Python: -1+1j)
    Complex::new(-1, 0),  // W  (Python: -1)
    Complex::new(-1, -1), // NW (Python: -1-1j)
];

/// The 4 cardinal directions: N, E, S, W.
pub const CARDINAL_DIRS: [Complex<i32>; 4] = [
    Complex::new(0, -1), // N
    Complex::new(1, 0),  // E
    Complex::new(0, 1),  // S
    Complex::new(-1, 0), // W
];

/// A value that is either an int, float, or string.
#[derive(Debug, Clone, PartialEq)]
pub enum Atom {
    Int(i64),
    Float(f64),
    Str(String),
}

impl fmt::Display for Atom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Atom::Int(n) => write!(f, "{}", n),
            Atom::Float(x) => write!(f, "{}", x),
            Atom::Str(s) => write!(f, "{}", s),
        }
    }
}

/// Parse text into a single int, float, or string.
pub fn atom(text: &str) -> Atom {
    if let Ok(x) = text.parse::<f64>() {
        let rounded = x.round() as i64;
        if rounded as f64 == x {
            Atom::Int(rounded)
        } else {
            Atom::Float(x)
        }
    } else {
        Atom::Str(text.to_string())
    }
}

/// Return the neighbors of `pos` that exist in the grid.
pub fn grid_neighbors<V>(
    grid: &HashMap<Complex<i32>, V>,
    p: Complex<i32>,
    dirs: &[Complex<i32>],
) -> Vec<Complex<i32>> {
    dirs.iter()
        .filter_map(|d| {
            let neighbor = p + d;
            grid.contains_key(&neighbor).then_some(neighbor)
        })
        .collect()
}

/// Convert lines of text into a HashMap representation of a grid.
///
/// Keys are `Complex<i32>` (i.e. `Complex<i32>`) where `re` = col, `im` = row,
/// matching the Python `complex(col, row)` convention.
///
/// # Examples
/// ```
/// use advent::grid_to_hash;
/// use num::Complex;
///
/// let lines = vec!["AB", "CD"];
/// let grid = grid_to_hash(&lines, |_| true, |c| c, |_| true, |s| s.to_string());
/// assert_eq!(grid[&Complex::new(0, 0)], 'A');
/// assert_eq!(grid[&Complex::new(1, 1)], 'D');
/// ```
pub fn grid_to_hash<V>(
    lines: &[&str],
    elem_filter: impl Fn(char) -> bool,
    elem_transform: impl Fn(char) -> V,
    row_filter: impl Fn(&str) -> bool,
    row_transform: impl Fn(&str) -> String,
) -> HashMap<Complex<i32>, V> {
    let mut grid = HashMap::new();

    for (row, line) in lines.iter().enumerate() {
        if !row_filter(line) {
            continue;
        }
        for (col, elem) in row_transform(line).chars().enumerate() {
            if elem_filter(elem) {
                grid.insert(Complex::new(col as i32, row as i32), elem_transform(elem));
            }
        }
    }

    grid
}

/// `grid_to_hash` with default filters and transforms — every character is included as-is.
pub fn grid_to_hash_default(lines: &[&str]) -> HashMap<Complex<i32>, char> {
    grid_to_hash(lines, |_| true, |c| c, |_| true, |s| s.to_string())
}

/// Split the day's input file into entries separated by `sep`, and apply `parser` to each.
///
/// This is a port of the Python `parse` function from `app/advent.py`.
///
/// # Examples
/// ```
/// use advent::parse;
///
/// // Parse day 1 input, one string per line (default separator)
/// let lines: Vec<String> = parse(1, |s| s.to_string(), "\n", None, true, "tests");
///
/// // Parse with a custom parser and separator
/// let sections: Vec<Vec<i64>> = parse(5, |s| {
///     s.split_whitespace().filter_map(|w| w.parse().ok()).collect()
/// }, "\n\n", None, true, "tests");
/// ```
pub fn parse<T, F>(
    day: u32,
    parser: F,
    sep: &str,
    print_lines: Option<usize>,
    do_rstrip: bool,
    root: &str,
) -> Vec<T>
where
    F: Fn(&str) -> T,
    T: fmt::Debug,
{
    let fname = format!("{}/day{:02}.txt", root, day);
    let mut text =
        fs::read_to_string(&fname).unwrap_or_else(|e| panic!("Could not read {}: {}", fname, e));

    if do_rstrip {
        text.truncate(text.trim_end().len());
    }

    let entries: Vec<T> = text.split(sep).map(&parser).collect();

    if let Some(n) = print_lines {
        let all_lines: Vec<&str> = text.lines().collect();
        let lines = &all_lines[..n.min(all_lines.len())];
        let dash = "-".repeat(100);
        let head = format!(
            "{} ➜ {} chars, {} lines; first {} lines:",
            fname,
            text.len(),
            all_lines.len(),
            lines.len()
        );

        println!("{}\n{}\n{}", dash, head, dash);

        for line in lines {
            println!("{}", trunc_default(line));
        }

        let entries_str = format!("{:?}", entries);
        println!(
            "{}\nparse({}) ➜ {} entries:\n{}\n{}\n{}",
            dash,
            day,
            entries.len(),
            dash,
            trunc_default(&entries_str),
            dash
        );
    }

    entries
}

/// Parse with defaults: print_lines=None, do_rstrip=true, root=".".
pub fn parse_default<T, F>(day: u32, parser: F, sep: &str) -> Vec<T>
where
    F: Fn(&str) -> T,
    T: fmt::Debug,
{
    parse(day, parser, sep, None, true, ".")
}

/// A vec of all the positive integers in text, ignoring non-number characters.
pub fn positive_ints(text: &str) -> Vec<i64> {
    let re = Regex::new(r"[0-9]+").unwrap();
    re.find_iter(text)
        .map(|m| m.as_str().parse::<i64>().unwrap())
        .collect()
}

/// Truncate with defaults: left=70, right=25, dots=" ... ".
pub fn trunc_default(s: &str) -> String {
    trunc(s, 70, 25, " ... ")
}

/// All of string s if it fits; else left and right ends with dots in the middle.
pub fn trunc(s: &str, left: usize, right: usize, dots: &str) -> String {
    let char_count = s.len();

    if char_count <= left + right + dots.len() {
        s.to_string()
    } else {
        let start: String = s.chars().take(left).collect();
        let end: String = s.chars().skip(char_count - right).collect();
        format!("{}{}{}", start, dots, end)
    }
}
