use std::fs;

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
    password_length = length_text[1].trim().parse().expect("Error parsing length");

    let mut i = 1;
    while (seed.len() < password_length + password_start_position) {
        generate_string(&mut seed, i);
        i += 1;
    }

    find_password(&mut seed, password_start_position, password_length);

    let password: &str = &seed.to_string();

    println!(
        "seed : {:?} - Start position : {} - Length : {}",
        seed, password_start_position, password_length
    );

    println!("Final password = {}", password);
}

fn find_password(final_seed: &mut String, start_position: usize, length: usize) {
    println!(
        "Finding password from start_position : {} to final_position : {}",
        start_position - 1,
        start_position + length - 1
    );

    let new_password_characters = final_seed
        .get(start_position - 1..start_position - 1 + length)
        .expect("Error finding the password");

    *final_seed = String::from(new_password_characters);

    println!("After splitting {:?}", final_seed);
}

fn generate_string(seed: &mut String, finger: usize) {
    let mut new_characters: Vec<char> = vec![];

    new_characters = seed
        .get(finger - 1..2 * finger - 1)
        .expect("Error finding substring")
        .chars()
        .collect();

    println!("{:?}", new_characters);

    new_characters.reverse();
    for c in new_characters {
        seed.push(c);
    }
}
