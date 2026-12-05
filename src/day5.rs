use std::{cmp::max, collections::HashSet, io};

#[derive(Debug)]
enum Op {
    Digit(i32),
    Mult(i32),
    Change(i32, i32),
    Oct,
    Div(i32),
    Bksp,
}

fn input() -> Vec<Op> {
    let mut buf: String = String::new();
    let mut out: Vec<Op> = Vec::new();

    io::stdin().read_line(&mut buf).unwrap();
    for op in buf
        .trim()
        .split(' ')
        .map(|x| &x[1..x.chars().count() - 1])
        .collect::<Vec<&str>>()
    {
        match op.chars().next() {
            Some('o') => out.push(Op::Oct),
            Some('b') => out.push(Op::Bksp),
            Some('/') => out.push(Op::Div(op[1..].parse().unwrap())),
            Some('*') => out.push(Op::Mult(op[1..].parse().unwrap())),
            Some(_) => match op.find('-') {
                Some(x) => {
                    out.push(Op::Change(
                        op[..x].parse().unwrap(),
                        op[x + 2..].parse().unwrap(),
                    ));
                }
                None => {
                    out.push(Op::Digit(op.parse().unwrap()));
                }
            },
            _ => {}
        }
    }
    out
}

fn apply(mut x: i32, op: &Op) -> i32 {
    match op {
        Op::Bksp => x / 10,
        Op::Oct => {
            let mut r = 0;
            let mut mult = 1;
            while x > 0 {
                r += (x & 7) * mult;
                x >>= 3;
                mult *= 10;
            }
            r
        }
        Op::Digit(n) => x * 10 + n,
        Op::Div(n) => x / n,
        Op::Change(f, t) => {
            let mut r = 0;
            let mut mult = 1;
            if x == 0 && *f == 0 {
                return *t;
            }
            while x > 0 {
                let mut dig = x % 10;
                x /= 10;
                if dig == *f {
                    dig = *t
                };
                r += dig * mult;
                mult *= 10;
            }
            r
        }
        Op::Mult(n) => x * n,
    }
}

pub fn p1() {
    let input = input();

    let mut visited: HashSet<i32> = HashSet::new();
    let mut result = 0;
    let mut next: Vec<(i32, i32)> = vec![(0, 0)];
    visited.insert(0);

    while let Some(cur) = next.pop() {
        for op in &input {
            let v = max(0, apply(cur.0, op));
            if visited.insert(v) {
                result += v;
            }
            if cur.1 < 2 {
                next.push((v, cur.1 + 1));
            }
        }
    }

    println!("{}", result);
}

pub fn p2() {
    let input = input();

    let mut visited: HashSet<i32> = HashSet::new();
    let mut result = 0;
    let mut next: Vec<i32> = vec![0];
    visited.insert(0);

    while let Some(cur) = next.pop() {
        result += cur;

        for op in &input {
            let v = max(0, apply(cur, op));
            if !visited.contains(&v) && v < 10000 {
                visited.insert(v);
                next.push(v);
            }
        }
    }

    println!("{}", result);
}
