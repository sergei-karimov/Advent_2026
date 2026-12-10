use std::collections::HashMap;
use crate::day02;

pub const SAMPLE: &str = "";

#[derive(Debug, PartialEq, Eq)]
pub enum Day01Error {
    InvalidId { line: usize, value: String },
    NotEnoughDistinctIds { found: usize },
    ProductOverflow,
}

pub fn part1(input: &str) -> Result<u64, Day01Error> {
    Result::Ok(0)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{Day01Error, SAMPLE, part1};

    #[test]
    fn solves_official_example() {
        assert_eq!(part1(SAMPLE), Ok(186_276));
    }

    #[test]
    fn ignores_blank_lines() {
        assert_eq!(part1("1\n\n1\n  \n2\n3\n"), Ok(6));
    }

    #[test]
    fn reports_invalid_id_and_its_line() {
        assert_eq!(
            part1("1\noops\n2\n3"),
            Err(Day01Error::InvalidId {
                line: 2,
                value: "oops".to_owned(),
            })
        );
    }

    #[test]
    fn requires_three_distinct_ids() {
        assert_eq!(
            part1("1\n1\n2"),
            Err(Day01Error::NotEnoughDistinctIds { found: 2 })
        );
    }

    #[test]
    fn breaks_frequency_ties_by_ascending_id() {
        assert_eq!(part1("5\n4\n3\n2"), Ok(24));
    }

    #[test]
    fn reports_product_overflow() {
        let input = "18446744073709551615
18446744073709551615
2
2
3
3";

        assert_eq!(part1(input), Err(Day01Error::ProductOverflow));
    }

    #[test]
    fn returns_zero_when_zero_is_among_the_selected_ids() {
        let input = "18446744073709551615
18446744073709551615
2
2
0";

        assert_eq!(part1(input), Ok(0));
    }

    #[test]
    fn frequency_count_can_exceed_i32_max() {
        let mut frequencies = HashMap::from([(7, i32::MAX as usize)]);

        assert_eq!(frequencies[&7], i32::MAX as usize + 1);
    }
}