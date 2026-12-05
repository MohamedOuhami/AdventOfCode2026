use std::{fmt::format, fs, result};

fn main() {
    println!("Day 5 lesgoooo");

    // Read the content of the data
    const PATH_FILE: &str = "../data/day5.txt";
    let data = fs::read_to_string(PATH_FILE).expect("Could not read the data");

    let mut result: String = String::new();
    result.push('0');

    let instructions = data.trim().split(" ").collect();

    let mut all_number: Vec<u32> = vec![];
    for i in 0..4 {
        let possible_combinations = create_combinations(&instructions, i);

        // Make all the possible combinations

        for combination in possible_combinations {
            result = String::new();
            result.push('0');

            println!("Reached combination : {:?}", combination);
            for button in combination {
                // press_button(button);
                let bare_button = button
                    .strip_prefix("[")
                    .expect("Error stripping prefix")
                    .strip_suffix("]")
                    .expect("Error stripping suffix");

                if (bare_button.parse::<u32>().is_ok()) {
                    append(bare_button, &mut result);
                } else {
                    // We do not append, but we do changes on the result
                    let operation = bare_button.chars().nth(0).expect("Error getting operation");
                    if (operation == '*') {
                        multiply(
                            bare_button.strip_prefix('*').expect("Error stripping"),
                            &mut result,
                        );
                    } else if (operation == '/') {
                        divide(
                            bare_button.strip_prefix('/').expect("Error stripping"),
                            &mut result,
                        );
                    } else {
                        if bare_button.contains("-") {
                            replace(bare_button, &mut result);
                        } else if (bare_button == "oct") {
                            octal(&mut result);
                        } else if (bare_button == "bksp") {
                            backspace(&mut result);
                        }
                    }
                }
            }

            println!("{:?}", result);
            // Parse the result
            let parsed_result: u32 = result.parse().unwrap();

            if (!all_number.contains(&parsed_result)) {
                all_number.push(parsed_result)
            }
        }
    }

    let mut final_result = 0;
    for e in all_number {
        final_result += e;
    }
    println!("Final result = {final_result}");
}

fn create_combinations<'a>(all_instructions: &Vec<&'a str>, level: u32) -> Vec<Vec<&'a str>> {
    let mut towers: Vec<Vec<&str>> = vec![vec![]];

    for i in 0..level {
        let mut new_tower: Vec<Vec<&str>> = vec![];
        for tower in &mut towers.clone() {
            for element in all_instructions.iter() {
                let mut copied_tower = tower.clone();

                copied_tower.push(*element);

                new_tower.push(copied_tower);
            }
        }

        towers = new_tower;
    }

    towers
}

fn replace(button: &str, result: &mut String) {
    let original_char = button
        .chars()
        .nth(0)
        .expect("Failed to find the original char");
    let new_char = button.chars().nth(3).expect("Failed to find the new char");
    // println!(
    //     "Changing the originachar = {:?} with the new char = {:?}",
    //     original_char, new_char
    // );
    // let new_result = result.parse::<u32>().unwrap() / button.parse::<u32>().unwrap();
    *result = result
        .chars()
        .map(|c| if c == original_char { new_char } else { c })
        .collect();
}

fn octal(result: &mut String) {
    let number = result.parse::<u32>().expect("Error parsing the number");
    // println!("Bringing the octal of the result : {:o}", number);
    // let new_result = result.parse::<u32>().unwrap() / button.parse::<u32>().unwrap();
    *result = format!("{number:o}");
}

fn backspace(result: &mut String) {
    let new_result = result.pop().expect("Error popping");
    if (result.len() == 0) {
        result.push('0');
    }
}

fn divide(button: &str, result: &mut String) {
    // println!("Dividing new_result={:?} and button={:?}", result, button);
    let new_result = result.parse::<u32>().unwrap() / button.parse::<u32>().unwrap();
    *result = new_result.to_string()
}

fn multiply(button: &str, result: &mut String) {
    // println!(
    //     "Multiplying new_result={:?} and button={:?}",
    //     result, button
    // );
    let new_result = result.parse::<u32>().unwrap() * button.parse::<u32>().unwrap();
    *result = new_result.to_string()
}

fn append(button: &str, result: &mut String) {
    if (result != "0") {
        *result += button;
    } else {
        let mut new_result = String::new();
        new_result += button;
        *result = new_result;
    }
}
