use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::iter::repeat_n;

const EIGHT: u32 = 8;

struct FancyMicrowave {
    cook_time: u32,
}

impl FancyMicrowave {
    pub fn new(cook_time: u32) -> FancyMicrowave {
        FancyMicrowave { cook_time }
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
            let mut fancy_microwave = FancyMicrowave::new(0);
            fancy_microwave.run_program(&combination.into_iter().join(" "))
        })
        .collect::<HashSet<u32>>()
        .iter()
        .sum::<u32>();

    let mut memory = HashMap::<(u32, &str), u32>::new();
    let mut news = HashSet::from([0_u32]);
    let mut previous_results = HashSet::from([0_u32]);
    while !news.is_empty() {
        let mut next_news = HashSet::new();

        news.iter().for_each(|&initial_value| {
            microwave_instructions.iter().for_each(|&instruction| {
                if !memory.keys().contains(&(initial_value, instruction)) {
                    let mut fancy_microwave = FancyMicrowave::new(initial_value);
                    let result = fancy_microwave.run_program(instruction);
                    let result = if result.checked_ilog10().unwrap_or(1) > 3 {
                        initial_value
                    } else {
                        result
                    };
                    memory.insert((initial_value, instruction), result);
                    if !previous_results.contains(&result) {
                        next_news.insert(result);
                        previous_results.insert(result);
                    }
                }
            });
        });

        news = next_news;
    }

    let result2 = memory
        .values()
        .collect::<HashSet<&u32>>()
        .into_iter()
        .sum::<u32>();

    println!("Result 1: {}", result1);
    println!("Result 2: {}", result2);
}
