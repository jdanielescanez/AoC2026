use std::collections::{HashMap, HashSet};
use std::fs;

type Position = (usize, usize);

fn parse_input(text: &str) -> HashMap<usize, HashSet<usize>> {
    text.split('\n')
        .fold(HashMap::<usize, HashSet<usize>>::new(), |mut acc, line| {
            let it = line.split('-').collect::<Vec<&str>>();
            let init = it[0].parse::<usize>().unwrap();
            let ends = it[1]
                .split(',')
                .map(|x| x.parse::<usize>().unwrap())
                .collect::<HashSet<usize>>();

            acc.entry(init)
                .and_modify(|set| {
                    set.extend(&ends);
                })
                .or_insert(ends.clone());
            ends.into_iter().for_each(|end| {
                acc.entry(end)
                    .and_modify(|set| {
                        set.insert(init);
                    })
                    .or_insert(HashSet::from([init]));
            });

            acc
        })
}

fn find_center(conections: &HashMap<usize, HashSet<usize>>) -> usize {
    let corners = conections
        .iter()
        .filter(|&(_, neigbours)| neigbours.len() == 2)
        .collect::<Vec<(&usize, &HashSet<usize>)>>();
    let size = conections.len().isqrt();
    let &first_corner = corners[0].0;
    let neighbours = corners[0].1.clone();
    (0..size / 2)
        .fold(
            (first_corner, neighbours),
            |(current_diagonal, neighbours), _| {
                let neighbours_vec = neighbours.iter().collect::<Vec<&usize>>();
                let [first_neighbour, second_neighbour] = [neighbours_vec[0], neighbours_vec[1]];
                let current_set = HashSet::from([current_diagonal]);
                let intersection = conections
                    .get(first_neighbour)
                    .unwrap()
                    .intersection(conections.get(second_neighbour).unwrap())
                    .copied()
                    .collect::<HashSet<usize>>();
                let next_diagonal = intersection
                    .difference(&current_set)
                    .copied()
                    .collect::<Vec<usize>>()[0];
                let previous_neighbours = HashSet::from([*first_neighbour, *second_neighbour]);
                let neighbours = conections[&next_diagonal]
                    .difference(&previous_neighbours)
                    .copied()
                    .collect::<HashSet<usize>>();
                (next_diagonal, neighbours)
            },
        )
        .0
}

fn build_grid(all_conections: &HashMap<usize, HashSet<usize>>) -> HashMap<Position, usize> {
    let size = all_conections.len().isqrt();
    let mut result = HashMap::new();

    let mut conections = all_conections.clone();
    let corners = conections
        .clone()
        .into_iter()
        .filter(|(_, neigbours)| neigbours.len() == 2)
        .collect::<Vec<(usize, HashSet<usize>)>>();
    let mut first_corner = corners[0].0;

    for k in 0..size / 2 {
        let corners = conections
            .clone()
            .into_iter()
            .filter(|(_, neigbours)| neigbours.len() == 2)
            .collect::<Vec<(usize, HashSet<usize>)>>();
        // First element
        let (mut i, mut j) = (0, 0);
        result.insert((i + k, j + k), first_corner);

        let mut current_neighbours = conections.get(&first_corner).unwrap();

        // Second element in inner layers
        if k > 0 {
            j += 1;
            let next_neighbour = current_neighbours
                .iter()
                .find(|neighbour| {
                    conections[neighbour].len() == 3
                        && !result.values().any(|v| v == *neighbour)
                        && all_conections[neighbour]
                            .iter()
                            .any(|a| a == result.get(&(i + k - 1, j + k)).unwrap())
                })
                .unwrap();
            current_neighbours = &conections[next_neighbour];
            result.insert((i + k, j + k), *next_neighbour);
        }

        // First row
        while !corners.iter().any(|(corner, _)| {
            current_neighbours.contains(&corner) && !result.values().any(|v| v == corner)
        }) {
            j += 1;
            let next_neighbour = current_neighbours
                .iter()
                .find(|neighbour| {
                    conections[neighbour].len() == 3 && !result.values().any(|v| v == *neighbour)
                })
                .unwrap();
            current_neighbours = &conections[next_neighbour];
            result.insert((i + k, j + k), *next_neighbour);
        }
        j += 1;
        let next_neighbour = corners
            .iter()
            .find(|(corner, _)| {
                current_neighbours.contains(&corner) && !result.values().any(|v| v == corner)
            })
            .unwrap()
            .0;
        current_neighbours = &conections[&next_neighbour];
        result.insert((i + k, j + k), next_neighbour);

        // Last column
        while !corners.iter().any(|(corner, _)| {
            current_neighbours.contains(&corner) && !result.values().any(|v| v == corner)
        }) {
            i += 1;
            let next_neighbour = current_neighbours
                .iter()
                .find(|neighbour| {
                    conections[neighbour].len() == 3 && !result.values().any(|v| v == *neighbour)
                })
                .unwrap();
            current_neighbours = &conections[next_neighbour];
            result.insert((i + k, j + k), *next_neighbour);
        }
        i += 1;
        let next_neighbour = corners
            .iter()
            .find(|(corner, _)| {
                current_neighbours.contains(&corner) && !result.values().any(|v| v == corner)
            })
            .unwrap()
            .0;
        current_neighbours = &conections[&next_neighbour];
        result.insert((i + k, j + k), next_neighbour);

        // Last row
        while !corners.iter().any(|(corner, _)| {
            current_neighbours.contains(&corner) && !result.values().any(|v| v == corner)
        }) {
            j -= 1;
            let next_neighbour = current_neighbours
                .iter()
                .find(|neighbour| {
                    conections[neighbour].len() == 3 && !result.values().any(|v| v == *neighbour)
                })
                .unwrap();
            current_neighbours = &conections[next_neighbour];
            result.insert((i + k, j + k), *next_neighbour);
        }
        j -= 1;
        let next_neighbour = corners
            .iter()
            .find(|(corner, _)| {
                current_neighbours.contains(&corner) && !result.values().any(|v| v == corner)
            })
            .unwrap()
            .0;
        current_neighbours = &conections[&next_neighbour];
        result.insert((i + k, j + k), next_neighbour);

        // First column
        while !corners.iter().any(|(corner, _)| {
            current_neighbours.contains(&corner) && !result.values().any(|v| v == corner)
        }) {
            i -= 1;
            if i == 0 {
                break;
            }
            let next_neighbour = current_neighbours
                .iter()
                .find(|neighbour| {
                    conections[neighbour].len() == 3 && !result.values().any(|v| v == *neighbour)
                })
                .unwrap();
            current_neighbours = &conections[next_neighbour];
            result.insert((i + k, j + k), *next_neighbour);
        }

        let next_neighbour = *result.get(&(k, k)).unwrap();
        let neighbours_vec = conections[&next_neighbour].iter().collect::<Vec<&usize>>();
        let [first_neighbour, second_neighbour] = [neighbours_vec[0], neighbours_vec[1]];
        let current_set = HashSet::from([next_neighbour]);
        let intersection = conections
            .get(first_neighbour)
            .unwrap()
            .intersection(conections.get(second_neighbour).unwrap())
            .copied()
            .collect::<HashSet<usize>>();
        first_corner = intersection
            .difference(&current_set)
            .copied()
            .collect::<Vec<usize>>()[0];

        conections =
            erase_border_conections(&result.values().collect::<Vec<&usize>>(), &conections);
    }

    result.insert(
        (size / 2, size / 2),
        conections.keys().map(|x| *x).collect::<Vec<usize>>()[0],
    );

    result
}

fn erase_border_conections(
    to_erase_values: &Vec<&usize>,
    conections: &HashMap<usize, HashSet<usize>>,
) -> HashMap<usize, HashSet<usize>> {
    let mut new_conections = HashMap::new();
    for key in conections.keys() {
        if !to_erase_values.contains(&key) {
            let values = conections
                .get(key)
                .unwrap()
                .iter()
                .filter(|value| !to_erase_values.contains(&value))
                .map(|x| *x)
                .collect::<HashSet<usize>>();
            new_conections.insert(*key, values);
        }
    }
    new_conections
}

fn transpose(grid: &HashMap<(usize, usize), usize>) -> HashMap<(usize, usize), usize> {
    grid.iter()
        .fold(HashMap::new(), |mut acc, (&(i, j), &value)| {
            acc.insert((j, i), value);
            acc
        })
}

fn rotate(grid: &HashMap<(usize, usize), usize>) -> HashMap<(usize, usize), usize> {
    let size = grid.len().isqrt();
    grid.iter()
        .fold(HashMap::new(), |mut acc, (&(i, j), &value)| {
            acc.insert((j, size - 1 - i), value);
            acc
        })
}

fn impose_restrictions(
    grid: &HashMap<(usize, usize), usize>,
    (position_1_abs, position_2_abs, position_3_abs): (Position, Position, Position),
) -> HashMap<(usize, usize), usize> {
    let mut result = grid.clone();
    for _ in 0..2 {
        for _ in 0..4 {
            let position_1 = result.iter().find(|&(_, &value)| value == 1).unwrap().0;
            let position_2 = result.iter().find(|&(_, &value)| value == 2).unwrap().0;
            let position_3 = result.iter().find(|&(_, &value)| value == 3).unwrap().0;
            let is_right_distance_12 = position_1.0 as i32 - position_2.0 as i32
                == position_1_abs.0 as i32 - position_2_abs.0 as i32
                && position_1.1 as i32 - position_2.1 as i32
                    == position_1_abs.1 as i32 - position_2_abs.1 as i32;
            let is_right_distance_23 = position_2.0 as i32 - position_3.0 as i32
                == position_2_abs.0 as i32 - position_3_abs.0 as i32
                && position_2.1 as i32 - position_3.1 as i32
                    == position_2_abs.1 as i32 - position_3_abs.1 as i32;

            if is_right_distance_12 && is_right_distance_23 {
                return result;
            }

            result = rotate(&result);
        }

        result = transpose(&grid);
    }

    unreachable!("");
}

fn find_objective(
    grid: &HashMap<(usize, usize), usize>,
    position_1_abs: Position,
    objective: usize,
) -> Position {
    let position_1 = grid.iter().find(|&(_, &value)| value == 1).unwrap().0;
    let position_2026 = grid
        .into_iter()
        .find(|&(_, &value)| value == objective)
        .unwrap()
        .0;
    let relative_position_1_2026 = (
        position_2026.0 as i32 - position_1.0 as i32,
        position_2026.1 as i32 - position_1.1 as i32,
    );

    (
        (position_1_abs.0 as i32 + relative_position_1_2026.0) as usize,
        (position_1_abs.1 as i32 + relative_position_1_2026.1) as usize,
    )
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let instruction_manual =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");
    let conections = parse_input(&instruction_manual);

    let result1 = find_center(&conections);
    println!("Result part 1: {}", result1);

    let abs_positions = ((47, 30), (29, 59), (56, 35));
    let grid = build_grid(&conections);
    let grid = impose_restrictions(&grid, abs_positions);
    let result2 = find_objective(&grid, abs_positions.0, 2026);
    println!("Result part 2: {},{}", result2.0, result2.1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser() {
        let text = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let result = parse_input(text);
        let expected = HashMap::from([
            (1, HashSet::from([3, 4, 6])),
            (2, HashSet::from([5, 9])),
            (3, HashSet::from([1, 8])),
            (4, HashSet::from([1, 9])),
            (5, HashSet::from([2, 6, 7])),
            (6, HashSet::from([1, 5, 8, 9])),
            (7, HashSet::from([5, 8])),
            (8, HashSet::from([3, 6, 7])),
            (9, HashSet::from([2, 4, 6])),
        ]);
        assert_eq!(result, expected);
    }

    #[test]
    fn center() {
        let text = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let conections = parse_input(text);
        let result = find_center(&conections);
        assert_eq!(result, 6);
    }

    #[test]
    fn seven() {
        let text = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        let conections = parse_input(text);
        let abs_positions = ((11, 20), (10, 22), (12, 20));
        let grid = build_grid(&conections);
        let grid = impose_restrictions(&grid, abs_positions);
        let result = find_objective(&grid, abs_positions.0, 7);
        assert_eq!(result, (12, 22));
    }
}
