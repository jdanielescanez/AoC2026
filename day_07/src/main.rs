use std::collections::HashMap;
use std::fs;
use std::sync::OnceLock;

type Id = String;
type Position = (i32, i32);
type InstructionTable = HashMap<Id, Vec<Instruction>>;
static INSTRUCTION_TABLE: OnceLock<InstructionTable> = OnceLock::new();

#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord)]
enum Instruction {
    Absolute(Position),
    Relative(Position, Id),
    Between(Id, Id),
}

fn parse_instruction(instruction: &str) -> Vec<(Id, Instruction)> {
    if instruction.contains(" is at ") {
        let splitted = instruction.split(" is at ").collect::<Vec<&str>>();
        let position_id = splitted[0];
        let position = splitted[1]
            .split(',')
            .map(|x| x.parse::<i32>().unwrap())
            .collect::<Vec<i32>>();
        return vec![(
            position_id.to_string(),
            Instruction::Absolute((position[0], position[1])),
        )];
    }
    if instruction.contains(" from ") {
        let splitted = instruction.split(" from ").collect::<Vec<&str>>();
        let position_id = splitted[1];
        let main_id_and_position = splitted[0].split(" is ").collect::<Vec<&str>>();
        let main_id = main_id_and_position[0];
        let position = main_id_and_position[1]
            .split(',')
            .map(|x| x.parse::<i32>().unwrap())
            .collect::<Vec<i32>>();
        return vec![
            (
                main_id.to_string(),
                Instruction::Relative((position[0], position[1]), position_id.to_string()),
            ),
            (
                position_id.to_string(),
                Instruction::Relative((-position[0], -position[1]), main_id.to_string()),
            ),
        ];
    }
    if instruction.contains(" is between ") {
        let splitted = instruction.split(" is between ").collect::<Vec<&str>>();
        let main_id = splitted[0];
        let ids = splitted[1].split(" and ").collect::<Vec<&str>>();
        return vec![(
            main_id.to_string(),
            Instruction::Between(ids[0].to_string(), ids[1].to_string()),
        )];
    }
    unreachable!("An instruction must be of a valid type")
}

fn find_position(objective: &str) -> Position {
    INSTRUCTION_TABLE
        .get()
        .unwrap()
        .get(&objective.to_string())
        .unwrap()
        .iter()
        .map(|next_step| match next_step {
            Instruction::Absolute(position) => *position,
            Instruction::Relative(displacement, position_id) => {
                let position = find_position(dbg!(position_id));
                (position.0 + displacement.0, position.1 + displacement.1)
            }
            Instruction::Between(position_id1, position_id2) => {
                let position1 = find_position(position_id1);
                let position2 = find_position(position_id2);
                (
                    (position1.0 + position2.0) / 2,
                    (position1.1 + position2.1) / 2,
                )
            }
        })
        .collect::<Vec<Position>>()[0]
}

fn main() {
    let input_filename = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Please, provide the input file as argument");
        std::process::exit(1)
    });
    let location_instructions =
        fs::read_to_string(input_filename).expect("Should have been able to read the file");

    let location_instructions = location_instructions
        .split('\n')
        .flat_map(parse_instruction)
        .collect::<Vec<(Id, Instruction)>>();
    let location_instructions = location_instructions.into_iter().fold(
        InstructionTable::new(),
        |mut acc, (position_id, loc)| {
            acc.entry(position_id)
                .and_modify(|v| {
                    v.push(loc.clone());
                    v.sort()
                })
                .or_insert(vec![loc]);
            acc
        },
    );
    INSTRUCTION_TABLE.set(location_instructions).unwrap();

    let result1 = find_position("SHOVEL");
    println!("Result part 1: {:?}", result1);

    let result2 = find_position("X");
    println!("Result part 2: {:?}", result2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser() {
        let text = [
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
        ];
        let result = text
            .into_iter()
            .flat_map(parse_instruction)
            .collect::<Vec<(Id, Instruction)>>();
        let expected = vec![
            ("A".to_string(), Instruction::Absolute((10606, 13707))),
            (
                "B".to_string(),
                Instruction::Relative((17, -161), "A".to_string()),
            ),
            (
                "C".to_string(),
                Instruction::Relative((-91, 60), "D".to_string()),
            ),
            ("E".to_string(), Instruction::Absolute((10379, 13888))),
            (
                "G".to_string(),
                Instruction::Relative((0, 0), "H".to_string()),
            ),
            (
                "SHOVEL".to_string(),
                Instruction::Between("F".to_string(), "C".to_string()),
            ),
            ("F".to_string(), Instruction::Absolute((9960, 13817))),
            (
                "D".to_string(),
                Instruction::Between("E".to_string(), "B".to_string()),
            ),
        ];
        assert_eq!(result, expected);
    }
}
