use advent::parse_default;

fn main() {
    let input: Vec<Vec<u8>> = parse_default(3, |s| s.bytes().map(|b| b - b'0').collect(), "\n");

    assert_eq!(solve(&input, 2), 17087);
    assert_eq!(solve(&input, 12), 169019504359949);
}

fn bank_number(batteries: &[u8], num_batteries: usize) -> u64 {
    let mut result = 0u64;
    let mut start = 0;

    for remaining in (1..=num_batteries).rev() {
        let end = batteries.len() - (remaining - 1);
        let (max_idx, &max_val) = batteries[start..end]
            .iter()
            .enumerate()
            .max_by_key(|&(i, &v)| (v, -(i as i64)))
            .unwrap();
        result = result * 10 + max_val as u64;
        start += max_idx + 1;
    }

    result
}

fn solve(input: &[Vec<u8>], num_batteries: usize) -> u64 {
    input
        .iter()
        .map(|batteries| bank_number(batteries, num_batteries))
        .sum()
}
