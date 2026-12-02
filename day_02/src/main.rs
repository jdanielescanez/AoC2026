use std::collections::HashMap;
use std::fs;

fn pair_distance(init: usize, end: usize) -> usize {
    let result = end
        .checked_sub(init)
        .unwrap_or((6 + end).checked_sub(init).unwrap() % 6);
    if result == 0 { 6 } else { result }
}

fn path_distance(path: &[usize]) -> usize {
    path.windows(2)
        .map(|win| pair_distance(win[0], win[1]))
        .sum::<usize>()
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
    let result1 = path_distance(&relative_distances[..]);

    let frecuencies = relative_distances
        .iter()
        .skip(1) // initial_color
        .fold(HashMap::new(), |mut acc, distance| {
            *acc.entry(distance).or_insert(0) += 1;
            acc
        });
    let result2 = [0, 5, 4, 3, 2, 1]
        .iter()
        .fold((0, 0), |(acc, prev_color), &color| {
            if let Some(frecuency) = frecuencies.get(&color) {
                let new_acc = acc + (frecuency - 1) * 6 + pair_distance(prev_color, color);
                (new_acc, color)
            } else {
                (acc, prev_color)
            }
        })
        .0;

    println!("Result 1: {}", result1);
    println!("Result 2: {}", result2);
}
