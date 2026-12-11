use std::fs;

#[derive(PartialEq, Debug)]
enum Operation {
    Add(i64),
    Sub(i64),
}

type Condition = (bool, i64);

#[derive(PartialEq, Debug)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    pub fn new(line: &str) -> Self {
        let splitted = line.split(" if acc ").collect::<Vec<&str>>();
        let mut condition = None;
        if splitted.len() > 1 {
            let condition_string = splitted[1];
            condition = Some((
                &condition_string[0..1] == "<",
                condition_string[2..].parse::<i64>().unwrap(),
            ));
        }
        // [6..] removes "acc = "
        let operation_string = &splitted[0][6..];
        let mut words = operation_string.split_ascii_whitespace();
        let operation = if operation_string.contains('+') {
            Operation::Add(words.last().map(|x| x.parse::<i64>().unwrap()).unwrap())
        } else {
            Operation::Sub(words.next().unwrap().parse::<i64>().unwrap())
        };
        Instruction {
            operation,
            condition,
        }
    }

    pub fn execute(&self, acc: i64) -> i64 {
        if let Some((is_lower, limit)) = self.condition
            && (is_lower && acc >= limit || !is_lower && acc <= limit)
        {
            return acc;
        }
        match &self.operation {
            Operation::Add(value) => acc + value,
            Operation::Sub(value) => value - acc,
        }
    }
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let instructions =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    let instructions = instructions.split('\n').map(Instruction::new);
    let result1 = instructions.fold(2026, |acc, instruction| instruction.execute(acc));
    println!("Result part 1: {}", result1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser() {
        let text = [
            "acc = acc + -48 if acc < 460",
            "acc = 1538 - acc",
            "acc = 2109 - acc if acc > 1055",
            "acc = acc + 513",
        ];
        let result = text
            .into_iter()
            .map(Instruction::new)
            .collect::<Vec<Instruction>>();
        let expected = vec![
            Instruction {
                operation: Operation::Add(-48),
                condition: Some((true, 460)),
            },
            Instruction {
                operation: Operation::Sub(1538),
                condition: None,
            },
            Instruction {
                operation: Operation::Sub(2109),
                condition: Some((false, 1055)),
            },
            Instruction {
                operation: Operation::Add(513),
                condition: None,
            },
        ];
        assert_eq!(result, expected);
    }

    #[test]
    fn instruction_add_less() {
        let instruction = Instruction::new("acc = acc + 10 if acc < 100");
        let result = instruction.execute(90);
        let expected = 100;
        assert_eq!(result, expected);
    }
}
