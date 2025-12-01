use anyhow::{Context, Result, bail};
use std::{fs, str::FromStr};

fn main() -> Result<()> {
    let input = fs::read_to_string("input").context("File should read correctly")?;
    let turns: Vec<Turn> = input.lines().map(str::parse).collect::<Result<_>>()?;

    println!("Part 1");
    part1(50, &turns);
    println!("Part 2");
    part2(50, &turns);
    Ok(())
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy)]
struct Turn {
    pub direction: Direction,
    pub clicks: i32,
}

struct TurnResult {
    pub position: i32,
    pub times_past_zero: i32,
    pub history: Vec<CheckedTurn>,
}

#[derive(Debug)]
struct CheckedTurn {
    from: i32,
    to: i32,
}

impl FromStr for Turn {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let (left, right) = s
            .split_at_checked(1)
            .context("Line must be at least 2 chars")?;

        let direction = match left {
            "R" => Direction::Right,
            "L" => Direction::Left,
            _ => bail!("Invalid start to line: '{left}'"),
        };

        let steps = right.parse()?;

        Ok(Turn {
            direction,
            clicks: steps,
        })
    }
}

fn turn_dial(starting_position: i32, turn: Turn) -> TurnResult {
    let mut result = match turn.direction {
        Direction::Left => turn_left(starting_position, turn.clicks),
        Direction::Right => turn_right(starting_position, turn.clicks),
    };

    if result.position == 0 {
        result.times_past_zero += 1;
    }

    result
}

fn turn_right(starting_position: i32, steps: i32) -> TurnResult {
    let mut position = starting_position + steps;
    let mut times_past_zero = if starting_position == 0 { -1 } else { 0 };
    let mut history = vec![CheckedTurn {
        from: starting_position,
        to: position,
    }];
    while !(0..=99).contains(&position) {
        if position > 99 {
            let starty = position;
            position -= 100;
            if position != 0 {
                times_past_zero += 1;
            }
            history.push(CheckedTurn {
                from: starty,
                to: position,
            });
        }
    }
    times_past_zero = if times_past_zero < 0 {
        0
    } else {
        times_past_zero
    };
    TurnResult {
        position,
        times_past_zero,
        history,
    }
}

fn turn_left(starting_position: i32, steps: i32) -> TurnResult {
    let mut position = starting_position - steps;
    let mut times_past_zero = if starting_position == 0 { -1 } else { 0 };
    let mut history = vec![CheckedTurn {
        from: starting_position,
        to: position,
    }];

    while !(0..=99).contains(&position) {
        if position < 0 {
            let starty = position;
            position += 100;
            if position != 0 {
                times_past_zero += 1;
            }
            history.push(CheckedTurn {
                from: starty,
                to: position,
            });
        }
    }

    times_past_zero = if times_past_zero < 0 {
        0
    } else {
        times_past_zero
    };

    TurnResult {
        position,
        times_past_zero,
        history,
    }
}

fn part1(starting_position: i32, turns: &[Turn]) -> i32 {
    let mut position = starting_position;
    let mut times_zero = 0;
    for &turn in turns {
        position = turn_dial(position, turn).position;
        if position == 0 {
            times_zero += 1;
        }
    }
    println!("Position: {position}, Times zero: {times_zero}");
    times_zero
}
fn part2(starting_position: i32, turns: &[Turn]) -> i32 {
    let mut position = starting_position;
    let mut times_past_zero = 0;
    let mut history = vec![];
    for &turn in turns {
        let mut result = turn_dial(position, turn);
        position = result.position;
        times_past_zero += result.times_past_zero;
        history.append(&mut result.history);
    }

    let mut flat_history = vec![50];
    for turn in history {
        let from = turn.from;
        let to = turn.to;
        if from != 100 && !(from == 0 && to < 0) {
            flat_history.push(to);
        }
    }

    let zeros = flat_history
        .iter()
        .map(|&t| if (0..=99).contains(&t) { t } else { 0 })
        .filter(|&t| t == 0)
        .count();
    println!("Zeros: {zeros}");

    println!("Position: {position}, Times past zero: {times_past_zero}");
    times_past_zero
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let turns: Vec<Turn> = fs::read_to_string("example")
            .unwrap()
            .lines()
            .map(str::parse)
            .collect::<Result<_>>()
            .unwrap();

        let p1 = part1(50, &turns);
        assert_eq!(p1, 3);
    }

    #[test]
    fn test_part2() {
        let turns: Vec<Turn> = fs::read_to_string("example")
            .unwrap()
            .lines()
            .map(str::parse)
            .collect::<Result<_>>()
            .unwrap();

        let p2 = part2(50, &turns);
        assert_eq!(p2, 6);
    }

    #[test]
    fn edge_case1() {
        let turns: Vec<Turn> = ["L50", "L5", "R6"]
            .iter()
            .map(|s| s.parse())
            .collect::<Result<_>>()
            .unwrap();

        let p2 = part2(50, &turns);
        assert_eq!(p2, 2);
    }

    #[test]
    fn edge_case2() {
        let turns: Vec<Turn> = ["R50", "L1", "R1"]
            .iter()
            .map(|s| s.parse())
            .collect::<Result<_>>()
            .unwrap();

        let p2 = part2(50, &turns);
        assert_eq!(p2, 2);
    }
}
