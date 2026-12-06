use std::cmp::Reverse;

use itertools::Itertools;

fn main() {
    let input = include_str!("input.txt");

    let sorted: Vec<i64> = input
        .lines()
        .map(|line| line.parse::<i64>().unwrap())
        .counts()
        .into_iter()
        .sorted_by_key(|&(value, count)| (Reverse(count), value))
        .map(|(value, _count)| value)
        .collect();

    let p1: i64 = sorted.iter().take(3).product();
    let p2: i64 = sorted.iter().rev().take(3).product();

    println!("{p1}");
    println!("{p2}");
}
