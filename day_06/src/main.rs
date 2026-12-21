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
                let mut neighbours_vec = neighbours.iter().collect::<Vec<&usize>>();
                neighbours_vec.sort();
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

fn build_grid(conections: &HashMap<usize, HashSet<usize>>) -> HashMap<Position, usize> {
    let corners = conections
        .iter()
        .filter(|&(_, neigbours)| neigbours.len() == 2)
        .collect::<Vec<(&usize, &HashSet<usize>)>>();
    let size = conections.len().isqrt();
    let &first_corner = corners[0].0;
    let neighbours = corners[0].1.clone();
    let (grid, (_, _)) = (0..size / 2).fold(
        (HashMap::new(), (first_corner, neighbours)),
        |(grid, (current_diagonal, neighbours)), _| {
            let mut neighbours_vec = neighbours.iter().collect::<Vec<&usize>>();
            neighbours_vec.sort();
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
            (grid, (next_diagonal, neighbours))
        },
    );
    grid
}

fn impose_restrictions(grid: &HashMap<(usize, usize), usize>) -> HashMap<(usize, usize), usize> {
    todo!();
}

fn find_objective(grid: &HashMap<(usize, usize), usize>) -> Position {
    todo!();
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

    let grid = build_grid(&conections);
    let grid = impose_restrictions(&grid);
    let result2 = find_objective(&grid);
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
}
