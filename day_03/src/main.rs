use std::cmp::max;
use std::sync::OnceLock;
use std::{
    collections::{HashMap, HashSet},
    fs,
};

type Position = (usize, usize);
type SparseForest = HashSet<Position>;
static SPARSE_FOREST: OnceLock<SparseForest> = OnceLock::new();
type DistanceMap = HashMap<(Position, Position), usize>;
static DISTANCES: OnceLock<DistanceMap> = OnceLock::new();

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

fn distance((i, j): &Position, (k, l): &Position) -> usize {
    i.abs_diff(*k) + j.abs_diff(*l)
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let forest_string =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    let sparse_forest =
        forest_string
            .split('\n')
            .enumerate()
            .flat_map(|(i, row)| {
                row.chars().enumerate().filter_map(move |(j, position)| {
                    if position == '#' { Some((i, j)) } else { None }
                })
            })
            .collect::<SparseForest>();
    SPARSE_FOREST.set(sparse_forest.clone()).unwrap();

    let sparse_forest_list = &sparse_forest
        .clone()
        .into_iter()
        .collect::<Vec<(usize, usize)>>()[..];
    let counter_by_distance = sparse_forest_list
        .iter()
        .enumerate()
        .flat_map(|(i, &first_pos)| {
            sparse_forest_list[i + 1..].iter().map(move |&second_pos| {
                ((first_pos, distance(&first_pos, &second_pos)), second_pos)
            })
        })
        .fold(
            HashMap::<(Position, usize), HashSet<Position>>::new(),
            |mut acc, (key, value)| {
                acc.entry(key).or_default().insert(value);
                acc
            },
        );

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

    let result2 = dbg!(counter_by_distance)
        .iter()
        .map(|x| x.1.len() / 3)
        .sum::<usize>();

    println!("Result part 1: {}", result1);
    println!("Result part 2: {}", result2);
}
