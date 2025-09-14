use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

use crate::error::Error;


struct Input{
    row_count: usize,
    col_count: usize,
    data: Vec<Vec<u8>>,
}

pub fn run<P: AsRef<Path>>(input: P) -> Result<(u32, u32), Error> {
    let mut row_count = 0_usize;
    let mut col_count = 0_usize;
    let mut data = Vec::new();

    // Read the input lines by line
    // and verify that all lines have the same length
    for line in read_lines(input)?.map_while(Result::ok) {
        if row_count == 0 {
            col_count = line.len();
        } else {
            if line.len() != col_count {
                return Err(Error::InvalidInput);
            }
        }
        data.push(line.into_bytes());
        row_count += 1;
    }
    let input = Input {
        row_count,
        col_count,
        data,
    };

    Ok((
        get_part1(&input)?,
        get_part2(&input)?,
    ))
}


fn read_lines<P: AsRef<Path>>(input: P) -> io::Result<io::Lines<io::BufReader<File>>> {
    let file = File::open(input)?;
    Ok(io::BufReader::new(file).lines())
}



fn get_part1(input: &Input) -> Result<u32, Error> {
    let mut s = String::with_capacity(4);
    let mut count = 0;

    // rows
    for row in 0..input.row_count {
        for col in 0..input.col_count - 3 {
            s.clear();
            s.push(input.data[row][col] as char);
            s.push(input.data[row][col+1] as char);
            s.push(input.data[row][col+2] as char);
            s.push(input.data[row][col+3] as char);
            if s.eq("XMAS") || s.eq("SAMX"){
                count += 1;
            }
        }
    }

    // columns
    for col in 0..input.col_count {
        for row in 0..input.row_count - 3 {
            s.clear();
            s.push(input.data[row][col] as char);
            s.push(input.data[row+1][col] as char);
            s.push(input.data[row+2][col] as char);
            s.push(input.data[row+3][col] as char);
            if s.eq("XMAS") || s.eq("SAMX"){
                count += 1;
            }
        }
    }

    // diagonals
    for row in 0..input.row_count - 3 {
        for col in 0..input.col_count - 3 {
            s.clear();
            s.push(input.data[row][col] as char);
            s.push(input.data[row+1][col+1] as char);
            s.push(input.data[row+2][col+2] as char);
            s.push(input.data[row+3][col+3] as char);
            if s.eq("XMAS") || s.eq("SAMX"){
                count += 1;
            }

            s.clear();
            s.push(input.data[row][col+3] as char);
            s.push(input.data[row+1][col+2] as char);
            s.push(input.data[row+2][col+1] as char);
            s.push(input.data[row+3][col] as char);
            if s.eq("XMAS") || s.eq("SAMX"){
                count += 1;
            }
        }
    }
    Ok(count)
}

fn get_part2(input: &Input) -> Result<u32, Error> {
    let mut s = String::with_capacity(5);
    let mut count = 0u32;
    for row in 0..input.row_count - 2 {
        for col in 0..input.col_count - 2 {
            s.clear();
            s.push(input.data[row][col] as char);
            s.push(input.data[row][col+2] as char);
            s.push(input.data[row+1][col+1] as char);
            s.push(input.data[row+2][col] as char);
            s.push(input.data[row+2][col+2] as char);
            if s.eq("MMASS") || s.eq("SMASM") ||s.eq("MSAMS") || s.eq("SSAMM") {
                count += 1;
            }
        }
    }
    Ok(count)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        assert_eq!(
            run(Path::new("input_test/day4.txt")).unwrap(),
            (18, 9)
        )
    }


}
