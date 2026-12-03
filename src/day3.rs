use std::{
    cmp::{max, min}, io,
};

fn input() -> Vec<Vec<bool>> {
    let mut buf: String = String::new();
    let mut line;
    let mut out: Vec<Vec<bool>> = Vec::new();

    loop {
        buf.clear();
        io::stdin().read_line(&mut buf).expect("err");
        line = buf.trim();
        if line.is_empty() {
            break;
        }

        let cur = out.push_mut(Vec::new());
        cur.reserve(line.chars().count());
        for c in line.chars() {
            if c == '#' {
                cur.push(true);
            } else {
                cur.push(false);
            }
        }
    }
    out
}
pub fn p1() {
    let input: Vec<Vec<bool>> = input();
    let mut result: i32 = 0;
    for (y, line) in input.iter().enumerate() {
        let mut trees: Vec<usize> = Vec::new();

        for (i, tree) in line.iter().enumerate() {
            if !tree {
                continue;
            }
            trees.push(i);
        }
        if trees.is_empty() {
            continue;
        }

        for (i, ti) in trees[..trees.len() - 1].iter().enumerate() {
            for tj in &trees[i + 1..] {
                let diff = tj - ti;
                if y + diff >= input.len() {
                    continue;
                }
                if input[y + diff][*ti] && input[y + diff][*tj] {
                    result += 1;
                }
            }
        }
    }
    println!("{}", result);
}

pub fn p2() {
    let input: Vec<Vec<bool>> = input();
    let mut result: i32 = 0;
    let mut all_trees: Vec<(usize, usize)> = Vec::new();
    for (y, line) in input.iter().enumerate() {
        for (x, tree) in line.iter().enumerate() {
            if *tree {
                all_trees.push((x, y));
            }
        }
    }
    
    for (i, (t1x, t1y)) in all_trees[..all_trees.len() - 1].iter().enumerate() {
        for (t2x, t2y) in &all_trees[i + 1..] {
            let t1x = *t1x as i64;
            let t2x = *t2x as i64;
            
            if t2x <= t1x {continue;}

            let t1y = *t1y as i64;
            let t2y = *t2y as i64;
            let diff = (t2x - t1x, t2y - t1y);
            if min(t1x, t2x) < diff.1 {
                continue;
            }
            if max(t1y + diff.0, t2y + diff.0) as usize >= input.len()
            || min(t1y + diff.0, t2y + diff.0) < 0
            {
                continue;
            }
            if input[(t1y + diff.0) as usize][(t1x - diff.1) as usize]
            && input[(t2y + diff.0) as usize][(t2x - diff.1) as usize]
            {
                result += 1;
            }
        }
    }
    println!("{}", result);
}
