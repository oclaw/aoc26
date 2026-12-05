use std::error::Error;

use crate::day;

pub struct Day {}

struct Operation<'a> {
    op: &'a str,
    limit: usize,
}

#[derive(Debug, Clone)]
struct ApplyError;

impl std::fmt::Display for ApplyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Failed to apply operation")
    }
}

impl std::error::Error for ApplyError {}

impl Operation<'_> {
    fn new(s: &str, l: usize) -> Operation {
        Operation { op: s, limit: l }
    }

    fn apply(&self, acc: i32) -> Result<i32, ApplyError> {
        println!("apply [{}]: {}", self.op, acc);
        let first = self.op.chars().next().ok_or(ApplyError)?;
        let ret = match first {
            '0'..='9' => {
                if let Ok(number) = self.op.parse::<i32>() {
                    Ok(format!("{}{}", acc, number).parse::<i32>().unwrap())
                } else {
                    let (from, to) = self.op.split_once("->").ok_or(ApplyError)?;
                    acc.to_string()
                        .replace(from, to)
                        .parse::<i32>()
                        .map_err(|_| ApplyError)
                }
            }
            '*' => {
                let num = self.op[1..].parse::<i32>().map_err(|_| ApplyError)?;
                Ok(acc * num)
            }
            '/' => {
                let num = self.op[1..].parse::<i32>().map_err(|_| ApplyError)?;
                Ok(acc / num)
            }
            'o' => {
                // oct
                format!("{:o}", acc).parse::<i32>().map_err(|_| ApplyError)
            }
            'b' => {
                //bksp
                Ok(acc / 10)
            }
            _ => Err(ApplyError),
        }?;

        if self.limit > 0 && ret.to_string().len() > self.limit {
            Ok(acc)
        } else {
            Ok(ret)
        }
    }
}

impl day::Day for Day {
    fn part1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let mut ops: Vec<Operation> = vec![];
        input
            .split_whitespace()
            .for_each(|f| ops.push(Operation::new(&f[1..f.len() - 1], 0)));

        // let mut starts: Vec<usize> = vec![];
        // for i in 0..ops.len() {
        //     let init = ops[i].apply(0)?;
        //     if init != 0 {
        //         starts.push(i);
        //     }
        // }
        // println!("starts {:?}", starts);

        let mut set: std::collections::HashSet<i32> = std::collections::HashSet::new();
        set.insert(0);
        for max_depth in 1..=3 {
            for i in 0..ops.len() {
                press(&mut set, &ops, i, 0, 0, max_depth);
            }
        }

        println!("{:?}", set);

        let ret = set.iter().sum::<i32>();

        Ok(ret.to_string())
    }

    fn part2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        Ok(String::from("not implemented"))
    }
}

fn press(
    state: &mut std::collections::HashSet<i32>,
    ops: &Vec<Operation>,
    cur_op: usize,
    acc: i32,
    depth: usize,
    max_depth: usize,
) {
    if depth >= max_depth {
        return;
    }
    let applied = ops[cur_op].apply(acc).unwrap();
    println!("{acc} => {applied}");
    state.insert(applied);
    for i in 0..ops.len() {
        press(state, ops, i, applied, depth + 1, max_depth);
    }
}
