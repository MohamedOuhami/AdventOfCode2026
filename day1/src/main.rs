use std::{
    cmp::Reverse,
    fs,
    path::{self, Path},
};

fn main() {
    println!("====== Day 1 Baby =====");

    // Initialize a vector of a tuple
    let mut items: Vec<(i32, i32)> = Vec::new();

    // Read the data into the vector
    read_data_into_vector(&mut items);
    // Count The Items
    count_items(&mut items, true);
}

fn count_items(input: &mut Vec<(i32, i32)>, is_top3: bool) -> (i32, i32, i32) {
    // Initialize the top 3
    let mut top3 = (0, 0, 0);

    // Sort the input by the count
    if is_top3 {
        input.sort_by_key(|pair| Reverse(pair.1));
    } else {
        input.sort_by_key(|pair| pair.1);
    }

    // We need to use .iter to do a read-only burrow of input, and keep the ownership to us
    for vec in input.iter() {
        println!("{} : {}", vec.0, vec.1);
    }

    // input.get returns an Option, so do a check ( If let which is like "match") that It is a Some, and take the value inside the option and put It in a variable named pair
    if let Some(pair) = input.get(0) {
        top3.0 = pair.0;
        println!("{}", top3.0);
    }

    if let Some(pair) = input.get(1) {
        top3.1 = pair.0;

        println!("{}", top3.1);
    }

    if let Some(pair) = input.get(2) {
        top3.2 = pair.0;

        println!("{}", top3.2);
    }

    // Return the top 3

    println!("The multiplication : {}", top3.0 * top3.1 * top3.2);

    top3
}

fn read_data_into_vector(initial_vec: &mut Vec<(i32, i32)>) {
    let path_file = "../data/day1/part1.txt";

    let mut does_data_exist = Path::new(path_file).exists();
    let mut content;

    if does_data_exist {
        content = fs::read_to_string(path_file).expect("The data file is incorrect");
        println!("Contents : \n{}", content);

        // Split the data by CR
        let elements = content.split("\r\n");

        // Fill the initialVec
        'elementloop: for element in elements {
            if element != "" {
                println!("For element {}", element);
                // We reborrow the initialVec
                for tuple in &mut *initial_vec {
                    // If the element exist, add one to its counter
                    if (tuple.0 == element.parse().expect("Not a valid element number")) {
                        // The initialVec here is borrowed, and a borrowed cannot be changed
                        tuple.1 += 1;
                        continue 'elementloop;
                    }
                }

                // If the number does not exist in the initialVec, add It with a count of 1
                initial_vec.push((element.parse().expect("Not a valid initialVec number"), 1));
            }
        }

        // Get the len of the elements and initialVec
        println!("The length of the initialVec {}", initial_vec.len());
    } else {
        eprintln!("The data does not exist");
    }
}
