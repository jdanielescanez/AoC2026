use std::fs;

#[derive(Clone, PartialEq, Debug)]
struct Tile {
    symbol: char,
    up: Option<bool>,
    right: Option<bool>,
    down: Option<bool>,
    left: Option<bool>,
}

impl Tile {
    pub fn new(symbol: char) -> Self {
        let (up, right, down, left) = match symbol {
            '.' => (None, None, None, None),
            '#' => (Some(false), Some(false), Some(false), Some(false)),
            '|' => (Some(true), Some(false), Some(true), Some(false)),
            '-' => (Some(false), Some(true), Some(false), Some(true)),
            'F' => (Some(false), Some(true), Some(true), Some(false)),
            '7' => (Some(false), Some(false), Some(true), Some(true)),
            'L' => (Some(true), Some(true), Some(false), Some(false)),
            'J' => (Some(true), Some(false), Some(false), Some(true)),
            _ => panic!("Invalid symbol: {}", symbol),
        };
        Tile {
            symbol,
            up,
            right,
            down,
            left,
        }
    }

    pub fn deduce(&mut self) {
        if self.symbol == '.' {
            let symbol = match (self.up, self.right, self.down, self.left) {
                (None, None, None, None) => '.',
                (Some(false), Some(false), Some(false), Some(false)) => '#',

                (Some(true), _, Some(true), _) | (_, Some(false), _, Some(false)) => '|',
                (_, Some(true), _, Some(true)) | (Some(false), _, Some(false), _) => '-',
                (_, Some(true), Some(true), _) | (Some(false), _, _, Some(false)) => 'F',
                (_, _, Some(true), Some(true)) | (Some(false), Some(false), _, _) => '7',
                (Some(true), Some(true), _, _) | (_, _, Some(false), Some(false)) => 'L',
                (Some(true), _, _, Some(true)) | (_, Some(false), Some(false), _) => 'J',

                _ => '.',
            };
            if symbol != '.' {
                *self = Tile::new(symbol);
            }
        }
    }
}

struct Mainboard {
    tiles: Vec<Vec<Tile>>,
}

impl Mainboard {
    pub fn new(tiles: Vec<Vec<Tile>>) -> Self {
        let mut tiles = tiles.clone();
        tiles.iter_mut().next().iter_mut().for_each(|first_row| {
            first_row.iter_mut().for_each(|tile| {
                tile.up = Some(false);
            })
        });

        tiles.iter_mut().for_each(|row| {
            let cols = row.len();
            row[0].left = Some(false);
            row[cols - 1].right = Some(false);
        });

        tiles.iter_mut().last().iter_mut().for_each(|last_row| {
            last_row.iter_mut().for_each(|tile| {
                tile.down = Some(false);
            })
        });
        Mainboard { tiles }
    }

    pub fn deduce(&mut self) {
        let prev_tiles = self.tiles.clone();

        self.spread_directions();
        self.tiles
            .iter_mut()
            .for_each(|row| row.iter_mut().for_each(|tile| tile.deduce()));

        if prev_tiles != self.tiles {
            self.deduce();
        }
    }

    fn spread_directions(&mut self) {
        let rows = self.tiles.len();
        let cols = self.tiles[0].len();

        for i in 0..rows - 1 {
            for j in 0..cols {
                if let Some(tile1_down) = self.tiles[i][j].down {
                    self.tiles[i + 1][j].up = Some(tile1_down);
                }

                if let Some(tile2_up) = self.tiles[i + 1][j].up {
                    self.tiles[i][j].down = Some(tile2_up);
                }
            }
        }

        for i in 0..rows {
            for j in 0..cols - 1 {
                if let Some(row1_right) = self.tiles[i][j].right {
                    self.tiles[i][j + 1].left = Some(row1_right);
                }

                if let Some(row2_left) = self.tiles[i][j + 1].left {
                    self.tiles[i][j].right = Some(row2_left);
                }
            }
        }
    }

    pub fn get_microseconds(&self) -> usize {
        let rows = self.tiles.len();
        let cols = self.tiles[0].len();

        (0..rows)
            .flat_map(move |i| {
                (0..cols).map(move |j| {
                    let base = match self.tiles[i][j].symbol {
                        '|' => 2,
                        '-' => 3,
                        'F' => 5,
                        '7' => 7,
                        'L' => 11,
                        'J' => 13,
                        _ => 0,
                    };

                    base * (1 + i + 1000 * j)
                })
            })
            .sum()
    }

    pub fn _print(&self) {
        self.tiles.iter().for_each(|row| {
            row.iter().for_each(|tile| print!("{}\n", tile.symbol));
        });
    }
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let mainboard_string =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    let mainboard = mainboard_string
        .split("\n")
        .map(|line| line.chars().map(Tile::new).collect::<Vec<Tile>>())
        .collect::<Vec<Vec<Tile>>>();
    let mut mainboard = Mainboard::new(mainboard);
    mainboard.deduce();

    let result1 = mainboard.get_microseconds();
    println!("Result part 1: {}", result1);
}
