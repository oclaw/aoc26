use crate::day;
use std::collections::HashMap;

pub struct Day {}

type FreqTableElem<T> = (T, usize);

impl day::Day for Day {
    fn part1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let mut table: HashMap<i32, usize> = HashMap::new();
        let mut most_frequent: [FreqTableElem<i32>; 3] = [(0, 0); 3];

        for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let value: i32 = line.parse()?;
            let freq_tbl_entry = table.entry(value).or_insert(0);
            *freq_tbl_entry += 1;

            let replace = most_frequent
                .iter_mut()
                .find(|x| x.0 == value || x.1 < *freq_tbl_entry);
            if let Some(replace) = replace {
                *replace = (value, *freq_tbl_entry);
            }
        }

        let result: i32 = most_frequent.into_iter().map(|(v, _f)| v).product();
        Ok(result.to_string())
    }

    fn part2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let mut table: HashMap<i32, usize> = HashMap::new();
        let mut least_frequent: [FreqTableElem<i32>; 3] = [(0, 0x1FFFFFFF); 3];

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

        let result: i32 = least_frequent.into_iter().map(|(v, _f)| v).product();
        Ok(result.to_string())
    }
}
