use std::fs;
use std::path::Path;
use std::str::FromStr;

use itertools::Itertools;

use crate::error::Error;
use crate::utils::SkipItemIterator;


struct Input (Vec<Vec<u32>>);

impl FromStr for Input {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(parser::parse(s)?)
    }
}

#[derive(Debug, PartialEq)]
enum Safe {
    Safe,
    Unsafe(usize),  // position of unsafe element
}

pub fn run<P: AsRef<Path>>(input: P) -> Result<(u32, u32), Error> {
    let input = fs::read_to_string(input)?;
    let input: Input = input.parse()?;

    Ok((
        get_part1(&input)?,
        get_part2(&input)?,
    ))
}

fn get_part1(input: &Input) -> Result<u32, Error> {
    let mut count_safe = 0u32;
    for v in input.0.iter() {
        if is_safe(&v, None)? == Safe::Safe {
            count_safe += 1;
        }
    }
    Ok(count_safe)
}

fn get_part2(input: &Input) -> Result<u32, Error> {
    let mut count_safe = 0u32;
    for v in input.0.iter() {
        if is_safe_2(&v)? {
            count_safe += 1;
        }
    }
    Ok(count_safe)
}


/// Check if a vector is safe according to the rules
fn is_safe<'a>(v: &Vec<u32>, skip_item: Option<usize>) -> Result<Safe, Error> {
    match skip_item {
        Some(skip) => is_safe_i(v.iter().skip_item(skip)),
        None => is_safe_i(v.iter()),
    }
}

fn is_safe_i<'a>(i: impl Iterator<Item = &'a u32>) -> Result<Safe, Error> {
    let mut iter_w = i.tuple_windows::<(_, _)>().enumerate();

    let (_, (a, b)) = iter_w.next().ok_or(Error::InvalidInput)?;
    if (a == b) || (a.abs_diff(*b) > 3) {
        return Ok(Safe::Unsafe(0));
    }

    let increasing = a < b;
    for (i, (a, b)) in iter_w {
        if (a == b)
            || (a.abs_diff(*b) > 3)
            || (increasing && (a > b))
            || (!increasing && (a < b)) {
            return Ok(Safe::Unsafe(i));
        }
    }

    Ok(Safe::Safe)
}

fn is_safe_2<'a>(v: &Vec<u32>) -> Result<bool, Error> {
    match is_safe(&v, None)? {
        Safe::Safe => Ok(true),
        Safe::Unsafe(pos) => {
            match pos {
                0 => Ok(
                    is_safe(&v, Some(0))? == Safe::Safe
                    || is_safe(&v, Some(1))? == Safe::Safe
                ),
                _ => Ok(
                    is_safe(&v, Some(pos + 1))? == Safe::Safe
                    || is_safe(&v, Some(pos))? == Safe::Safe
                    || is_safe(&v, Some(pos - 1))? == Safe::Safe
                ),
            }
        }
    }
}



mod parser {

    use nom::combinator::all_consuming;
    use nom::{Finish, IResult, Parser};
    use nom::multi::{many1, separated_list1};
    use nom::character::complete::{u32, space1, line_ending};
    use nom::sequence::terminated;

    use super::{Input, Error};

    fn parse_line(input: &str) -> IResult<&str, Vec<u32>> {
        terminated(
            separated_list1(
                space1,
                u32
            ),
            line_ending
        ).parse(input)
    }

    fn parse_all(input: &str) -> IResult<&str, Vec<Vec<u32>>> {
        many1(
            parse_line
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
            .and_then(|(_, result)| Ok(Input(result)))?
        )
    }

    #[cfg(test)]
    mod tests {

        #[test]
        fn test_parse_line() {
            assert_eq!(
                super::parse_line("1 2 3\n").unwrap().1,
                vec![1, 2, 3]
            );
        }

        #[test]
        fn test_parse() {
            let res = super::parse("1 2 3\n4 5 6\n").unwrap();
            assert_eq!(
                res.0,
                vec![vec![1, 2, 3], vec![4, 5, 6]]
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Safe;


    #[test]
    fn test_is_safe() {
        assert_eq!(super::is_safe(&vec![1, 2, 3], None).unwrap(), Safe::Safe);
        assert_eq!(super::is_safe(&vec![4, 2, 1], None).unwrap(), Safe::Safe);
        assert_eq!(super::is_safe(&vec![1, 2, 3, 5], None).unwrap(), Safe::Safe);
        assert_eq!(super::is_safe(&vec![1, 2, 6], None).unwrap(), Safe::Unsafe(1));
        assert_eq!(super::is_safe(&vec![6, 2, 1], None).unwrap(), Safe::Unsafe(0));
        assert_eq!(super::is_safe(&vec![1, 2, 3, 2], None).unwrap(), Safe::Unsafe(2));
        assert_eq!(super::is_safe(&vec![1, 2, 2, 3], None).unwrap(), Safe::Unsafe(1));
    }

    #[test]
    fn test_is_safe_2() {
        assert_eq!(super::is_safe_2(&vec![1, 2, 3]).unwrap(), true);
        assert_eq!(super::is_safe_2(&vec![4, 2, 1]).unwrap(), true);
        assert_eq!(super::is_safe_2(&vec![1, 2, 3, 5]).unwrap(), true);
        assert_eq!(super::is_safe_2(&vec![1, 2, 6]).unwrap(), true);
        assert_eq!(super::is_safe_2(&vec![6, 2, 1]).unwrap(), true);
        assert_eq!(super::is_safe_2(&vec![1, 2, 3, 2]).unwrap(), true);
        assert_eq!(super::is_safe_2(&vec![1, 2, 2, 3]).unwrap(), true);
        assert_eq!(super::is_safe_2(&vec![1, 2, 2, 3, 7]).unwrap(), false);
    }

    #[test]
    fn test() {
        assert_eq!(
            super::run("input_test/day2.txt").unwrap(),
            (2, 4)
        );
    }

}