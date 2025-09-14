use std::fs;
use std::path::Path;

use crate::error::Error;


#[derive(Debug, PartialEq)]
enum Op {
    Mul(u64, u64),
    Do,
    Dont,
    None,
}

pub fn run<P: AsRef<Path>>(input1: P, input2: P) -> Result<(u64, u64), Error> {
    let input1 = fs::read_to_string(input1)?;
    let input2 = fs::read_to_string(input2)?;
    Ok((
        get_part_1(&input1)?,
        get_part_2(&input2)?,
    ))
}

fn get_part_1(input: &str) -> Result<u64, Error> {
    let mut res: u64 = 0;
    for op in parser::parse(input)? {
        match op {
            Op::Mul(a, b) => res += a * b,
            _ => (),
        }
    }
    Ok(res)
}

fn get_part_2(input: &str) -> Result<u64, Error> {
    let mut res: u64 = 0;
    let mut do_mul = true;
    for op in parser::parse(input)? {
        match op {
            Op::Mul(a, b) => {
                if do_mul {
                    res += a * b;
                }
            },
            Op::Do => do_mul = true,
            Op::Dont => do_mul = false,
            _ => (),
        }
    }
    Ok(res)
}



mod parser {
    use nom::{Finish, IResult, Parser};
    use nom::sequence::{delimited, separated_pair};
    use nom::bytes::complete::tag;
    use nom::character::complete::{anychar, u64};
    use nom::multi::fold_many0;
    use nom::branch::alt;
    use nom::combinator::{all_consuming, map};

    use super::{Op, Error};

    fn parse_mul(input: &str) -> IResult<&str, Op> {
        delimited(
            tag("mul("),
            map(
                separated_pair(
                    u64,
                    tag(","),
                    u64
                ),
                |(a, b)| Op::Mul(a, b)
            ),
            tag(")")
        ).parse(input)
    }

    fn parse_do(input: &str) -> IResult<&str, Op> {
        map(
            tag("do()"),
            |_| Op::Do
        ).parse(input)
    }

    fn parse_dont(input: &str) -> IResult<&str, Op> {
        map(
            tag("don't()"),
            |_| Op::Dont
        ).parse(input)
    }

    fn parse_all(input: &str) -> IResult<&str, Vec<Op>> {
        fold_many0(
            alt((
                parse_mul,
                parse_do,
                parse_dont,
                map(anychar, |_| Op::None)
            )),
            Vec::new,
            |mut acc, op| {
                match op {
                    Op::None => (),
                    _ => { acc.push(op); }
                }
                acc
            }
        ).parse(input)
    }

    pub(super) fn parse(input: &str) -> Result<Vec<Op>, Error> {
        Ok(
            all_consuming(
                parse_all
            ).parse(input)
            .finish()
            .map_err(|e| {
                nom::error::Error::new(e.input.to_owned(), e.code)
            })
            .and_then(|(_, result)| Ok(result))?
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_parse_mul() {
            assert_eq!(parse_mul("mul(15,22)").unwrap(), ("", Op::Mul(15, 22)));
        }

        #[test]
        fn test_parse_do() {
            assert_eq!(parse_do("do()").unwrap(), ("", Op::Do));
        }

        #[test]
        fn test_parse_dont() {
            assert_eq!(parse_dont("don't()").unwrap(), ("", Op::Dont));
        }

        #[test]
        fn test_parse_all() {
            assert_eq!(
                parse_all("mul(15,22) undo()asdasddon't()").unwrap(),
                ("", vec![
                    Op::Mul(15, 22),
                    Op::Do,
                    Op::Dont
                ])
            );
        }

    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_part_1() {
        assert_eq!(get_part_1("xxx mul(15,22) xxx").unwrap(), 330);
        assert_eq!(get_part_1("xxx mul(15,22) xxx mul(10,10)").unwrap(), 430);
    }

    #[test]
    fn test() {
        assert_eq!(
            super::run("input_test/day3a.txt", "input_test/day3b.txt").unwrap(),
            (161, 48)
        );
    }
}

