use crate::day;

pub struct Day {}

impl day::Day for Day {
    fn part1(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let grid: Vec<Vec<char>> = input.lines().map(|s| s.chars().collect()).collect();
        let mut squares = 0;
        for i in 0..grid.len() - 1 {
            for j in 0..grid[0].len() - 1 {
                if grid[i][j] != '#' {
                    continue;
                }
                let mut square_size = 1;
                while i + square_size < grid.len() && j + square_size < grid[0].len() {
                    if grid[i + square_size][j] == '#'
                        && grid[i][j + square_size] == '#'
                        && grid[i + square_size][j + square_size] == '#'
                    {
                        squares += 1;
                    }
                    square_size += 1;
                }
            }
        }
        Ok(squares.to_string())
    }

    fn part2(&self, input: &str) -> Result<String, Box<dyn std::error::Error>> {
        let grid: Vec<Vec<char>> = input.lines().map(|s| s.chars().collect()).collect();
        let mut squares = 0;
        for _i in 0..grid.len() - 1 {
            for _j in 0..grid[0].len() - 1 {
                if grid[_i][_j] != '#' {
                    continue;
                }

                let i = _i as i32;
                let j = _j as i32;
                let mut square_size = 1;
                while i + square_size < grid.len() as i32 {
                    for shift in 0..square_size {
                        let (pt1_i, pt1_j) = (i + square_size - shift, j - shift);
                        let (pt2_i, pt2_j) = (i + shift, j + square_size - shift);
                        let pt3_shift = pt2_i - pt1_i;
                        let (pt3_i, pt3_j) = (i + square_size, j - pt3_shift);

                        let pts: [(i32, i32); 4] =
                            [(i, j), (pt1_i, pt1_j), (pt2_i, pt2_j), (pt3_i, pt3_j)];
                        if pts
                            .iter()
                            .find(|p| {
                                p.0 < 0
                                    || p.0 as usize >= grid.len()
                                    || p.1 < 0
                                    || p.1 as usize >= grid[0].len()
                                    || grid[p.0 as usize][p.1 as usize] != '#'
                            })
                            .is_none()
                        {
                            squares += 1;
                        }
                        // println!(
                        //     "sq {} sh {} [{}; {}] [{}; {}] [{}; {}] [{}; {}] valid: {}",
                        //     square_size,
                        //     shift,
                        //     i,
                        //     j,
                        //     pt1_i,
                        //     pt1_j,
                        //     pt2_i,
                        //     pt2_j,
                        //     pt3_i,
                        //     pt3_j,
                        //     valid
                        // );
                    }
                    square_size += 1
                }
            }
        }

        Ok(squares.to_string())
    }
}
