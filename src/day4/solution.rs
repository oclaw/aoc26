use std::error::Error;

use crate::day;

pub struct Day {}

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

impl day::Day for Day {
    fn part1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let mut acc = 0;
        input.lines().map(str::trim).for_each(|line| {
            let mut prefix: Vec<char> = vec![];
            println!("\nline: {}", line);
            let ret = find_min_prefix(line, 0, &mut prefix, line.len());

            println!(
                "\nline (len {}): {} prefix_len {}",
                line.len(),
                line,
                ret.unwrap_or(0xFFFFFFFF)
            );

            acc += ret.unwrap()
        });
        Ok(acc.to_string())
    }

    fn part2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        // Ok(String::from("not implemented"))
        let mut vp: Vec<char> = vec![];
        let vs = input
            .lines()
            .map(str::trim)
            .flat_map(|vc| vc.chars())
            .collect::<String>();
        println!("line (len {}): {}", vs.len(), vs);

        let ret = find_min_prefix(vs.as_str(), 0, &mut vp, vs.len()).unwrap();

        Ok(ret.to_string())
    }
}

fn prefix_fits(ln: &str, prefix: &[char]) -> bool {
    if prefix.is_empty() {
        return false;
    }

    // println!("{}, prefix {:?}", ln, prefix);

    let mut pfix_iter = 0;
    for i in 0..ln.len() {
        let ch = ln.chars().nth(i).unwrap();
        if ch != '?' && ch != prefix[pfix_iter] {
            return false;
        }
        pfix_iter = (pfix_iter + 1) % prefix.len();
    }
    true
}

fn find_min_prefix(
    line: &str,
    offset: usize,
    prefix: &mut Vec<char>,
    limit: usize,
) -> Option<usize> {
    println!(
        "line len: {}, offset: {}, prefix: {}, limit {}",
        line.len(),
        offset,
        prefix.iter().collect::<String>(),
        limit
    );

    if limit < prefix.len() {
        // println!("early exit");
        return None;
    }

    if prefix_fits(line, prefix) {
        // println!(
        //     "prefix of len {} fits for line {} (len {})",
        //     prefix.len(),
        //     line,
        //     line.len()
        // );
        return Some(prefix.len());
    }
    if offset >= line.len() {
        return Some(prefix.len()); // ?
    }

    let ch = line.chars().nth(offset).unwrap();
    if ch != '?' {
        prefix.push(ch);
        let ret = find_min_prefix(line, offset + 1, prefix, limit);
        prefix.pop();
        ret
    } else {
        // println!("?");
        let mut try_limit = prefix.len() + 1;

        // while try_limit < limit {
        while try_limit <= limit {
            if try_limit > 16 {
                return None;
            }
            println!("try prefix size {}", try_limit);
            for insert in COLORS {
                prefix.push(insert);
                let ret = find_min_prefix(line, offset + 1, prefix, try_limit);
                if ret.is_some() {
                    return ret;
                }
                prefix.pop();
            }
            try_limit += 1
        }
        // println!("no prefix :(");
        None
    }
}
