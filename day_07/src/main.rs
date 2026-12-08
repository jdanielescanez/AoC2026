use std::collections::HashMap;
use std::fs;
use std::sync::OnceLock;

type PositionId = String;
type Position = (i32, i32);
type InstructionTable = HashMap<PositionId, LocationType>;
static INSTRUCTION_TABLE: OnceLock<InstructionTable> = OnceLock::new();

#[derive(Debug, PartialEq)]
enum LocationType {
    Absolute(Position),
    Relative(Position, PositionId),
    Between(PositionId, PositionId),
}

fn parse_instruction(instruction: &str) -> (PositionId, LocationType) {
    if instruction.contains(" is at ") {
        let splitted = instruction.split(" is at ").collect::<Vec<&str>>();
        let position_id = splitted[0];
        let position = splitted[1]
            .split(',')
            .map(|x| x.parse::<i32>().unwrap())
            .collect::<Vec<i32>>();
        return (
            position_id.to_string(),
            LocationType::Absolute((position[0], position[1])),
        );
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
        return (
            main_id.to_string(),
            LocationType::Relative((position[0], position[1]), position_id.to_string()),
        );
    }
    if instruction.contains(" is between ") {
        let splitted = instruction.split(" is between ").collect::<Vec<&str>>();
        let main_id = splitted[0];
        let ids = splitted[1].split(" and ").collect::<Vec<&str>>();
        return (
            main_id.to_string(),
            LocationType::Between(ids[0].to_string(), ids[1].to_string()),
        );
    }
    unreachable!("An instruction must be of a valid type")
}

fn find_position(objective: &str) -> Position {
    let location_instructions = INSTRUCTION_TABLE.get().unwrap();
    let next_step = location_instructions.get(&objective.to_string()).unwrap();
    match next_step {
        LocationType::Absolute(position) => *position,
        LocationType::Relative(displacement, position_id) => {
            let position = find_position(position_id);
            (position.0 + displacement.0, position.1 + displacement.1)
        }
        LocationType::Between(position_id1, position_id2) => {
            let position1 = find_position(position_id1);
            let position2 = find_position(position_id2);
            (
                (position1.0 + position2.0) / 2,
                (position1.1 + position2.1) / 2,
            )
        }
    }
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
        .map(parse_instruction)
        .collect::<InstructionTable>();
    INSTRUCTION_TABLE.set(location_instructions).unwrap();

    let result1 = find_position("SHOVEL");
    println!("Result part 1: {:?}", result1);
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
            .map(parse_instruction)
            .collect::<Vec<(PositionId, LocationType)>>();
        let expected = vec![
            ("A".to_string(), LocationType::Absolute((10606, 13707))),
            (
                "B".to_string(),
                LocationType::Relative((17, -161), "A".to_string()),
            ),
            (
                "C".to_string(),
                LocationType::Relative((-91, 60), "D".to_string()),
            ),
            ("E".to_string(), LocationType::Absolute((10379, 13888))),
            (
                "G".to_string(),
                LocationType::Relative((0, 0), "H".to_string()),
            ),
            (
                "SHOVEL".to_string(),
                LocationType::Between("F".to_string(), "C".to_string()),
            ),
            ("F".to_string(), LocationType::Absolute((9960, 13817))),
            (
                "D".to_string(),
                LocationType::Between("E".to_string(), "B".to_string()),
            ),
        ];
        assert_eq!(result, expected);
    }
}
