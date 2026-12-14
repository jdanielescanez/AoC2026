use std::fs;

#[derive(PartialEq)]
enum Element {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Element {
    pub fn new(symbol: char) -> Self {
        match symbol {
            '.' => Element::Path,
            '#' => Element::Crystal,
            '@' => Element::Robot,
            'S' => Element::Shelter,
            _ => panic!("Invalid symbol: {}", symbol),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    pub fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Right => Direction::Left,
            Direction::Left => Direction::Right,
        }
    }
}

type Path = Vec<Direction>;
type Position = (usize, usize);

struct Region {
    elements: Vec<Vec<Element>>,
    robot_positions: Vec<Position>,
    shelter_positions: Vec<Position>,
    rows: usize,
    cols: usize,
}

impl Region {
    pub fn new(elements: Vec<Vec<Element>>) -> Self {
        let rows = elements.len();
        let cols = elements[0].len();

        let robot_positions = find_element(&elements, &Element::Robot);
        let shelter_positions = find_element(&elements, &Element::Shelter);

        Region {
            elements,
            robot_positions,
            shelter_positions,
            rows,
            cols,
        }
    }

    pub fn get_optimal_paths(&self) -> Vec<Path> {
        self.robot_positions
            .iter()
            .flat_map(|robot_position| {
                self.shelter_positions
                    .iter()
                    .filter_map(|shelter_position| {
                        self.try_to_get_optimal_path(robot_position, shelter_position, &vec![])
                    })
            })
            .collect::<Vec<Path>>()
    }

    fn _set(&mut self, position: Position, element: Element) {
        self.elements[position.0][position.1] = element;
    }

    fn get(&self, position: &Position) -> &Element {
        &self.elements[position.0][position.1]
    }

    fn try_to_get_optimal_path(
        &self,
        from: &Position,
        to: &Position,
        previous_path: &Path,
    ) -> Option<Path> {
        if from == to {
            return Some(previous_path.to_vec());
        }

        let previous_direction = previous_path.iter().last();

        [
            Direction::Up,
            Direction::Right,
            Direction::Down,
            Direction::Left,
        ]
        .into_iter()
        .filter(|direction| {
            if let Some(previous_direction) = previous_direction {
                direction != &previous_direction.opposite()
            } else {
                true
            }
        })
        .map(|direction| (direction.clone(), self.move_robot(from, &direction)))
        .filter_map(|(direction, current_position)| {
            if let Some(new_from) = current_position {
                let mut previous_path = previous_path.clone();
                previous_path.push(direction);
                self.try_to_get_optimal_path(&new_from, to, &previous_path)
            } else {
                None
            }
        })
        .next()
    }

    fn move_robot(&self, &(row, col): &Position, direction: &Direction) -> Option<Position> {
        let (new_row, new_col) = match direction {
            Direction::Up => (row.checked_sub(1), Some(col)),
            Direction::Right => (Some(row), Some(col + 1)),
            Direction::Down => (Some(row + 1), Some(col)),
            Direction::Left => (Some(row), col.checked_sub(1)),
        };
        if let (Some(new_row), Some(new_col)) = (new_row, new_col)
            && new_row < self.rows
            && new_col < self.cols
        {
            let new_position = (new_row, new_col);
            if self.get(&new_position) == &Element::Path
                || self.get(&new_position) == &Element::Shelter
            {
                return Some(new_position);
            }
        }
        None
    }
}

fn find_element(elements: &[Vec<Element>], element: &Element) -> Vec<Position> {
    elements
        .iter()
        .enumerate()
        .flat_map(|(i, line)| {
            line.iter()
                .enumerate()
                .filter_map(move |(j, current_element)| {
                    if current_element == element {
                        Some((i, j))
                    } else {
                        None
                    }
                })
        })
        .collect::<Vec<Position>>()
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let regions_string =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    let regions = regions_string
        .split("\n\n")
        .map(|region| {
            let region = region
                .split('\n')
                .map(|line| line.chars().map(Element::new).collect::<Vec<Element>>())
                .collect::<Vec<Vec<Element>>>();
            Region::new(region)
        })
        .collect::<Vec<Region>>();

    let result1 = regions
        .iter()
        .map(|region| {
            region
                .get_optimal_paths()
                .into_iter()
                .map(|path| path.len())
                .sum::<usize>()
        })
        .product::<usize>();
    println!("Result part 1: {}", result1);
}
