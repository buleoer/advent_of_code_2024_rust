use std::{fs, path::Path, str::FromStr};

use crate::error::Error;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Cell {
    Empty,
    Obstacle,
    Player,
}

#[derive(Debug, Clone, PartialEq)]
struct Position{
    x: u32,
    y: u32,
}

impl Position {
    fn move_in_direction(&self, dir: Direction) -> Position {
        let (dx, dy) = dir.offset();
        Position {
            x: (self.x as i32 + dx) as u32,
            y: (self.y as i32 + dy) as u32,
        }
    }
}

#[derive(Debug, PartialEq, Default)]
struct Map {
    width: u32,
    height: u32,
    initial_player_position: Option<Position>,
    grid: Vec<Vec<Cell>>,
}

impl FromStr for Map {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let map = parser::parse(s)?;
        map.check_for_errors()?;
        Ok(map)
    }
    
}

impl Map {
    fn check_for_errors(&self) -> Result<(), Error> {
        if self.width == 0 || self.height == 0 {
            return Err(Error::InvalidInput);
        }

        if self.grid.len() != self.height as usize {
            return Err(Error::InvalidInput);
        }

        for row in &self.grid {
            if row.len() != self.width as usize {
                return Err(Error::InvalidInput);
            }
        }

        // TODO: Check that there is exactly one player cell

        Ok(())
    }

    fn out_of_map(&self, pos: &Position) -> bool {
        pos.x < 0 || pos.x >= self.width
            || pos.y < 0 || pos.y >= self.height
    }
}

#[derive(Debug, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn turn_right(&self) -> Self {
        match self {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }

    fn offset(&self) -> (i32, i32) {
        match self {
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        }
    }
}


pub fn run<P: AsRef<Path>>(input: P) -> Result<(u32, u32), Error> {
    let input = fs::read_to_string(input)?;
    let map: Map = input.parse()?;

    Ok((
        get_part1(&map)?,
        get_part2(&map)?,
    ))
}

fn getting_out_of_bounds(map: &Map, pos: &Position, dir: Direction) -> bool {
    let (dx, dy) = dir.offset();
    let new_x = pos.x as i32 + dx;
    let new_y = pos.y as i32 + dy;
    new_x < 0 || new_x >= map.width as i32 || new_y < 0 || new_y >= map.height as i32
}


fn get_part1(map: &Map) -> Result<u32, Error> {
    let was_here: Vec<Vec<bool>> = vec![vec![false; map.width as usize]; map.height as usize];
    let mut current_position = map.initial_player_position.ok_or(Error::InvalidInput)?;
    let mut current_direction = Direction::Up;
    let next_position = current_position.move_in_direction(current_direction);

    
    Ok(0)
}

fn get_part2(map: &Map) -> Result<u32, Error> {
    Ok(0)
}

mod parser {
    use nom::{IResult, Parser};
    use nom::bytes::complete::tag;
    use nom::character::complete::line_ending;
    use nom::combinator::{map, all_consuming};
    use nom::branch::alt;
    use nom::multi::many0;
    use nom::sequence::terminated;
    use nom_locate::LocatedSpan;
    
    use super::{Cell, Position, Map, Error};

    type Span<'a> = LocatedSpan<&'a str, Option<Position>>;

    fn get_position(span: &Span) -> Position {
        Position{
            x: span.get_column() as u32 - 1,
            y: span.location_line() - 1,
        }
    }

    fn parse_player(input: Span) -> IResult<Span, Cell> {
        // Save the position of the player in the extra field of the input Span
        let pos = get_position(&input);
        let mut res = map(tag("^"), |_| Cell::Player).parse(input);
        if let Ok((ref mut next_input, _cell)) = res {
            next_input.extra = Some(pos);
        };
        res
    }

    fn parse_cell(input: Span) -> IResult<Span, Cell> {
        alt((
            map(tag("."), |_| Cell::Empty),
            map(tag("#"), |_| Cell::Obstacle),
            parse_player,
        )).parse(input)
    }

    fn parse_row(input: Span) -> IResult<Span, Vec<Cell>> {
        terminated(
            many0(
                parse_cell
            ),
            line_ending
        ).parse(input)
    }

    fn parse_all(input: Span) -> IResult<Span, Vec<Vec<Cell>>> {
        many0(
            parse_row
        ).parse(input)
    }

    pub(super) fn parse(input: &str) -> Result<Map, Error> {
        let input = Span::new_extra(input, None);
        let res = all_consuming(
            map(
                parse_all,
                |i| Map {
                    width: i.first().map_or(0, |row| row.len() as u32),
                    height: i.len() as u32,
                    initial_player_position: None,
                    grid: i,
                }
            )
        ).parse(input)
        .map_err(|e| nom::Err::Error(nom::error::Error::new(e.input.fragment().to_string(), nom::error::ErrorKind::Fail)))
        ;

        match res {
            Ok((input, mut map)) => {
                map.initial_player_position = input.extra;
                return Ok(map)
            },
            Err(_) => {
                return Err(Error::InvalidInput);
            }
            
        }
    }


    #[cfg(test)]
    mod tests {

        use super::Cell;
        use super::Span;

        #[test]
        fn test_parse_cell() {
            use super::parse_cell;
            assert_eq!(parse_cell(Span::new_extra(".", None)).unwrap().1, Cell::Empty);
            assert_eq!(parse_cell(Span::new_extra("#", None)).unwrap().1, Cell::Obstacle);
            assert_eq!(parse_cell(Span::new_extra("^", None)).unwrap().1, Cell::Player);
        }

        #[test]
        fn test_parse_cell_player() {
            use super::parse_cell;
            let res = parse_cell(Span::new_extra("^", None)).unwrap();
            assert_eq!(res.1, Cell::Player);
            assert_eq!(res.0.extra, Some(super::Position { x: 0, y: 0 }));
        }

        #[test]
        fn test_parse_row() {
            use super::parse_row;
            assert_eq!(
                parse_row(Span::new_extra(".\n", None)).unwrap().1,
                vec![super::Cell::Empty]
            );

            let res = parse_row(Span::new_extra("...#.^.\n", None)).unwrap();
            assert_eq!(
                res.1,
                vec![
                    super::Cell::Empty,
                    super::Cell::Empty,
                    super::Cell::Empty,
                    super::Cell::Obstacle,
                    super::Cell::Empty,
                    super::Cell::Player,
                    super::Cell::Empty,
                ]
            );
            assert_eq!(res.0.extra, Some(super::Position { x: 5, y: 0 }));
        }

        #[test]
        fn test_parse() {
            use super::{parse, Map, Position};
            let input = "....#.....\n\
                        ..........\n\
                        ..#.......\n\
                        .......#..\n\
                        ..........\n\
                        .#..^.....\n\
                        ........#.\n\
                        #.........\n\
                        ......#...\n";
            assert_eq!(
                parse(input).unwrap(),
                Map {
                    width: 10,
                    height: 9,
                    initial_player_position: Some(Position { x: 4, y: 5 }),
                    grid: vec![
                        vec![Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Obstacle, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty],
                        vec![Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty],
                        vec![Cell::Empty, Cell::Empty, Cell::Obstacle, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty],
                        vec![Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Obstacle, Cell::Empty, Cell::Empty],
                        vec![Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty],
                        vec![Cell::Empty, Cell::Obstacle, Cell::Empty, Cell::Empty, Cell::Player, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty],
                        vec![Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Obstacle, Cell::Empty],
                        vec![Cell::Obstacle, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty],
                        vec![Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Empty, Cell::Obstacle, Cell::Empty, Cell::Empty, Cell::Empty],
                    ],
                }
            );
            // println!("{:?}", res);
        }

    }


}
