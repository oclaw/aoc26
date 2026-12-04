use crate::day;

pub struct Day {}

const PATTERN: &str = "roygbv";

impl day::Day for Day {
    fn part1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let mut distance: u32 = 0;
        let mut cur_idx = 0;

        input.chars().filter(|c| c.is_alphabetic()).for_each(|c| {
            let next_pos = c;
            let mut steps = 1;
            cur_idx = (cur_idx + 1) % PATTERN.len();
            while PATTERN.chars().nth(cur_idx).unwrap() != next_pos {
                cur_idx = (cur_idx + 1) % PATTERN.len();
                steps += 1;
            }
            distance += steps;
        });
        Ok(distance.to_string())
    }

    fn part2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let mut counts: [usize; 256] = [0; 256]; // freq table
        input
            .chars()
            .filter(|c| c.is_alphabetic())
            .map(|c| c as usize)
            .for_each(|c| counts[c] += 1);

        let mut cur_idx = 0;
        let mut distance = 0;
        for _ in 1..input.len() {
            let mut best_fit_idx = cur_idx;
            let mut best_fit_val = PATTERN.chars().nth(cur_idx).unwrap();
            let mut steps = 0;
            while counts[best_fit_val as usize] == 0 {
                best_fit_idx = if best_fit_idx == 0 {
                    PATTERN.len() - 1
                } else {
                    best_fit_idx - 1
                };
                best_fit_val = PATTERN.chars().nth(best_fit_idx).unwrap();
                steps += 1;
            }
            steps = PATTERN.len() - steps; // we are going backwards
            distance += steps;
            cur_idx = best_fit_idx;
            counts[best_fit_val as usize] -= 1;
        }

        Ok(distance.to_string())
    }
}
