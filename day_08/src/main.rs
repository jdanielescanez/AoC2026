use std::fs;

fn get_password(seed: String, password_start: usize, password_end: usize) -> String {
    let mut i = 0;
    let mut acc = seed;
    while acc.len() < password_start + password_end {
        acc = format!(
            "{}{}",
            acc,
            acc[i..=2 * i].chars().rev().collect::<String>()
        );
        i += 1;
    }
    acc[password_start..password_start + password_end].to_string()
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let parameters_string =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    let parameters = parameters_string
        .split('\n')
        .map(|line| line.split(": ").last().unwrap())
        .collect::<Vec<&str>>();

    let seed = parameters[0].to_string();
    let password_start = parameters[1].parse::<usize>().unwrap() - 1;
    let password_end = parameters[2].parse::<usize>().unwrap();

    let result1 = get_password(seed, password_start, password_end);
    println!("Result part 1: {}", result1);
}
