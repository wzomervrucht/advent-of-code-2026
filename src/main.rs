use advent_of_code_2026::DustyShed;
use std::fs;

type Puzzle = DustyShed;

fn main() {
    let path = format!("puzzles/day_{:02}/input.txt", Puzzle::day());
    let input = fs::read_to_string(path).unwrap();
    let lines = input.lines().collect::<Vec<_>>();

    println!("Day {}: {}", Puzzle::day(), Puzzle::title());
    println!("Part One: {}", Puzzle::solve_part_one(&lines));
    println!("Part Two: {}", Puzzle::solve_part_two(&lines));
}
