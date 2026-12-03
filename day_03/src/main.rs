use std::cmp::max;
use std::sync::OnceLock;
use std::{
    collections::{HashMap, HashSet},
    fs,
};

type Position = (usize, usize);
type SparseForest = HashSet<Position>;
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

    let mut sparse_forest_list = sparse_forest
        .clone()
        .into_iter()
        .collect::<Vec<(usize, usize)>>();
    sparse_forest_list.sort();
    let sparse_forest_list = dbg!(&sparse_forest_list[..]);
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

    let result2 = counter_by_distance
        .iter()
        .map(|((init, dis), ends)| {
            let corner_canditates = &ends
                .iter()
                .map(|end| (end, counter_by_distance.get(&(*end, *dis))))
                .filter_map(|(end, counter_opt)| counter_opt.map(|counter| (end, counter)))
                .collect::<Vec<(&Position, &HashSet<_>)>>()[..];
            let size = corner_canditates.len();
            dbg!(
                ((0..size)
                    .flat_map(|i| {
                        (i + 1..size).map(move |j| {
                            dbg!(corner_canditates[i].1)
                                .intersection(dbg!(corner_canditates[j].1))
                                .filter(|candidate| {
                                    dbg!(distance(candidate, init)) >= dbg!(*dis)
                                        && dbg!(distance(
                                            corner_canditates[i].0,
                                            corner_canditates[j].0
                                        )) >= dbg!(*dis)
                                })
                                .count()
                                > 0
                        })
                    })
                    .filter(|&x| x)
                    .count()
                    > 0) as usize
            )
        })
        .sum::<usize>();

    println!("Result part 1: {}", result1);
    println!("Result part 2: {}", result2);
}
