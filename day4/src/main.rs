use std::{fs, mem::discriminant, vec};

fn main() {
    println!("Day 4 babyyyy!");

    // Read the data content
    const PATH_FILE: &str = "../data/day4.txt";

    let contents = fs::read_to_string(PATH_FILE).expect("Error in reading the file");

    // println!("Printing content :\n{contents:?}");

    let data_barcodes = contents.split("\n");

    let fullData: String = data_barcodes.clone().collect();

    let new_data_barcodes = vec![fullData];

    println!("{:?}", new_data_barcodes);

    let mut totalDistance = 0;
    // build_instructions(6);

    // println!("{data_barcodes:?}");
    for bare_barcode in new_data_barcodes {
        let barcode_elements: Vec<char> = bare_barcode.chars().collect();
        // calculate_possibilities(barcode_elements);
        'level: for i in 1..barcode_elements.len() + 1 {
            let instructions = build_instructions(i as u32);

            for instruction in instructions {
                if isInstructionValid(barcode_elements.clone(), instruction.clone()) {
                    // println!("Found valid at length {}", instruction.len());
                    totalDistance += instruction.len();
                    break 'level;
                }
            }
        }
    }

    println!("Distance {totalDistance:?}");
}

fn calculate_possibilities(bare_barcode: Vec<char>) {
    let color_options: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    println!(
        "The possible combination for this barcode is : {}",
        color_options.len().pow(bare_barcode.len() as u32)
    );
}

fn isInstructionValid(barcode: Vec<char>, instructions: Vec<char>) -> bool {
    let mut copied_instructions = instructions.clone();
    let barcode_length = barcode.len();
    let instructions_length = copied_instructions.len();

    let factor = barcode_length / instructions_length + 1;
    let difference = instructions_length * factor - barcode_length;

    let mut isValid = true;
    //
    //     println!(
    //         "The factor between barcode_length:{barcode_length} and instructions_length:{instructions_length} {factor:?}"
    //     );

    // Repeat the instructions
    copied_instructions = copied_instructions.repeat(factor);

    // Remove the last 2 elements
    copied_instructions.truncate(copied_instructions.len() - difference);

    for i in 1..barcode.len() + 1 {
        if (can_work(&barcode, i)) {
            // This can work
            println!("The length that works is : {i}");
            break;
        }
    }

    // println!(
    //     "Instructions : {:?} / Barcode : {:?} / Validity : {}",
    //     copied_instructions, barcode, isValid
    // );
    isValid
}
fn build_instructions(level: u32) -> Vec<Vec<char>> {
    // We set the list of color options we can work with
    let color_options: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    // Our result variable that will hold a vec of vec of chars
    // Each inner vector, holds the instructions we will have in order
    let mut result: Vec<Vec<char>> = vec![vec![]];

    // For each level
    for i in 0..level {
        // We set the new_box that we will work with for this level
        let mut new_box: Vec<Vec<char>> = vec![];

        // We gonna loop through the instructions combinations we already have
        for tower in &mut result.clone() {
            // And loop through the color
            for color in color_options.iter() {
                // Make a copy of the current instruction combination
                let mut copied_tower = tower.clone();

                // Push the new color to It
                copied_tower.push(*color);

                // Add the new instructions combination to our new box
                new_box.push(copied_tower);
            }
        }

        // When we finish, we put the new instructions that we made from the prexisting one
        result = new_box;

        // Rince and Repeat
        // println!("big_result became : {:?}", result);
    }

    result
}

fn can_work(barcode: &[char], n: usize) -> bool {
    // Create a blank form
    let mut form: Vec<Option<char>> = vec![None; n];

    // Go through the barcode
    for (position, &colour) in barcode.iter().enumerate() {
        // Get the slot at which I have reached
        let slot = position % n;

        // If the slot already exists and it's different than the current color, then it's not good as 2 position cannot have different colors
        // Only take the known colours, hence the != '?'
        if form[slot].is_some() && form[slot] != Some(colour) && colour != '?' {
            return false;
        }

        if (colour != '?') {
            form[slot] = Some(colour);
        }
    }

    return true;
}
