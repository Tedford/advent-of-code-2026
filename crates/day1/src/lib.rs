use std::cmp::Reverse;
use aoc::parsers::to_hash;

pub struct Day1;



impl aoc::Day for Day1 {
    fn part1(&self, input: &[String]) -> i64 {
        let mut values: Vec<(i64,i32)> = to_hash::<i64, i32>(&input).into_iter().collect();
        values.sort_unstable_by_key( |&(_,count)| Reverse(count));
        values[0..3].iter().map(|(key,_)| key).fold(1, |acc, value| acc * value)
    }

    fn part2(&self, input: &[String]) -> i64 {
        let mut values: Vec<(i64,i32)> = to_hash::<i64, i32>(&input).into_iter().collect();
        values.sort_unstable_by_key( |&(_,count)| count);
        values[0..3].iter().map(|(key,_)| key).fold(1, |acc, value| acc * value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc::Day;

    fn get_sample() -> Vec<String> {
        include_str!("sample.dat")
            .lines()
            .map(|line| line.to_string())
            .collect()
    }

    #[test]
    fn sample_part1_valid() {
        Day1.check_part1(&get_sample(), 186276);
    }

    #[test]
    fn sample_part2_valid() {
        Day1.check_part2(&get_sample(), 193050);
    }
}
