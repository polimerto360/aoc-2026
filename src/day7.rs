use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, hash_map},
};

use crate::day7::Query::{Distance, Position};

#[derive(Debug)]
enum Query {
    Position { x: i32, y: i32 },
    Distance { from: String, di: usize, mult: i32 },
}

fn input() -> (HashMap<String, Vec<Query>>, Vec<Option<(i32, i32)>>) {
    let mut out: HashMap<String, Vec<Query>> = HashMap::new();
    let mut vars: Vec<Option<(i32, i32)>> = Vec::new();

    while let Some(line) = super::rl() {
        let sentence: Vec<&str> = line.split(' ').collect();
        let node = sentence[0].to_owned();
        match sentence[2] {
            "at" => {
                let coords = sentence[3];
                let entry = out.entry(node).or_insert(vec![]);
                entry.push(Query::Position {
                    x: coords[0..coords.find(',').unwrap()].parse().unwrap(),
                    y: coords[coords.find(',').unwrap() + 1..].parse().unwrap(),
                });
            }
            "between" => {
                let entry = out.entry(node.to_owned()).or_insert(vec![]);
                entry.push(Query::Distance {
                    from: sentence[3].to_owned(),
                    di: vars.len(),
                    mult: 1,
                });
                entry.push(Query::Distance {
                    from: sentence[5].to_owned(),
                    di: vars.len(),
                    mult: -1,
                });
                let entry = out.entry(sentence[3].to_owned()).or_insert(vec![]);
                entry.push(Query::Distance {
                    from: node.to_owned(),
                    di: vars.len(),
                    mult: -1,
                });
                let entry = out.entry(sentence[5].to_owned()).or_insert(vec![]);
                entry.push(Query::Distance {
                    from: node.to_owned(),
                    di: vars.len(),
                    mult: 1,
                });
                vars.push(None);
            }
            diff => {
                let from = sentence[4];
                let entry = out.entry(node.to_owned()).or_insert(vec![]);

                let delta: (i32, i32) = (
                    diff[0..diff.find(',').unwrap()].parse().unwrap(),
                    diff[diff.find(',').unwrap() + 1..].parse().unwrap(),
                );

                entry.push(Query::Distance {
                    from: from.to_owned(),
                    di: vars.len(),
                    mult: 1,
                });

                let entry = out.entry(from.to_owned()).or_insert(vec![]);
                entry.push(Query::Distance {
                    from: node.to_owned(),
                    di: vars.len(),
                    mult: -1,
                });
                vars.push(Some(delta));
            }
        }
    }

    (out, vars)
}

fn find(
    n: &str,
    graph: &HashMap<String, Vec<Query>>,
    visited: &RefCell<HashSet<String>>,
    system: &RefCell<Vec<(HashMap<usize, i32>, (i32, i32))>>,
    mut coeff: HashMap<usize, i32>,
) -> Option<(i32, i32)> {
    if visited.borrow().contains(n) {
        return None;
    }
    //println!("Finding point {n}");
    visited.borrow_mut().insert(n.to_owned());
    for i in &graph[n] {
        //println!("Checking query {:#?}", i);
        match i {
            Position { x, y } => {
                return Some((*x, *y));
            }
            Distance { from, di, mult } => {
                *coeff.entry(*di).or_insert(0) += mult;
                if let Some(pos) = find(from, graph, visited, system, coeff.clone()) {
                    system.borrow_mut().push((coeff.clone(), pos));
                    //println!("{:?} = {pos:?}", coeff);
                }
            }
        }
    }
    //println!("Result: {:?}", result);
    None
}

pub fn p1() {
    let (input, mut vars) = input();
    let visited = RefCell::new(HashSet::<String>::new());
    let system = RefCell::new(Vec::<(HashMap<usize, i32>, (i32, i32))>::new());
    find("SHOVEL", &input, &visited, &system, HashMap::new());
}

pub fn p2() {
    let (input, mut vars) = input();
    let visited = RefCell::new(HashSet::<String>::new());
    let system = RefCell::new(Vec::<(HashMap<usize, i32>, (i32, i32))>::new());

    find("X", &input, &visited, &system, HashMap::new());
    let mut new_system: Vec<(HashMap<usize, i32>, (i32, i32))> = Vec::new();
    for (s, result) in system.borrow().iter() {
        let mut diff = (0, 0);
        let mut new_s = HashMap::<usize, i32>::new();
        for (ind, mult) in s.iter() {
            if *mult == 0 {
                continue;
            }
            if let Some(v) = vars[*ind] {
                diff = (diff.0 + v.0, diff.1 + v.1);
            } else {
                new_s.insert(*ind, *mult);
            }
        }
        new_system.push((new_s, (result.0 - diff.0, result.1 - diff.1)));
    }
    println!("{:?}", new_system);
}
