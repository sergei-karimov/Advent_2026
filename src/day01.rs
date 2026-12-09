use std::collections::HashMap;

pub const SAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

#[derive(Debug, PartialEq, Eq)]
pub enum Day01Error {
    InvalidId { line: usize, value: String },
    NotEnoughDistinctIds { found: usize },
    ProductOverflow,
}

fn increment_frequency(frequencies: &mut HashMap<u64, usize>, id: u64) {
    *frequencies.entry(id).or_insert(0) += 1;
}

pub fn part1(input: &str) -> Result<u64, Day01Error> {
    let mut frequencies: HashMap<u64, usize> = HashMap::new();

    for (index, line) in input.lines().enumerate() {
        let value = line.trim();
        if value.is_empty() {
            continue;
        }

        let id = value.parse::<u64>().map_err(|_| Day01Error::InvalidId {
            line: index + 1,
            value: value.to_owned(),
        })?;

        increment_frequency(&mut frequencies, id);
    }

    let mut ids_by_frequency: Vec<_> = frequencies.into_iter().collect();
    ids_by_frequency.sort_by(|(left_id, left_count), (right_id, right_count)| {
        right_count
            .cmp(left_count)
            .then_with(|| left_id.cmp(right_id))
    });

    if ids_by_frequency.len() < 3 {
        return Err(Day01Error::NotEnoughDistinctIds {
            found: ids_by_frequency.len(),
        });
    }

    let selected = &ids_by_frequency[..3];
    if selected.iter().any(|(id, _)| *id == 0) {
        return Ok(0);
    }

    selected.iter().try_fold(1_u64, |product, (id, _)| {
        product.checked_mul(*id).ok_or(Day01Error::ProductOverflow)
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{Day01Error, SAMPLE, increment_frequency, part1};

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

        increment_frequency(&mut frequencies, 7);

        assert_eq!(frequencies[&7], i32::MAX as usize + 1);
    }
}
