use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("input.txt")
        .expect("failed to read input.txt");

    let mut counts = count_ids(&input);
    counts.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));

    let top_three = &counts[..counts.len().min(3)];
    for &(id, count) in top_three {
        println!("{id} => {count}");
    }
    let part1: u64 = top_three.iter().map(|&(id, _)| id as u64).product();
    println!("part 1 answer is {part1}");

    let bottom_three: Vec<_> = counts.iter().rev().take(3).copied().collect();
    for &(id, count) in &bottom_three {
        println!("{id} => {count}");
    }
    let part2: u64 = bottom_three.iter().map(|&(id, _)| id as u64).product();
    println!("part 2 answer is {part2}");
}

fn count_ids(input: &str) -> Vec<(u32, u32)> {
    let mut ids = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id: u32 = line.parse().expect("invalid u32 in input");
        *ids.entry(id).or_insert(0) += 1;
    }
    ids.into_iter().collect()
}
