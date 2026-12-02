use std::fs;

fn distance(init: usize, end: usize) -> usize {
    let result = end
        .checked_sub(init)
        .unwrap_or((6 + end).checked_sub(init).unwrap() % 6);
    if result == 0 { 6 } else { result }
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let robot_string =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let initial_color = String::from(colors[0]);

    let relative_distances = format!("{}{}", initial_color, robot_string)
        .chars()
        .map(|color| colors.iter().position(|&c| c == color).unwrap())
        .collect::<Vec<usize>>();

    let result1 = relative_distances[..]
        .windows(2)
        .map(|win| distance(win[0], win[1]))
        .sum::<usize>();

    println!("Result 1: {}", result1);
}
