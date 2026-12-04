use crate::day::Day;
use crate::utils::vec2d::Vec2d;

pub struct Day3 {
    rows: Vec<Vec<u8>>,
    max: Vec2d<i16>,
}

impl Day for Day3 {
    fn new(input: &str) -> Self {
        let rows: Vec<Vec<u8>> = input
            .lines()
            .enumerate()
            .map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .filter(|(_, c)| *c == '#')
                    .map(|(x, _)| x as u8)
                    .collect()
            })
            .collect();

        let max_x = input.find("\n").unwrap() - 1;
        let max_y = input.lines().count() - 1;
        let max = Vec2d {
            x: max_x as i16,
            y: max_y as i16,
        };

        Self { rows, max }
    }

    fn solve0(&self) -> i64 {
        //search for pairs in all rows
        let mut res: i64 = 0;
        for i in 0..self.rows.len() {
            let row = &self.rows[i];
            for (x, y) in (0..row.len()).flat_map(|x| (x + 1..row.len()).map(move |y| (x, y))) {
                let j = (row[y] - row[x]) as usize + i;
                if j >= self.rows.len() {
                    continue;
                }

                let row_d = &self.rows[j];
                if row_d.contains(&row[x]) && row_d.contains(&row[y]) {
                    res += 1;
                }
            }
        }

        res
    }

    fn solve1(&self) -> i64 {
        let mut res: i64 = 0;
        let pos: Vec<Vec2d<i16>> = self
            .rows
            .iter()
            .enumerate()
            .map(|(y, x)| {
                let y = y as i16;
                x.iter()
                    .map(|x| Vec2d::new(*x as i16, y))
                    .collect::<Vec<Vec2d<i16>>>()
            })
            .flatten()
            .collect();

        let max = self.max;
        let min = Vec2d::new(0, 0);
        for (a, b) in (0..pos.len()).flat_map(|x| (x + 1..pos.len()).map(move |y| (x, y))) {
            let a = pos[a];
            let b = pos[b];
            let mut rotated = (b - a).inverse();
            rotated.x = -rotated.x;
            for _ in 0..2 {
                let corner1 = a + rotated;
                let corner2 = b + rotated;
                rotated = -rotated; //for next iteration
                if corner1.out_of_bounds(min, max) || corner2.out_of_bounds(min, max) {
                    continue;
                }
                if !self.rows[corner1.y as usize].contains(&(corner1.x as u8)) {
                    continue;
                }
                if !self.rows[corner2.y as usize].contains(&(corner2.x as u8)) {
                    continue;
                }
                res += 1;
            }
        }
        res / 4
    }
}

fn factorial(n: i64) -> i64 {
    (1..=n).fold(1, |acc, x| acc * x)
}
