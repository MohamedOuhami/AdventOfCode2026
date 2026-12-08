use std::{fs, result};

fn main() {
    println!("Day 8 babyyy");

    const PATH_FILE: &str = "../data/day8.txt";
    let mut seed: String;
    let mut password_start_position: usize = 0;
    let mut password_length: usize = 0;

    let content_text = fs::read_to_string(PATH_FILE).expect("Error reading data");
    let contents: Vec<&str> = content_text.trim().split("\r\n").collect();

    // Fill the needed data
    let seed_text: Vec<&str> = contents[0].split(":").collect();
    let start_text: Vec<&str> = contents[1].split(":").collect();

    let length_text: Vec<&str> = contents[2].split(":").collect();
    seed = String::from(seed_text[1].trim());
    password_start_position = start_text[1]
        .trim()
        .parse()
        .expect("Error parsing start position");

    password_start_position += 100000000000000;

    password_length = length_text[1].trim().parse().expect("Error parsing length");

    let mut password = String::new();

    for offset in 0..password_length {
        let mut index = password_start_position + offset;

        find_source(&mut index, seed.len());
        let character = seed
            .chars()
            .nth(index - 1)
            .expect("Could not find character");

        password.push(character);
    }

    println!("Final password = {}", password);
    // while i < password_start_position + password_length {
    //     curr_seed = generate_string(&curr_seed, i);
    //     i += 1;
    // }
    // while (i < password_length + password_start_position) {
    //     println!(
    //         "current sum i : {} / password_start + length : {}",
    //         i,
    //         password_length + password_start_position
    //     );
    //     // i += i;
    //     generate_string(&mut seed, i);
    //     i += 1;
    // }

    // find_password(&mut curr_seed, password_start_position, password_length);

    // let password: &str = &curr_seed.to_string();

    // println!(
    //     "seed : {:?} - Start position : {} - Length : {}",
    //     seed, password_start_position, password_length
    // );

    // println!("Final password = {}", password);
}

fn find_source(p: &mut usize, seed_length: usize) {
    while *p > seed_length {
        // println!("For p : {}", p);
        let mut i: usize = 0;

        let mut result = 0;
        while (true) {
            result = seed_length + i * (i + 1) / 2;
            // println!("Calculatee result : {} with i:{}", result, i);
            if (result >= *p) {
                break;
            }

            i += 1;
        }

        *p = result + i - *p;

        // println!("First step that reached p : {}", result);
    }

    // println!("The mirror is {}", p);
}

fn find_password(final_seed: &mut String, start_position: usize, length: usize) {
    // println!(
    //     "Finding password from start_position : {} to final_position : {}",
    //     start_position - 1,
    //     start_position + length - 1
    // );

    let new_password_characters = final_seed
        .get(start_position - 1..start_position - 1 + length)
        .expect("Error finding the password");

    *final_seed = String::from(new_password_characters);

    // println!("After splitting {:?}", final_seed);
}

fn generate_string(seed: &String, finger: usize) -> String {
    let mut new_characters: Vec<char> = vec![];
    let mut new_seed: String = String::new();

    println!("Finger : {} with seed : {}", finger, seed);
    new_characters = seed
        .get(finger - 1..finger * 2 - 1)
        .expect("Error finding substring")
        .chars()
        .collect();

    println!("New characters {:?}", new_characters);

    new_characters.reverse();

    // Remove the other characters
    new_seed += seed;
    new_seed.extend(new_characters);
    // seed.replace_range((0..finger), "");
    // for c in new_characters {
    //     seed.push(c);
    // }

    println!("New seed : {:?}", new_seed);
    new_seed
}
