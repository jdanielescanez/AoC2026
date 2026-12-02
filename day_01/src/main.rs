use std::{collections::HashMap, fs};

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let shed_string =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    let ids = shed_string.split('\n').map(|id| id.parse::<u32>().unwrap());
    let map = ids.fold(HashMap::new(), |mut acc, id| {
        *acc.entry(id).or_insert(0) += 1;
        acc
    });

    let mut ordered_vec = map.iter().collect::<Vec<(&u32, &i32)>>();
    ordered_vec.sort_by(|(_, counter1), (_, counter2)| counter2.cmp(counter1));
    let result1 = ordered_vec.iter().take(3).map(|&(k, _)| k).product::<u32>();

    let result2 = ordered_vec
        .iter()
        .rev()
        .take(3)
        .map(|&(k, _)| k)
        .product::<u32>();

    println!("Result 1: {}", result1);
    println!("Result 2: {}", result2);
}
