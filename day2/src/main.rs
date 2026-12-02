use std::{fs, string};

fn main() {
    let mut totalDistance: i32 = 0;
    println!("Day 2 babyyy");

    let program_elements = read_program();

    for i in 0..program_elements.len() - 1 {
        if let Some(&next) = program_elements.get(i + 1) {
            println!("Going from {} to {}", program_elements[i], next);
            calculate_distance(program_elements[i], next, &mut totalDistance);
        }
    }
    println!("The total distance is {}", totalDistance);
}

fn read_program() -> Vec<char> {
    let PROGRAM_PATH = "../data/day2.txt";

    // Loop through the content of the file
    let content = fs::read_to_string(PROGRAM_PATH)
        .expect("There was an error in reading the content of the data");

    // Split the content
    let mut elements: Vec<char> = content.trim().chars().collect();

    println!(
        "The contents : {} and the length of It : {}",
        content,
        elements.len()
    );

    // As we always start our journey from r
    elements.insert(0, 'r');

    elements
}
fn calculate_distance(
    current_position: char,
    next_position: char,
    totalDistance: &mut i32,
) -> &mut i32 {
    // The main idea here is that we need to calculate the distance between each letter and the other letters
    // So it's better to create a matrix
    // We have 6 main types ( red, orange, yellow, green, blue and violet)
    // Let's follow the manual approach first

    let possible_values: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    // Create the distance matrix
    let mut distance_matrix: [[i32; 6]; 6] = [[0, 0, 0, 0, 0, 0]; 6];

    //Red distance
    distance_matrix[0] = [6, 1, 2, 3, 4, 5];
    distance_matrix[1] = [5, 6, 1, 2, 3, 4];
    distance_matrix[2] = [4, 5, 6, 1, 2, 3];
    distance_matrix[3] = [3, 4, 5, 6, 1, 2];
    distance_matrix[4] = [2, 3, 4, 5, 6, 1];
    distance_matrix[5] = [1, 2, 3, 4, 5, 6];

    // Get the index of the current position
    let currIndex = possible_values
        .iter()
        .position(|&v| v == current_position)
        .unwrap();

    let nextIndex = possible_values
        .iter()
        .position(|&v| v == next_position)
        .unwrap();

    // Add the distance to the total
    let addedDistance = distance_matrix[currIndex][nextIndex];
    println!(
        "The new added Distance {addedDistance} from initialIndex {currIndex} to nextIndex {nextIndex}"
    );
    *totalDistance += addedDistance;
    // Return the totalDistance
    totalDistance
}
