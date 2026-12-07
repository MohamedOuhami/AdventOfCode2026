use std::{collections::HashMap, fs, io::ErrorKind::Other, thread::current};

use crate::RelationRule::{At, Between, Offset};

fn main() {
    let contents = fs::read_to_string("../data/day7.txt").expect("Could not find the file");

    // One column per point name. X is always column 0.
    let mut col: HashMap<&str, usize> = HashMap::new();
    col.insert("X", 0);

    // Each equation: (terms as (column, coefficient), rhs for x, rhs for y)
    let mut eqs: Vec<(Vec<(usize, f64)>, f64, f64)> = Vec::new();

    for line in contents.lines() {
        let t: Vec<&str> = line.trim().split(' ').collect();
        let mut id = |name| {
            let next = col.len();
            *col.entry(name).or_insert(next)
        };
        let n = id(t[0]);
        if t.contains(&"at") {
            // N = position
            let p: Vec<f64> = t[3].split(',').map(|v| v.parse().unwrap()).collect();
            eqs.push((vec![(n, 1.0)], p[0], p[1]));
        } else if t.contains(&"from") {
            // N - Base = delta
            let d: Vec<f64> = t[2].split(',').map(|v| v.parse().unwrap()).collect();
            let b = id(t[4]);
            eqs.push((vec![(n, 1.0), (b, -1.0)], d[0], d[1]));
        } else {
            // 2N - A - B = 0
            let (a, b) = (id(t[3]), id(t[5]));
            eqs.push((vec![(n, 2.0), (a, -1.0), (b, -1.0)], 0.0, 0.0));
        }
    }

    // Matrix: one row per equation, columns = points, then rhs x, rhs y.
    let nvars = col.len();
    let mut m = vec![vec![0.0f64; nvars + 2]; eqs.len()];
    for (r, (terms, rx, ry)) in eqs.iter().enumerate() {
        for (c, k) in terms {
            m[r][*c] += k;
        }
        m[r][nvars] = *rx;
        m[r][nvars + 1] = *ry;
    }

    // Gauss-Jordan elimination (X is column 0, so it becomes a pivot first).
    let mut pivot_row = vec![usize::MAX; nvars];
    let mut r = 0;
    for c in 0..nvars {
        if r >= m.len() {
            break;
        }
        let best = (r..m.len())
            .max_by(|&i, &j| m[i][c].abs().partial_cmp(&m[j][c].abs()).unwrap())
            .unwrap();
        if m[best][c].abs() < 1e-9 {
            continue; // free variable
        }
        m.swap(r, best);
        let p = m[r][c];
        for v in m[r].iter_mut() {
            *v /= p;
        }
        for i in 0..m.len() {
            if i != r && m[i][c].abs() > 1e-12 {
                let f = m[i][c];
                for j in 0..nvars + 2 {
                    let sub = f * m[r][j];
                    m[i][j] -= sub;
                }
            }
        }
        pivot_row[c] = r;
        r += 1;
    }

    let row = pivot_row[0];
    assert!(row != usize::MAX, "X is not constrained at all");
    assert!(
        (1..nvars).all(|j| m[row][j].abs() < 1e-6),
        "X depends on unknowns: it is not determined"
    );
    println!(
        "X = ({}, {})",
        m[row][nvars].round(),
        m[row][nvars + 1].round()
    );
}

// Find (the name that owns the rule, the other ingredient) for a rule mentioning "X"
fn find_x_rule<'a>(rules: &HashMap<&'a str, Vec<RelationRule<'a>>>) -> Option<(&'a str, &'a str)> {
    for (name, list) in rules {
        // each (key, Vec<rule>)
        for rule in list {
            // each rule in that Vec
            if mentions(rule, "X") {
                if let Between(a, b) = rule {
                    let other = if *a == "X" { *b } else { *a };
                    return Some((*name, other));
                }
            }
        }
    }
    None
}

fn mentions(rule: &RelationRule, target: &str) -> bool {
    match rule {
        At(_) => false,
        Offset(who, _) => *who == target,
        Between(a, b) => *a == target || *b == target,
    }
}
#[derive(Debug)]
enum RelationRule<'a> {
    At((i32, i32)),
    Offset(&'a str, (i32, i32)),
    Between(&'a str, &'a str),
}

fn position_of(
    name: &str,
    rules: &HashMap<&str, Vec<RelationRule>>,
    known: &mut HashMap<String, (i32, i32)>,
) -> (i32, i32) {
    if let Some(&position) = known.get(name) {
        return position;
    }

    let position = match rules
        .get(name)
        .expect("Unknown name")
        .iter()
        .find(|r| !mentions(r, "X"))
        .expect("No Usable ruke")
    {
        At(p) => *p,
        Offset(who, delta) => (
            position_of(who, rules, known).0 + delta.0,
            position_of(who, rules, known).1 + delta.1,
        ),
        Between(a, b) => {
            let p1 = position_of(a, rules, known);
            let p2 = position_of(b, rules, known);
            ((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2)
        }
    };

    known.insert(name.to_string(), position);
    position
}

fn derive_instruction(tokenString: &str) -> (&str, RelationRule) {
    let tokens: Vec<&str> = tokenString.split(" ").collect();
    let result: (&str, RelationRule);

    if tokens.contains(&"at") {
        // Parse the position
        let positions: Vec<&str> = tokens[3].split(",").collect();
        let (x, y): (i32, i32) = (
            positions[0].parse().expect("Error parsing x"),
            positions[1].parse().expect("Error parsing y"),
        );

        result = (tokens[0], At((x, y)));

        println!("{:?}", result);
    } else if tokens.contains(&"from") {
        let offsets: Vec<&str> = tokens[2].split(",").collect();

        let (x, y): (i32, i32) = (
            offsets[0].parse().expect("Error parsing x"),
            offsets[1].parse().expect("Error parsing y"),
        );

        result = (tokens[0], Offset(tokens[4], (x, y)));

        println!("{:?}", result);
    } else if (tokens.contains(&"between")) {
        result = (tokens[0], Between(tokens[3], tokens[5]));

        println!("{:?}", result);
    } else {
        panic!("Invalid instruction");
    }

    result
}
