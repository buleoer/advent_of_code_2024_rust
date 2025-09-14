
use std::{collections::HashMap, fs, path::Path, str::FromStr};

use crate::error::Error;

#[derive(Debug, PartialEq)]
struct Input {
    sorting_rules: Vec<(u32, u32)>,
    stacks: Vec<Vec<u32>>,
}

impl FromStr for Input {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(parser::parse(s)?)
    }
}

pub fn run<P: AsRef<Path>>(input: P) -> Result<(u32, u32), Error> {
    let input = fs::read_to_string(input)?;
    let input: Input = input.parse()?;

    Ok((
        get_part1(&input)?,
        get_part2(&input)?,
    ))
}


/// Checks if the given stack is sorted according to the provided sorting rules.
/// A stack is considered sorted if for every rule (before, after), the index of 'before' in the stack
/// is less than the index of 'after'. If 'before' or 'after' is not present in the stack, the rule is ignored.
fn is_stack_sorted(stack: &[u32], sorting_rules: &[(u32, u32)]) -> bool {
    if stack.is_empty() {
        return true;
    }

    let stack_map = create_stack_hashmap(&stack);
    sorting_rules.iter().all(|(before, after)| {
        if let Some(index1) = stack_map.get(before) {
            if let Some(index2) = stack_map.get(after) {
                index1 < index2
            } else {
                true
            }
        } else {
            true
        }
    })
}


fn sort_stack(stack: &mut Vec<u32>, sorting_rules: &[(u32, u32)]) {

    if stack.is_empty() {
        return;
    }

    let mut stack_map = create_stack_hashmap(&stack);
    let mut sorted = false;
    while !sorted {
        sorted = true;

        for (before, after) in sorting_rules {
            if let Some(&index1) = stack_map.get(before) {
                if let Some(&index2) = stack_map.get(after) {
                    if index1 > index2 {
                        stack.swap(index1, index2);
                        // Update the indices in the hashmap
                        stack_map.insert(*before, index2);
                        stack_map.insert(*after, index1);
                        // Mark as not sorted and continue checking
                        sorted = false;
                    }
                }
            }

        }
    }

}

fn create_stack_hashmap(stack: &[u32]) -> HashMap<u32, usize> {
    stack.iter().enumerate().map(|(i, &v)| (v, i)).collect()
}


fn get_part1(input: &Input) -> Result<u32, Error> {
    let mut result = 0u32;
    for stack in &input.stacks {
        if is_stack_sorted(&stack, &input.sorting_rules) {
            result += stack[stack.len()/2];
        }
    }
    Ok(result)
}

fn get_part2(input: &Input) -> Result<u32, Error> {
    let mut result = 0u32;
    for stack in &input.stacks {
        if !is_stack_sorted(&stack, &input.sorting_rules) {
            let mut mut_stack = stack.clone();
            sort_stack(&mut mut_stack, &input.sorting_rules);
            result += mut_stack[mut_stack.len()/2];
        }
    }
    Ok(result)
}



mod parser {
    use nom::combinator::{all_consuming, map, map_res};
    use nom::{Finish, IResult, Parser};
    use nom::character::complete::{line_ending, u32};
    use nom::bytes::complete::tag;
    use nom::sequence::{separated_pair, terminated};
    use nom::multi::{many1, separated_list1};

    use super::{Input, Error};

    fn parse_sorting_rule(input: &str) -> IResult<&str, (u32, u32)> {
        terminated(
            separated_pair(
                u32,
                tag("|"),
                u32
            ),
            line_ending
        ).parse(input)
    }

    fn parse_sorting_rules(input: &str) -> IResult<&str, Vec<(u32, u32)>> {
        many1(
            parse_sorting_rule
        ).parse(input)
    }

    fn parse_stack(input: &str) -> IResult<&str, Vec<u32>> {
        map_res(
            terminated(
                separated_list1(
                    tag(","),
                    u32
                ),
                line_ending
            ),
            |stack| {
                // stacks must contain an odd number of elements
                if stack.len() % 2 == 1 { Ok(stack)}
                else { Err(Error::InvalidInput) }
            }
        ).parse(input)
    }

    fn parse_stacks(input: &str) -> IResult<&str, Vec<Vec<u32>>> {
        many1(
            parse_stack
        ).parse(input)
    }

    fn parse_all(input: &str) -> IResult<&str, Input> {
        map(
            separated_pair(
                parse_sorting_rules,
                line_ending,
                parse_stacks
            ),
            |(sorting_rules, stacks)| Input {
                sorting_rules,
                stacks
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
            .and_then(|(_, result)| Ok(result))?
        )
    }

    #[cfg(test)]
    mod tests {

        use super::Input;

        #[test]
        fn test_parse_sorting_rule() {
            assert_eq!(
                super::parse_sorting_rule("1|2\n"),
                Ok(("", (1, 2)))
            );
        }

        #[test]
        fn test_parse_sorting_rules() {
            assert_eq!(
                super::parse_sorting_rules("1|2\n3|4\n"),
                Ok(("", vec![(1, 2), (3, 4)]))
            );
        }

        #[test]
        fn test_parse_stack() {
            assert_eq!(
                super::parse_stack("1,2,3\n"),
                Ok(("", vec![1, 2, 3]))
            );
            assert!(super::parse_stack("1,2,3,4\n").is_err());
        }

        #[test]
        fn test_parse_stacks() {
            assert_eq!(
                super::parse_stacks("1,2,3\n4,5,6\n"),
                Ok(("", vec![vec![1, 2, 3], vec![4, 5, 6]]))
            );
        }

        #[test]
        fn test_parse() {
            let res = super::parse("1|2\n3|4\n\n1,2,3\n4,5,6\n").unwrap();
            assert_eq!(
                res,
                Input {
                    sorting_rules: vec![(1, 2), (3, 4)],
                    stacks: vec![vec![1, 2, 3], vec![4, 5, 6]]
                }
            );
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn test_is_stack_sorted() {
        let stack = vec![1, 2, 3, 4];

        let rules = vec![(1, 2), (2, 3), (3, 4)];
        assert!(super::is_stack_sorted(&stack, &rules));

        let stack = vec![1, 3, 2, 4];
        assert!(!super::is_stack_sorted(&stack, &rules));
    }

    #[test]
    fn test_sort_stack() {
        let mut stack = vec![1, 2, 3, 4];
        let rules = vec![(1, 2), (2, 3), (4, 1)];
        super::sort_stack(&mut stack, &rules);
        assert_eq!(stack, vec![4, 1, 2, 3]);
    }

    #[test]
    fn test_create_stack_hashmap() {
        let stack = vec![1, 2, 3, 4];
        let map = super::create_stack_hashmap(&stack);
        assert_eq!(map.get(&1), Some(&0));
        assert_eq!(map.get(&2), Some(&1));
        assert_eq!(map.get(&3), Some(&2));
        assert_eq!(map.get(&4), Some(&3));
    }

    #[test]
    fn test() {
        assert_eq!(
            super::run("input_test/day5.txt").unwrap(),
            (143, 123)
        );
    }
}

