use std::fs;

fn get_password(seed: String, password_start: usize, password_length: usize) -> String {
    let mut i = 0;
    let mut acc = seed;
    while acc.len() < password_start + password_length {
        acc = format!(
            "{}{}",
            acc,
            acc[i..=2 * i].chars().rev().collect::<String>()
        );
        i += 1;
    }
    acc[password_start..password_start + password_length].to_string()
}

fn get_equivalents(start: usize, password_length: usize, seed_length: usize) -> (usize, usize) {
    // \sum_{i=1}^{n} i = n * (n + 1) / 2
    let i = (1..)
        .find(|i| i * (i + 1) / 2 > (start - seed_length))
        .unwrap();
    let pad = i * (i + 1) / 2 + seed_length - start - password_length;
    (i + pad - 1, password_length)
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
    let start = parameters[1].parse::<usize>().unwrap() - 1;
    let password_length = parameters[2].parse::<usize>().unwrap();
    let result1 = get_password(seed.clone(), start, password_length);
    println!("Result part 1: {}", result1);

    let start = start + 10_usize.pow(14);
    let (start, password_length) = get_equivalents(start, password_length, seed.len());
    let (start, password_length) = get_equivalents(start, password_length, seed.len());
    let result2 = get_password(seed, start, password_length);
    println!("Result part 2: {}", result2);
}
