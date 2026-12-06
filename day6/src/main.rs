use std::{
    cmp::Reverse,
    collections::{HashMap, hash_map},
    fs,
};

fn main() {
    println!("Day 6 babyyy");

    let contents = fs::read_to_string("../data/day6_test.txt").expect("Error reading data");

    let mut points: HashMap<&str, i32> = HashMap::new();

    for line in contents.trim().split("\n") {
        println!("{line:?}");
        let parts: Vec<&str> = line.split("-").collect();
        println!("Instruction : origin:{}/edges:{}", parts[0], parts[1]);
        let origin = parts[0];
        let sides: Vec<&str> = parts[1].split(",").collect();

        // Add origins
        if points.contains_key(origin) {
            if let Some(current_count) = points.get_mut(origin) {
                *current_count += sides.len() as i32;

                println!(
                    "Origin already exists : {origin}, so incrementing its length with the sides length{}",
                    sides.len()
                );
            }
        } else {
            points.insert(origin, sides.len() as i32);

            println!("New origin point found : {origin}");
        }

        // Add sides
        for side in &sides {
            if points.contains_key(side) {
                if let Some(current_count) = points.get_mut(side) {
                    *current_count += 1;

                    println!("Edge already found : {side}, so incrementing its length with 1");
                }
            } else {
                points.insert(side, 1);
                println!("New side point found : {side}");
            }
        }
    }

    let mut final_result: Vec<(&&str, &i32)> = points.iter().collect();
    final_result.sort_by_key(|&(_, v)| Reverse(v));
    println!("{:?}", final_result);
}
