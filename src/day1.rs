use std::{collections::HashMap, io};

pub fn p1() {
    let stdin = io::stdin();
    let mut cnt: HashMap<String, i32> = HashMap::new();
    loop {
        let mut line = String::new();
        stdin.read_line(&mut line).expect("error");
        if line.trim() == "end" {
            break;
        }
        *cnt.entry(line).or_insert(0) += 1;
    }
    let mut asvec: Vec<(&String, &i32)> = cnt.iter().collect();
    asvec.sort_by(|a, b| b.1.cmp(a.1));

    println!(
        "{}",
        asvec[0].0.trim().parse::<i32>().unwrap()
            * asvec[1].0.trim().parse::<i32>().unwrap()
            * asvec[2].0.trim().parse::<i32>().unwrap()
    );
}

pub fn p2() {
    let stdin = io::stdin();
    let mut cnt: HashMap<String, i32> = HashMap::new();
    loop {
        let mut line = String::new();
        stdin.read_line(&mut line).expect("error");
        if line.trim() == "end" {
            break;
        }
        *cnt.entry(line).or_insert(0) += 1;
    }
    let mut asvec: Vec<(&String, &i32)> = cnt.iter().collect();
    asvec.sort_by(|a, b| a.1.cmp(b.1));

    println!(
        "{}",
        asvec[0].0.trim().parse::<i32>().unwrap()
            * asvec[1].0.trim().parse::<i32>().unwrap()
            * asvec[2].0.trim().parse::<i32>().unwrap()
    );
}
