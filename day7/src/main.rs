use std::{collections::HashMap, fs};

use crate::RelationRule::{At, Between, Offset};

fn main() {
    println!("Day 7 babyyy");

    const FILE_PATH: &str = "../data/day7.txt";

    let mut contents = fs::read_to_string(FILE_PATH).expect("Could not find the file");
    let mut rules: HashMap<&str, RelationRule> = HashMap::new();

    for line in contents.trim().split("\r\n") {
        println!("{:?}", line.trim());
        let current_instruction = derive_instruction(line);
        rules.insert(current_instruction.0, current_instruction.1);
        // let calculated_point = calc_position(current_instruction);
    }

    let mut known: HashMap<String, (i32, i32)> = HashMap::new();
    let wanted_position = position_of("SHOVEL", &rules, &mut known);

    println!("The position : {:?}", wanted_position);
}

#[derive(Debug)]
enum RelationRule<'a> {
    At((i32, i32)),
    Offset(&'a str, (i32, i32)),
    Between(&'a str, &'a str),
}

fn position_of(
    name: &str,
    rules: &HashMap<&str, RelationRule>,
    known: &mut HashMap<String, (i32, i32)>,
) -> (i32, i32) {
    if let Some(&position) = known.get(name) {
        return position;
    }
    let position = match rules.get(name).expect("Unknown name") {
        At(p) => *p,
        Offset(who, delta) => (
            position_of(who, rules, known).0 + delta.0,
            position_of(who, rules, known).1 + delta.1,
        ),
        Between(a, b) => {
            let p1 = position_of(a, rules, known);
            let p2 = position_of(b, rules, known);
            ((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2)
        }
    };

    known.insert(name.to_string(), position);
    position
}

fn derive_instruction(tokenString: &str) -> (&str, RelationRule) {
    let tokens: Vec<&str> = tokenString.split(" ").collect();
    let result: (&str, RelationRule);

    if tokens.contains(&"at") {
        // Parse the position
        let positions: Vec<&str> = tokens[3].split(",").collect();
        let (x, y): (i32, i32) = (
            positions[0].parse().expect("Error parsing x"),
            positions[1].parse().expect("Error parsing y"),
        );

        result = (tokens[0], At((x, y)));

        println!("{:?}", result);
    } else if tokens.contains(&"from") {
        let offsets: Vec<&str> = tokens[2].split(",").collect();

        let (x, y): (i32, i32) = (
            offsets[0].parse().expect("Error parsing x"),
            offsets[1].parse().expect("Error parsing y"),
        );

        result = (tokens[0], Offset(tokens[4], (x, y)));

        println!("{:?}", result);
    } else if (tokens.contains(&"between")) {
        result = (tokens[0], Between(tokens[3], tokens[5]));

        println!("{:?}", result);
    } else {
        panic!("Invalid instruction");
    }

    result
}
