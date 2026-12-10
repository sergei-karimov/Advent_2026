mod day01;
mod day02;

fn main() {
    let answer = day01::part1(day01::SAMPLE).expect("the official sample should be valid");
    println!("Day 1, Part 1: {answer}");

    let answer = day02::part1(day02::SAMPLE).expect("the official sample should be valid");
    println!("Day 2, Part 1: {answer}");
}
