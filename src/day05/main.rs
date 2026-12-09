use std::collections::HashSet;

#[derive(Debug, Clone)]
enum Command {
    Append(String),
    Multiply(i64),
    Divide(i64),
    Replace(String, String),
    Oct,
    Backspace,
}

impl Command {
    fn execute(&self, current_value: i64) -> i64 {
        match self {
            Command::Append(a) if current_value == 0 => a.parse().unwrap(),
            Command::Append(a) => format!("{current_value}{a}").parse().unwrap(),
            Command::Multiply(a) => current_value * a,
            Command::Divide(a) => current_value.div_euclid(*a),
            Command::Replace(a, b) => current_value.to_string().replace(a, b).parse().unwrap(),
            Command::Oct => format!("{current_value:o}").parse().unwrap(),
            Command::Backspace => current_value / 10,
        }
    }
}

fn explore(
    buttons: &[Command],
    value: i64,
    values: &mut HashSet<i64>,
    p1: bool,
    nb_press: u32,
) -> i64 {
    if p1 && nb_press == 4 {
        return 0;
    }

    if !p1 && (value.to_string().len() > 4 || values.contains(&value)) {
        return 0;
    }

    let v = if values.insert(value) { value } else { 0 };

    v + buttons
        .iter()
        .map(|button| explore(buttons, button.execute(value), values, p1, nb_press + 1))
        .sum::<i64>()
}

fn main() {
    let buttons: Vec<Command> = include_str!("input.txt")
        .split_whitespace()
        .map(|c| c.trim_start_matches('[').trim_end_matches(']'))
        .map(|c| match c {
            "oct" => Command::Oct,
            "bksp" => Command::Backspace,
            _ => {
                if let Some(a) = c.strip_prefix('*') {
                    Command::Multiply(a.parse().unwrap())
                } else if let Some(a) = c.strip_prefix('/') {
                    Command::Divide(a.parse().unwrap())
                } else if let Some((a, b)) = c.split_once("->") {
                    Command::Replace(a.to_string(), b.to_string())
                } else {
                    Command::Append(c.to_string())
                }
            }
        })
        .collect();

    let p1 = explore(&buttons, 0, &mut HashSet::new(), true, 0);
    let p2 = explore(&buttons, 0, &mut HashSet::new(), false, 0);

    println!("{p1}");
    println!("{p2}");
}
