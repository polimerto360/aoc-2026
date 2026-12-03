use std::{collections::HashMap, io};


fn input() -> Vec<i32> {
    let mut buf = String::new();
    let mut line: &str;
    let mut out: Vec<i32> = Vec::new();

    loop {
        buf.clear();
        io::stdin().read_line(&mut buf).expect("error");
        line = buf.trim();
        if line.is_empty() {
            break;
        }

        out.push(line.parse::<i32>().expect("not a number"));
    }

    out
}

pub fn p1() {
    let input: Vec<i32> = input();
    let mut cnt: HashMap<i32, i32> = HashMap::new();
    for n in input {
        *cnt.entry(n).or_insert(0) += 1;
    }
    let mut asvec: Vec<(&i32, &i32)> = cnt.iter().collect();
    asvec.sort_by(|a, b| b.1.cmp(a.1));

    println!(
        "{}",
        asvec[0].0 * asvec[1].0 * asvec[2].0
    );
}

pub fn p2() {
    let input: Vec<i32> = input();
    let mut cnt: HashMap<i32, i32> = HashMap::new();
    for n in input {
        *cnt.entry(n).or_insert(0) += 1;
    }
    let mut asvec: Vec<(&i32, &i32)> = cnt.iter().collect();
    asvec.sort_by(|a, b| a.1.cmp(b.1));

    println!(
        "{}",
        asvec[0].0 * asvec[1].0 * asvec[2].0
    );
}
