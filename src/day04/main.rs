fn shortest(program: &str) -> u32 {
    for size in 1..=program.len() {
        let mut pattern = vec![b'?'; size];

        let mut work = true;

        for (i, l) in program.bytes().enumerate() {
            if pattern[i % size] == b'?' {
                pattern[i % size] = l;
            }

            if l != pattern[i % size] && l != b'?' {
                work = false;
                break;
            }

        }

        if work {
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
        .map(|line| shortest(line))
        .sum();

    let p2: u32 = shortest(&content.trim().replace(['\n', '\r'], ""));

    println!("{p1}");
    println!("{p2}");
}
