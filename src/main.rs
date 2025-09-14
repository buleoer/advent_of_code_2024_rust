mod error;
mod utils;
mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;

use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    day: u32,
}

fn main() {
    let cli = Cli::parse();

    match cli.day {
        1 => println!("Day 1 -> {:?}", day1::run("input/day1.txt").unwrap()),
        2 => println!("Day 2 -> {:?}", day2::run("input/day2.txt").unwrap()),
        3 => println!("Day 3 -> {:?}", day3::run("input/day3.txt", "input/day3.txt").unwrap()),
        4 => println!("Day 4 -> {:?}", day4::run("input/day4.txt").unwrap()),
        5 => println!("Day 5 -> {:?}", day5::run("input/day5.txt").unwrap()),
        6 => println!("Day 6 -> {:?}", day6::run("input/day6.txt").unwrap()),
        _ => eprintln!("Invalid day: {}", cli.day),
    }
}

