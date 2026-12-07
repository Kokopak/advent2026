use std::collections::HashSet;

use itertools::Itertools;

#[derive(Eq, Hash, PartialEq, Debug, Clone, Copy)]
struct Coord {
    row: u32,
    col: u32,
}

fn offset(c: &Coord, dr: i32, dc: i32) -> Option<Coord> {
    Some(Coord {
        row: c.row.checked_add_signed(dr)?,
        col: c.col.checked_add_signed(dc)?,
    })
}

fn main() {
    let grid = include_str!("input.txt").trim();

    let trees: HashSet<Coord> = grid
        .lines()
        .enumerate()
        .flat_map(|(irow, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, char)| *char == '#')
                .map(move |(icol, _)| Coord {
                    row: irow as u32,
                    col: icol as u32,
                })
        })
        .collect();

    let is_tree = |coord: &Coord| trees.contains(coord);

    let mut p1 = 0;
    let mut p2 = 0;

    for [a, b] in trees.iter().array_combinations::<2>() {
        let dr = b.row as i32 - a.row as i32;
        let dc = b.col as i32 - a.col as i32;

        for (rr, rc) in [(-dc, dr), (dc, -dr)] {
            if let (Some(c), Some(d)) = (offset(b, rr, rc), offset(a, rr, rc))
                && is_tree(&c)
                && is_tree(&d)
            {
                if dr == 0 || dc == 0 {
                    p1 += 1;
                }
                p2 += 1;
            }
        }
    }

    let p1 = p1 / 4;
    let p2 = p2 / 4;

    println!("{p1}");
    println!("{p2}");
}
