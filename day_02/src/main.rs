use std::fs;

fn distance(init: usize, end: usize) -> usize {
    let result = dbg!((7 + end).checked_sub(init).unwrap() - 7);
    if result == 0 { 7 } else { result }
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let robot_string =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    let colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let relative_distances = robot_string
        .chars()
        .into_iter()
        .map(|color| colors
            .iter()
            .position(|&c| c == color)
            .unwrap()
        ).collect::<Vec<usize>>();

    let result1 = dbg!(relative_distances)[..]
    .windows(2)
    .map(|win| distance(win[0], win[1]))
    .sum::<usize>();

    println!("Result 1: {}", result1);
}
