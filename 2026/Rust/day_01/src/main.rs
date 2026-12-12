use std::collections::HashMap;

fn main() {
    let mut count = HashMap::new();
    let input = include_str!("../../../input/01");

    for n in input.lines().map(|n| n.parse::<i32>().unwrap()) {
        let entry = count.entry(n).or_insert(0);
        *entry += 1;
    }

    let mut count_sorted: Vec<_> = count.iter().collect();
    count_sorted.sort_unstable_by_key(|a| a.1);

    let p1: i32 = count_sorted.iter().rev().take(3).map(|&(n, _)| n).product();
    println!("Part 1: {p1}");

    let p2: i32 = count_sorted.iter().take(3).map(|&(n, _)| n).product();
    println!("Part 2: {p2}");
}
