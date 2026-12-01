use crate::day;
use std::collections::HashMap;

pub struct Day {}

type Pair<T> = (T, T);

impl day::Day for Day {
    fn part1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let mut table: HashMap<i32, i32> = HashMap::new();
        let mut most_frequent: [Pair<i32>; 3] = [(0, 0); 3];

        input
            .split("\n")
            .filter(|line| !line.is_empty())
            .for_each(|line| {
                let value: i32 = line.parse().expect("failed to parse number");
                let entry = table.entry(value).or_insert(0);
                *entry += 1;

                for ent in most_frequent.iter_mut() {
                    if ent.1 < *entry {
                        *ent = (value, *entry);
                        break;
                    }
                }
            });

        let mut result: i32 = 1;
        most_frequent.iter().for_each(|entry| result *= entry.0);
        Ok(format!("{}", result))
    }

    fn part2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let mut table: HashMap<i32, i32> = HashMap::new();
        let mut least_frequent: [Pair<i32>; 3] = [(0, 0x1FFFFFFF); 3];

        input
            .split("\n")
            .filter(|line| !line.is_empty())
            .for_each(|line| {
                let entry = table
                    .entry(line.parse().expect("failed to parse number"))
                    .or_insert(0);
                *entry += 1;
            });
        table.iter().for_each(|entry| {
            let max_stored = least_frequent.iter_mut().max_by_key(|x| x.1).unwrap();
            if max_stored.1 > *entry.1 {
                *max_stored = (*entry.0, *entry.1);
            }
        });

        let mut result: i32 = 1;
        least_frequent.iter().for_each(|entry| result *= entry.0);

        Ok(format!("{}", result))
    }
}
