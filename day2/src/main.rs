use std::{fs, string};

fn main() {
    let mut totalDistance: i32 = 0;
    println!("Day 2 babyyy");

    let mut program_elements = read_program();

    println!(
        "The length of the program elements : {}",
        program_elements.iter().count()
    );

    let new_vec = resort_program(&mut program_elements);

    println!("The new elements of program_elements");

    for i in 0..new_vec.len() - 1 {
        if let Some(&next) = new_vec.get(i + 1) {
            println!("Going from {} to {}", new_vec[i], next);
            totalDistance += calculate_distance(new_vec[i], next);
        }
    }
    println!("The total distance is {}", totalDistance);
}

fn resort_program(initial_vec: &mut Vec<char>) -> Vec<char> {
    let mut distance_matrix: [[i32; 6]; 6] = [[0, 0, 0, 0, 0, 0]; 6];

    let &mut total_distance;
    total_distance = 0;

    // Initiate a new vec that will hold the new order
    let mut new_vec: Vec<char> = vec!['r'];
    let mut current_char: char;

    // Resort the vec based on the distance from the current index

    // The initial vec already has r at the start

    // Return the sorted list for R

    // Get the index of the current positioon
    while (initial_vec.iter().count() != 0) {
        println!(
            "The current length of the initiaVec is {}",
            initial_vec.iter().count()
        );
        SortVec(&mut new_vec, initial_vec);
    }

    new_vec
}

fn SortVec(new_vec: &mut Vec<char>, initial_vec: &mut Vec<char>) {
    println!("Sorting the new_vec");
    let mut to_add = Vec::new();

    let possible_values: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let last = *new_vec.last().expect("New vec is empty");
    let currIndex = possible_values.iter().position(|&v| v == last).unwrap() as i32;

    initial_vec.sort_by_key(|&x| {
        let nextIndex = possible_values.iter().position(|&v| v == x).unwrap() as i32;

        -calculate_distance('r', x)
    });

    // Append the new element to the new Vec
    let mut new_char = initial_vec.remove(0);
    println!("Appending the new char : {}", new_char);
    to_add.push(new_char);
    new_vec.extend(to_add);
}

fn read_program() -> Vec<char> {
    let PROGRAM_PATH = "../data/day2.txt";

    // Loop through the content of the file
    let content = fs::read_to_string(PROGRAM_PATH)
        .expect("There was an error in reading the content of the data");

    // Split the content
    let mut elements: Vec<char> = content.trim().chars().collect();

    // As we always start our journey from r
    // elements.insert(0, 'r');

    elements
}
fn calculate_distance(current_position: char, next_position: char) -> i32 {
    // The main idea here is that we need to calculate the distance between each letter and the other letters
    // So it's better to create a matrix
    // We have 6 main types ( red, orange, yellow, green, blue and violet)
    // Let's follow the manual approach first

    let possible_values: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    // Create the distance matrix
    let mut distance_matrix: [[i32; 6]; 6] = [[0, 0, 0, 0, 0, 0]; 6];

    // Get the index of the current position
    let currIndex = possible_values
        .iter()
        .position(|&v| v == current_position)
        .unwrap() as i32;

    let nextIndex = possible_values
        .iter()
        .position(|&v| v == next_position)
        .unwrap() as i32;

    // Add the distance to the total
    //
    let mut addedDistance: i32;
    if (nextIndex - currIndex != 0) {
        // println!("Result of substraction : {}", nextIndex - currIndex);
        let mut sub_result: i32 = nextIndex - currIndex;
        if (sub_result < 0) {
            sub_result = 6 + sub_result;
        }
        addedDistance = sub_result;
    } else {
        addedDistance = 6;
    }
    // println!(
    //     "The new added Distance {addedDistance} from initialIndex {currIndex} to nextIndex {nextIndex}"
    // );

    // Return the addedDistance
    addedDistance
}
