use std::cmp::max;
use std::sync::OnceLock;
use std::{collections::HashSet, fs};

type SparseForest = HashSet<(usize, usize)>;
static SPARSE_FOREST: OnceLock<SparseForest> = OnceLock::new();

fn count_position_squares(i: usize, j: usize) -> usize {
    let sparse_forest = SPARSE_FOREST.get().unwrap();
    let size = sparse_forest.len();
    (1..size - max(i, j))
        .filter(|k| {
            sparse_forest.contains(&(i + k, j + k))
                && sparse_forest.contains(&(i, j + k))
                && sparse_forest.contains(&(i + k, j))
        })
        .count()
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let forest_string =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    SPARSE_FOREST
        .set(
            forest_string
                .split('\n')
                .enumerate()
                .flat_map(|(i, row)| {
                    row.chars().enumerate().filter_map(move |(j, position)| {
                        if position == '#' { Some((i, j)) } else { None }
                    })
                })
                .collect::<SparseForest>(),
        )
        .unwrap();

    let size = SPARSE_FOREST.get().unwrap().len();
    let diagonal_inits = (0..size)
        .flat_map(|i| [(i, 0), (0, i)])
        .collect::<SparseForest>();

    let result1 = diagonal_inits
        .iter()
        .flat_map(|(i, j)| {
            (0..size - max(i, j)).filter_map(move |k| {
                if SPARSE_FOREST.get().unwrap().contains(&(i + k, j + k)) {
                    Some(count_position_squares(i + k, j + k))
                } else {
                    None
                }
            })
        })
        .sum::<usize>();

    println!("Result part 1: {}", result1)
}
