use advent::{grid_to_hash, grid_to_hash_default, parse, positive_ints, trunc};
use num::Complex;
use std::collections::HashSet;

#[test]
fn test_grid_to_hash() {
    // ..#...#.
    // ...#....
    // .#.....#
    // ##...#..
    let lines = vec!["..#...#.", "...#....", ".#.....#", "##...#.."];
    let hsh = grid_to_hash_default(&lines);
    let st: HashSet<Complex<i32>> = hsh.keys().copied().collect();

    assert_eq!(st.len(), 32); // entire 8 x 4 grid
    assert!(st.contains(&Complex::new(2, 2)));
    assert!(hsh[&Complex::new(3, 1)] == '#');

    let hsh = grid_to_hash(&lines, |col| col == '#', |c| c, |_| true, |s| s.to_string());
    let keys = hsh.keys();

    assert_eq!(keys.len(), 8);
    assert!(hsh.contains_key(&Complex::new(1, 2)));
    assert!(!hsh.contains_key(&Complex::new(2, 1)));
}

#[test]
fn test_parse_lines() {
    let lines = parse(1, |s| s.to_string(), "\n", None, true, "tests");
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0], "95228   20832");
}

#[test]
fn test_parse_sections() {
    let sections = parse(5, |s| s.to_string(), "\n\n", None, true, "tests");
    assert_eq!(sections.len(), 2);
}

#[test]
fn test_positive_ints() {
    assert_eq!(positive_ints("11-22, 3247/90"), vec![11, 22, 3247, 90]);
}

#[test]
fn test_trunc_long() {
    assert_eq!(trunc("beginning to the end", 3, 3, " ... "), "beg ... end");
}

#[test]
fn test_trunc_short() {
    assert_eq!(trunc("hello", 70, 25, " ... "), "hello");
}
