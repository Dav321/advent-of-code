use crate::day::Day;

pub struct Day3 {
    rows: Vec<Vec<u8>>,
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

        Self { rows }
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
        0
    }
}

fn factorial(n: i64) -> i64 {
    (1..=n).fold(1, |acc, x| acc * x)
}
