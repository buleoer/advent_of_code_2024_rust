use std::fs;
use std::path::Path;
use std::str::FromStr;

use crate::error::Error;

struct Input{
    list1: Vec<u32>,
    list2: Vec<u32>,
}

impl FromStr for Input {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(parser::parse(s)?)
    }
}

pub fn run<P: AsRef<Path>>(input: P) -> Result<(u32, u32), Error> {
    let input = fs::read_to_string(input)?;
    let mut input: Input = input.parse()?;
    
    input.list1.sort();
    input.list2.sort();
    
    Ok((
        get_part1(&input),
        get_part2(&input)
    ))
}

fn get_part1(input: &Input) -> u32 {
    input.list1.iter().zip(
        input.list2.iter()
    )
    .fold(
        0u32,
        |acc, (a, b)| acc + a.abs_diff(*b) as u32
    )
}

fn get_part2(input: &Input) -> u32 {
    let count_by_value = get_element_count(&input.list2);
    let mut pointer_list2 = 0usize;
    let mut result = 0u32;
    for v in &input.list1 {
        while (pointer_list2 < count_by_value.len()) && (count_by_value[pointer_list2].0 < *v) {
            pointer_list2 += 1;
        }
        if pointer_list2 == count_by_value.len() {
            break;
        }
        if count_by_value[pointer_list2].0 == *v {
            result += v * count_by_value[pointer_list2].1 as u32;
        }
    }
    result
}


fn get_element_count(list: &Vec<u32>) -> Vec<(u32, u32)> {
    let mut result = Vec::new();
    let mut current_value = 0u32;
    let mut current_count = 0u32;
    list.iter().for_each(
        |val| {
            if *val == current_value {
                current_count += 1;
            } else {
                if current_value != 0 {
                    result.push((current_value, current_count));
                }
                current_value = *val;
                current_count = 1;
            }
        }
    );
    result.push((current_value, current_count));
    result
}


mod parser {
    use nom::{Finish, IResult, Parser};
    use nom::character::complete::{u32, space1, line_ending};
    use nom::multi::fold_many1;
    use nom::combinator::{all_consuming, map};

    use super::{Input, Error};

    fn parse_line(input: &str) -> IResult<&str, (u32, u32)> {
        map(
            (u32, space1, u32, line_ending),
            |(a, _, b, _)| (a, b)
        ).parse(input)
    }

    fn parse_all(input: &str) -> IResult<&str, (Vec<u32>, Vec<u32>)> {
        fold_many1(
            parse_line,
            ||(Vec::new(), Vec::new()),
            |mut acc, (a, b)| {
                acc.0.push(a);
                acc.1.push(b);
                acc
            }
        ).parse(input)
    }

    pub(super) fn parse(input: &str) -> Result<Input, Error> {
        Ok(
            all_consuming(
                parse_all
            ).parse(input)
            .finish()
            .map_err(|e| {
                nom::error::Error::new(e.input.to_owned(), e.code)
            })
            .and_then(|(_, result)| Ok(Input{list1: result.0, list2: result.1}))?
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_parse_line() {
            assert_eq!(
                parse_line("3   4\n"),
                Ok(("", (3, 4)))
            );
        }

        #[test]
        fn test_parse() {
            let input = "3   4\n\
                        4   3\n\
                        2   5\n\
                        1   3\n\
                        3   9\n\
                        3   3\n";
            let res = parse(input).unwrap();
            assert_eq!(res.list1, vec![3, 4, 2, 1, 3, 3]);
            assert_eq!(res.list2, vec![4, 3, 5, 3, 9, 3]);
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn test_get_element_count() {
        let input = vec![1, 1, 2, 2, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 5];
        assert_eq!(
            super::get_element_count(&input),
            vec![(1, 2), (2, 2), (3, 3), (4, 4), (5, 5)]
        );
    }

    #[test]
    fn test() {
        assert_eq!(
            super::run("input_test/day1.txt").unwrap(),
            (11, 31)
        );
    }
}
