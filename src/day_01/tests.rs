use super::*;

const INPUT: [&str; 21] = [
    "57",
    "57",
    "55",
    "57",
    "76",
    "78",
    "57",
    "45",
    "43",
    "78",
    "43",
    "76",
    "43",
    "78",
    "57",
    "45",
    "57",
    "76",
    "43",
    "43",
    "76",
];

#[test]
fn part_one() {
    let answer = DustyShed::solve_part_one(&INPUT);
    assert_eq!(answer, "186276");
}

#[test]
fn part_two() {
    let answer = DustyShed::solve_part_two(&INPUT);
    assert_eq!(answer, "193050");
}
