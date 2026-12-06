use std::{collections::HashMap, fs};

fn main() {
    println!("Day 6 babyyy");

    let contents = fs::read_to_string("../data/day6.txt").expect("Error reading data");

    let mut links: HashMap<&str, Vec<&str>> = HashMap::new();

    for line in contents.trim().split("\n") {
        // println!("{line:?}");
        let parts: Vec<&str> = line.split("-").collect();
        // println!("Instruction : origin:{}/edges:{}", parts[0], parts[1]);
        let origin = parts[0];
        let sides: Vec<&str> = parts[1].split(",").collect();

        for side in sides {
            links.entry(origin).or_default().push(side);
            links.entry(side).or_default().push(origin);
        }
    }

    let mut scores: HashMap<&str, i32> = HashMap::new();
    for entry in links.keys() {
        scores.insert(entry, calc_eccentricity(&links, *entry));
    }

    // println!("Scores : {:?}", scores);
    let center = scores
        .iter()
        .min_by_key(|x| x.1)
        .expect("Error finding min")
        .0;
    println!("Center : {:?}", center);
}

fn calc_eccentricity(links: &HashMap<&str, Vec<&str>>, start: &str) -> i32 {
    let mut visited_nodes: HashMap<&str, i32> = HashMap::new();
    if let Some(node) = links.get(start) {
        let mut waiting: Vec<&str> = vec![start];

        visited_nodes.insert(start, 0);
        let mut finger: usize = 0;

        while finger < waiting.len() {
            // println!("Looking at {}", waiting[finger]);
            let node = waiting[finger];
            let current = visited_nodes[node];
            for neighbour in &links[node] {
                // Add It to the visited nodes
                // println!("Looking at neighbour {}", neighbour);
                if !visited_nodes.contains_key(neighbour) {
                    // println!(
                    //     "Visited neighbour {} with distance {}",
                    //     neighbour,
                    //     current + 1
                    // );
                    visited_nodes.insert(*neighbour, current + 1);
                    waiting.push(*neighbour);
                }
            }
            finger += 1;
        }
    }

    let score = visited_nodes.values().max().expect("Error getting max");
    // println!("The furthest distance : {:?}", score);

    *score
}
