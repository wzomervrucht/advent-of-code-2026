use regex::regex;
use std::collections::HashMap;

#[cfg(test)]
mod tests;

pub struct DustyShed;

impl DustyShed {
    pub fn day() -> u8 {
        1
    }

    pub fn title() -> &'static str {
        "Dusty Shed"
    }

    pub fn solve_part_one(input: &[&str]) -> String {
        solve(input, FrequencyType::MostCommon)
    }

    pub fn solve_part_two(input: &[&str]) -> String {
        solve(input, FrequencyType::LeastCommon)
    }
}

fn solve(input: &[&str], frequency_type: FrequencyType) -> String {
    let mut counts = HashMap::<u32, u32>::new();

    for line in input {
        *counts.entry(parse_id(line)).or_default() += 1;
    }

    let mut id_counts: Vec<_> = counts.into_iter().collect();

    id_counts.sort_unstable_by_key(|&(_, count)| count);

    if frequency_type == FrequencyType::MostCommon {
        id_counts.reverse();
    }

    // verify that "the three most/least common IDs" is well-defined
    assert!(id_counts.len() >= 3);
    assert!(id_counts.len() == 3 || id_counts[2].1 != id_counts[3].1);

    id_counts
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product::<u32>()
        .to_string()
}

fn parse_id(line: &str) -> u32 {
    assert!(regex!(r"^[0-9]+$").is_match(line));
    line.parse().unwrap()
}

#[derive(Clone, Copy, PartialEq)]
enum FrequencyType {
    MostCommon,
    LeastCommon,
}
