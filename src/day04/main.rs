use std::collections::HashSet;

use itertools::Itertools;

fn compatible(a: &[u8], b: &[u8]) -> bool {
    for (&other, &letter) in a.iter().zip(b) {
        if other != letter && other != b'?' && letter != b'?' {
            return false;
        }
    }

    true
}

fn shortest(program: &String) -> u32 {
    for size in 1..program.len() + 1 {
        let chunks: HashSet<&[u8]> = program
            .as_bytes()
            .chunks(size)
            .filter(|chunk| !chunk.iter().all(|&letter| letter == b'?'))
            .collect();

        if chunks
            .iter()
            .array_combinations()
            .all(|[a, b]| compatible(a, b))
        {
            return size as u32;
        }
    }

    0
}

fn main() {
    let content = include_str!("input.txt");
    let p1: u32 = content
        .trim()
        .lines()
        .map(|line| shortest(&String::from(line)))
        .sum();

    let p2: u32 = shortest(&content.trim().replace(['\n', '\r'], ""));

    println!("{p1}");
    println!("{p2}");
}
