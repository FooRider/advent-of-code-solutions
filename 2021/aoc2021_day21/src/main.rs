type DieNumber = i64;

trait Die {
    fn roll(&mut self) -> DieNumber;
}

struct DeterministicDie {
    next: DieNumber,
    rolls: usize
}

impl DeterministicDie {
    fn new() -> Self {
        DeterministicDie { next: 1, rolls: 0 }
    }
}

impl Die for DeterministicDie {
    fn roll(&mut self) -> DieNumber {
        let result = self.next;
        self.next = (self.next % 100) + 1;
        self.rolls += 1;
        result
    }
}

fn main() {
    let p1 = part1(2, 10);
    println!("Part 1: {p1}");

    let p2 = part2(2, 10);
    println!("Part 2: {p2}");
}

fn part1(p1_position: u8, p2_position: u8) -> DieNumber {
    let mut dice = DeterministicDie::new();
    let (_, _, p1_score, p2_score) = simulate_game(p1_position, p2_position, 0, 0, &mut dice);
    let num_rolls = dice.rolls;

    let min_score = p1_score.min(p2_score);
    let result = min_score * (num_rolls as DieNumber);

    return result;

    fn simulate_game(
        p1_position: u8,
        p2_position: u8,
        p1_score: DieNumber,
        p2_score: DieNumber,
        dice: &mut DeterministicDie)
        -> (u8, u8, DieNumber, DieNumber) {
        if p1_score >= 1000 || p2_score >= 1000 {
            return (p1_position, p2_position, p1_score, p2_score);
        }

        let rolls = dice.roll() + dice.roll() + dice.roll();
        let p1_position = ((p1_position as DieNumber - 1 + rolls) % 10 + 1) as u8;
        let p1_score = p1_score + (p1_position as DieNumber);

        let (p2_position, p1_position, p2_score, p1_score) = simulate_game(p2_position, p1_position, p2_score, p1_score, dice);
        (p1_position, p2_position, p1_score, p2_score)
    }
}

fn part2(p1_position: u8, p2_position: u8) -> u64 {
    let (p1, p2) = simulate_game(p1_position, p2_position, 0, 0);
    return p1.max(p2);

    fn simulate_game(
        p1_position: u8,
        p2_position: u8,
        p1_score: usize,
        p2_score: usize)
    -> (u64, u64) {
        if p1_score >= 21 { return (1, 0); };
        if p2_score >= 21 { return (0, 1); };

        let mut p1_wins = 0u64;
        let mut p2_wins = 0u64;

        const THREE_ROLLS: [(u8, u64); 7] = [
            (3, 1),
            (4, 3),
            (5, 3 + 3),
            (6, 6 + 1),
            (7, 3 + 3),
            (8, 3),
            (9, 1)
        ];

        for (roll_value, multiplier) in THREE_ROLLS {
            let new_position = (p1_position + roll_value - 1) % 10 + 1;
            let (new_p2_wins, new_p1_wins) = simulate_game(p2_position, new_position, p2_score, p1_score + new_position as usize);
            p1_wins += new_p1_wins * multiplier;
            p2_wins += new_p2_wins * multiplier;
        }

        (p1_wins, p2_wins)
    }
}

#[cfg(test)]
mod test {
    use crate::{part1, part2, DeterministicDie, Die};

    #[test]
    fn test_deterministic_dice() {
        let mut die = DeterministicDie::new();

        let num = die.roll();
        assert_eq!(num, 1);
        let num = die.roll();
        assert_eq!(num, 2);
        let num = die.roll();
        assert_eq!(num, 3);
        let num = die.roll();
        assert_eq!(num, 4);
    }

    #[test]
    fn test_part1() {
        let res = part1(4, 8);
        assert_eq!(res, 739785);
    }

    #[test]
    fn test_part2() {
        let res = part2(4, 8);
        println!("Result: {}", res);
        assert_eq!(res, 444356092776315);
    }
}