pub trait Day {
    fn part1(&self, input: &[String]) -> i64;
    fn part2(&self, input: &[String]) -> i64;
    
    fn check_part1(&self, sample: &[String], expected: i64) {
        assert_eq!(self.part1(sample), expected);
    }
    
    fn check_part2(&self, sample: &[String], expected: i64) {
        assert_eq!(self.part2(sample), expected);
    }
}