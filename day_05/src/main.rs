use itertools::Itertools;
use std::collections::HashSet;
use std::fs;
use std::iter::repeat_n;

const EIGHT: u32 = 8;

struct FancyMicrowave {
    cook_time: u32,
}

impl FancyMicrowave {
    pub fn new() -> FancyMicrowave {
        FancyMicrowave { cook_time: 0 }
    }

    fn input(&mut self, value: u32) {
        self.cook_time = 10 * self.cook_time + value;
    }

    fn mul(&mut self, value: u32) {
        self.cook_time *= value;
    }

    fn div(&mut self, value: u32) {
        self.cook_time /= value;
    }

    fn replace(&mut self, from: u32, to: u32) {
        self.cook_time = self
            .cook_time
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse::<u32>()
            .unwrap();
    }

    fn oct(&mut self) {
        let mut octal = 0;
        let mut rest = self.cook_time;
        while rest > 0 {
            let largest_power_of_eight = (0..).find(|i| EIGHT.pow(i + 1) > rest).unwrap();
            let quotient = rest / EIGHT.pow(largest_power_of_eight);
            octal += quotient * 10_u32.pow(largest_power_of_eight);
            rest -= quotient * EIGHT.pow(largest_power_of_eight);
        }
        self.cook_time = octal;
    }

    fn bksp(&mut self) {
        self.div(10);
    }

    pub fn run_program(&mut self, program: &str) -> u32 {
        program.split_whitespace().for_each(|button| {
            let text = button.to_string();
            let content = &text[1..text.len() - 1];
            match content {
                "oct" => self.oct(),
                "bksp" => self.bksp(),
                _ if content.starts_with('*') => {
                    self.mul(content.strip_prefix('*').unwrap().parse::<u32>().unwrap())
                }
                _ if content.starts_with('/') => {
                    self.div(content.strip_prefix('/').unwrap().parse::<u32>().unwrap())
                }
                _ if content.len() > 1 => {
                    let [from, to] = content
                        .split("->")
                        .map(|x| x.parse::<u32>().unwrap())
                        .collect::<Vec<u32>>()[0..=1]
                    else {
                        panic!()
                    };
                    self.replace(from, to)
                }
                _ => self.input(content.parse::<u32>().unwrap()),
            }
        });
        self.cook_time
    }
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let microwave_instructions =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");
    let microwave_instructions = microwave_instructions
        .split_whitespace()
        .collect::<Vec<&str>>();

    let result1 = (0..=3)
        .flat_map(|k| repeat_n(microwave_instructions.iter(), k).multi_cartesian_product())
        .map(|combination| {
            let mut fancy_microwave = FancyMicrowave::new();
            fancy_microwave.run_program(&combination.into_iter().join(" "))
        })
        .collect::<HashSet<u32>>()
        .iter()
        .sum::<u32>();

    println!("Result 1: {}", result1);
}
