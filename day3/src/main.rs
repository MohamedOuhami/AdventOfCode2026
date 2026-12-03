use std::fs;

fn main() {
    println!("Day 3 babyyyyy!");

    let data_matrix: Vec<Vec<bool>> = turn_data_into_matrix();

    check_square_part2(&data_matrix);
}

fn turn_data_into_matrix() -> Vec<Vec<bool>> {
    let mut data_matrix: Vec<Vec<bool>> = Vec::new();

    // Read the data from the file
    let data_path = "../data/day3.txt";

    let contents = fs::read_to_string(data_path).expect("Error reading the data");

    for line in contents.trim().split("\r\n") {
        let mut data_to_insert: Vec<bool> = Vec::new();
        for element in line.trim().split("") {
            // println!("element : {element}");

            if (element == "#") {
                data_to_insert.push(true);
            } else if (element == ".") {
                data_to_insert.push(false);
            }
        }

        data_matrix.push(data_to_insert);
    }

    // for line in data_matrix.iter() {
    //     print!("Line : [");

    //     for element in line.iter() {
    //         print!("{},", element);
    //     }

    //     println!("]");
    // }

    data_matrix
}

fn check_square_part2(data_matrix: &Vec<Vec<bool>>) {
    let mut x_active_distance = 0;
    let mut y_active_distance = 0;

    let mut first_waypoint = (0, 0);
    let mut second_waypoint = (0, 0);

    let mut total_squares: i32 = 0;
    // Loop through each line
    for i in 0..data_matrix.len() {
        // println!("==========");
        // Loop through each element in that line
        // println!("The length of the line : {}", data_matrix[i].iter().count());
        for j in 0..data_matrix[i].len() {
            if (data_matrix[i][j] == true) {
                first_waypoint = (i, j);

                // println!(
                //     "Found our first waypoint at {}/{}",
                //     first_waypoint.0, first_waypoint.1
                // );
                for z in first_waypoint.0..data_matrix.len() {
                    for y in 0..data_matrix[z].len() {
                        // println!("Looking for the second waypoint at {z}/{y}");
                        if (data_matrix[z][y] == true
                            && (z, y) != first_waypoint
                            && !(z == i && y < j))
                        {
                            second_waypoint = (z, y);

                            // println!(
                            //     "Found a second waypoint at {}/{}",
                            //     second_waypoint.0, second_waypoint.1
                            // );

                            // println!("Calculating the distance ....");
                            let mut distance_vector = (
                                second_waypoint.0 as i32 - first_waypoint.0 as i32,
                                second_waypoint.1 as i32 - first_waypoint.1 as i32,
                            );

                            // println!(
                            //     "Calculated the distance vector, y={},x={}",
                            //     distance_vector.1, distance_vector.0
                            // );

                            // println!("Full points to check");
                            // println!("Point 1 : {}/{}", first_waypoint.0, first_waypoint.1);
                            // println!("Point 2 : {}/{}", second_waypoint.0, second_waypoint.1);
                            // println!(
                            //     "Point 3 : {}/{}",
                            //     first_waypoint.0 as i32 + distance_vector.1,
                            //     first_waypoint.1 as i32 - distance_vector.0
                            // );
                            // println!(
                            //     "Point 4 : {}/{}",
                            //     second_waypoint.0 as i32 + distance_vector.1,
                            //     second_waypoint.1 as i32 - distance_vector.0
                            // );

                            let r1 = first_waypoint.0 as i32 + distance_vector.1;
                            let c1 = first_waypoint.1 as i32 - distance_vector.0;
                            let r2 = second_waypoint.0 as i32 + distance_vector.1;
                            let c2 = second_waypoint.1 as i32 - distance_vector.0;

                            let rows = data_matrix.len() as i32;
                            let cols = data_matrix[0].len() as i32;

                            if ((0..rows).contains(&r1)
                                && (0..cols).contains(&c1)
                                && (0..rows).contains(&r2)
                                && (0..cols).contains(&c2))
                            {
                                if (data_matrix[r1 as usize][c1 as usize]
                                    && data_matrix[r2 as usize][c2 as usize])
                                {
                                    // println!("============= Found a valid box");

                                    // Found a full square
                                    total_squares += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    println!("===== TotalSquares : {}", total_squares / 2);
}

fn check_square(data_matrix: &Vec<Vec<bool>>) {
    let mut active_distance = 0;

    let mut total_squares: i32 = 0;
    // Loop through each line
    for i in 0..data_matrix.len() {
        println!("==========");
        // Loop through each element in that line
        println!("The length of the line : {}", data_matrix[i].iter().count());
        for j in 0..data_matrix[i].len() {
            // If this element is true
            if (data_matrix[i][j] == true) {
                // Search on the right to look for another true
                println!("Found a true at {i}/{j}");
                for y in j + 1..data_matrix[i].len() {
                    // println!("At line {i}, found {}", data_matrix[i][y]);
                    if (data_matrix[i][y] == true) {
                        active_distance = y - j;
                        println!("Found another true at {i}/{y} with distance {active_distance}");
                        // break;

                        if (active_distance != 0) {
                            if let (Some(right), Some(below), Some(diag)) = (
                                at(&data_matrix, i, j + active_distance),
                                at(&data_matrix, i + active_distance, j),
                                at(&data_matrix, i + active_distance, j + active_distance),
                            ) {
                                println!(
                                    "right_pos = {}/{} - result = {}",
                                    i + active_distance,
                                    j,
                                    right
                                );
                                println!(
                                    "below_pos = {}/{} - result = {}",
                                    i,
                                    j + active_distance,
                                    below
                                );
                                println!(
                                    "diag_pos = {}/{} - result = {}",
                                    i + active_distance,
                                    j + active_distance,
                                    diag
                                );
                                if (right == true && below == true && diag == true) {
                                    total_squares += 1;
                                    println!(
                                        "Getting the values at {}/{} that have value",
                                        i,
                                        j + active_distance
                                    );
                                }
                            }
                        }
                        active_distance = 0;
                    }
                }
            }

            println!("i={},j={}", i, j);
        }
    }

    println!("==TotalSquares : {}", total_squares);
}

fn at(m: &[Vec<bool>], i: usize, j: usize) -> Option<bool> {
    m.get(i)?.get(j).copied()
}
