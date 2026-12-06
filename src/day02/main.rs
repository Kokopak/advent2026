use itertools::Itertools;

const COLORS: &str = "roygbv";

fn apply_program(program: &str) -> i32 {
    program.chars().fold(0, |acc, color| {
        let pos = COLORS.find(color).unwrap() as i32;
        acc + (pos - acc - 1).rem_euclid(6) + 1
    })
}

fn main() {
    let program = include_str!("input.txt").trim();

    let p1 = apply_program(program);

    let order = "rvbgyo";
    let sorted: String = program
        .chars()
        .sorted_by_key(|&c| order.find(c).unwrap())
        .collect();

    let p2 = apply_program(&sorted);

    println!("{p1}");
    println!("{p2}");
}
