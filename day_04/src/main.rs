use std::collections::HashSet;
use std::fs;

const ILLEGIBLE: char = '?';

fn get_number_of_instructions(barcode: &str) -> usize {
    (1..=barcode.len())
        .find(|&k| {
            (0..k).all(|j| {
                (0..=barcode.len() / k)
                    .map(|i| barcode.chars().nth(k * i + j).unwrap_or(ILLEGIBLE))
                    .filter(|&color| color != ILLEGIBLE)
                    .collect::<HashSet<_>>()
                    .len()
                    <= 1
            })
        })
        .unwrap()
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let barcodes_string =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    let barcodes = barcodes_string.split('\n');

    let result1 = barcodes.map(get_number_of_instructions).sum::<usize>();
    println!("Result 1: {}", result1);

    let result2 = get_number_of_instructions(&barcodes_string.replace('\n', ""));
    println!("Result 2: {}", result2);
}
