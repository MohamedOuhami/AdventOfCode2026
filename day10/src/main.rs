use std::{
    collections::{HashMap, VecDeque},
    fs,
    path::Component::RootDir,
};

fn main() {
    println!("Day 10 babyyy !!!");

    const FILE_PATH: &str = "../data/day10.txt";

    let contents = fs::read_to_string(FILE_PATH).expect("Error reading data");

    let fields: Vec<&str> = contents.split("\r\n\r\n").collect();

    let mut result: i64 = 1;
    for (i, field) in fields.iter().enumerate() {
        // println!("Creating the adjacency {:?}===", fields[i]);
        let (adjacency_list, (robots, shelters)) = create_adjacency_list(String::from(fields[i]));

        // println!("Fetched robots : {:?} / shelters : {:?}", robots, shelters);
        let mut total_distance = 0;
        for robot in &robots {
            let distance = calculateSteps(robot, &shelters, &adjacency_list);
            // println!("=========== Distance : {}", distance);

            total_distance += distance;
        }

        result *= total_distance as i64;
    }

    println!("The final result : {result}");
}

fn calculateSteps(
    start_position: &Point,
    shelters: &Vec<Point>,
    adjacency_list: &HashMap<Point, Vec<Point>>,
) -> i32 {
    let mut my_deque: VecDeque<Point> = VecDeque::new();
    let mut visited: Vec<Point> = vec![];

    let mut came_from: HashMap<Point, Point> = HashMap::new();

    my_deque.push_back(start_position.clone()); // First one inserted
    'outer: while (!my_deque.is_empty()) {
        let current_point: Point = my_deque.pop_front().expect("Could not pop front");

        if (!visited.contains(&current_point)) {
            visited.push(start_position.clone());
        }

        let neighbors = &adjacency_list[&current_point];

        // println!(
        //     "Found the current point {:?} neighbours : {:?}",
        //     current_point, neighbors
        // );

        for neighbor in neighbors {
            // println!("Pushing back {:?}", neighbor);

            if neighbor.content != '#' && !visited.contains(neighbor) {
                came_from.insert(*neighbor, current_point);
                // println!("Found a valid neighbour : {:?}", neighbor);
                my_deque.push_back(*neighbor);

                // println!("Deque became : {:?}", my_deque);
                visited.push(*neighbor);

                if neighbor.content == 'S' {
                    // println!(
                    //     "Found the shelter after visiting : {} points which are {:?}",
                    //     visited.len(),
                    //     visited
                    // );
                    break 'outer;
                }
            }
        }
    }

    // println!("The came from hashmap : {:?}", came_from);

    let mut distance = 0;

    let mut distance_vector: HashMap<Point, i32> = HashMap::new();

    // println!("Found {} shelters", shelters.len());
    for shelter in shelters {
        // println!("===== For shelter : {:?}", shelter);
        let mut current_pointer = shelter;

        let shelter_exists: bool = came_from.contains_key((current_pointer));

        if shelter_exists {
            distance = 0;
        }
        'pointer_loop: while current_pointer != start_position {
            if (!came_from.contains_key(current_pointer)) {
                break 'pointer_loop;
            }
            // println!("Moving to pointer : {current_pointer:?}");
            current_pointer = &came_from[current_pointer];
            distance += 1;

            distance_vector.insert(*shelter, distance);
        }
    }

    if let Some((shelter, distance)) = distance_vector.iter().min_by_key(|&(k, v)| v) {
        // println!(
        //     "Found the shelter {:?} with the min after {} steps",
        //     shelter, distance
        // );
    }
    distance
    // my_deque.push_back(destination); // Second to be inserted

    // println!("{:?}", my_deque);

    // visited.push(start_position_copy);
}

fn create_adjacency_list(map: String) -> (HashMap<Point, Vec<Point>>, (Vec<Point>, Vec<Point>)) {
    let mut adjacency_list: HashMap<Point, Vec<Point>> = HashMap::new();
    let lines: Vec<&str> = map.split("\r\n").collect();

    let mut robots: Vec<Point> = vec![];
    let mut shelters: Vec<Point> = vec![];

    for (line_number, line_content) in lines.iter().enumerate() {
        let characters: Vec<char> = line_content.trim().chars().collect();

        // println!("Characters of line_number {line_number}= {:?}", characters);
        for (col_number, character) in characters.iter().enumerate() {
            let new_point = Point {
                x: col_number,
                y: line_number,
                content: *character,
            };

            // Check If It's a robot or a shelter
            if *character == '@' {
                robots.push(Point {
                    x: col_number,
                    y: line_number,
                    content: *character,
                });
            } else if *character == 'S' {
                shelters.push(Point {
                    x: col_number,
                    y: line_number,
                    content: *character,
                });
            }
            // println!("Adding new point to adjacency list : {:?}", new_point);
            // Get Its neighbours
            let mut neighbors: Vec<Point> = vec![];

            // Left neighbor
            if col_number as i32 - 1 > 0 {
                if (characters[col_number - 1] != '#') {
                    neighbors.push(Point {
                        x: col_number - 1,
                        y: line_number,
                        content: characters[col_number - 1],
                    });
                }
            }

            // Right neighbor
            if col_number + 1 < characters.len() {
                if characters[col_number + 1] != '#' {
                    neighbors.push(Point {
                        x: col_number + 1,
                        y: line_number,
                        content: characters[col_number + 1],
                    });
                }
            }

            // Upper neighbor
            if line_number as i32 - 1 > 0 {
                let upper_line_chars: Vec<char> = lines[line_number - 1].chars().collect();

                if !upper_line_chars.is_empty() {
                    if upper_line_chars[col_number] != '#' {
                        neighbors.push(Point {
                            x: col_number,
                            y: line_number - 1,
                            content: upper_line_chars[col_number],
                        })
                    }
                }
            }

            if line_number + 1 < lines.len() {
                let lower_line_chars: Vec<char> = lines[line_number + 1].chars().collect();
                if !lower_line_chars.is_empty() {
                    if lower_line_chars[col_number] != '#' {
                        neighbors.push(Point {
                            x: col_number,
                            y: line_number + 1,
                            content: lower_line_chars[col_number],
                        })
                    }
                }
            }

            adjacency_list.insert(new_point, neighbors);
        }
    }

    (adjacency_list, (robots, shelters))
}

#[derive(PartialEq, Eq, Hash, PartialOrd, Debug, Clone, Copy)]
struct Point {
    x: usize,
    y: usize,
    content: char,
}
