use std::{collections::HashMap, io};

pub fn p1() {
    let letters: HashMap<char, i32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let stdin = io::stdin();
    let mut input: String = String::new();
    stdin.read_line(&mut input).expect("err");

    let mut cur: i32 = 0;
    let mut x6: i32 = 0;
    for c in input.chars() {
        if !letters.contains_key(&c) {
            break;
        }
        let v = letters[&c];
        if v <= cur {
            x6 += 1;
        }
        cur = v;
    }

    println!("{}", x6 * 6 + cur);
}

pub fn p2() {
    let stdin = io::stdin();
    let mut input: String = String::new();
    stdin.read_line(&mut input).expect("err");

    println!("{}", (input.trim().chars().count() - 5) * 6 + 25);
}
