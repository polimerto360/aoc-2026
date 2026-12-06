use std::cmp::max;

fn input() -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();

    while let Some(mut line) = super::rl() {
        let to = line.split_off(line.find('-').unwrap())[1..]
            .split(',')
            .map(|s| s.parse::<usize>().unwrap())
            .collect::<Vec<usize>>();
        let from = line.parse::<usize>().unwrap();
        if out.len() <= from {
            out.resize(from + 1, Vec::new());
        }
        for t in to {
            if out.len() <= t {
                out.resize(t + 1, Vec::new());
            }
            out[from].push(t);
            out[t].push(from);
        }
    }

    out
}

pub fn fill_corner(c: usize, graph: &Vec<Vec<usize>>, visited: &Vec<bool>) -> (usize, usize, usize) {
    let mut result = (graph[c][0], graph[c][1], 0);
    for i in &graph[result.0] {
        if graph[result.1].contains(i) && !visited[*i] {
            result.2 = *i;
            break;
        }
    }
    result
}

pub fn fill_edge(c: usize, graph: &Vec<Vec<usize>>, visited: &Vec<bool>) -> usize {
    for i in &graph[c] {
        if !visited[*i] {
            return *i;
        }
    }
    0
}

pub fn fill_three(c: (usize, usize), graph: &Vec<Vec<usize>>, visited: &Vec<bool>) -> usize {
    for i in &graph[c.0] {
        if graph[c.1].contains(i) && !visited[*i] {
            return *i;
        }
    }
    0
}

pub fn solve() -> (Vec<[usize; 1000]>, (usize, usize)) {
    let graph = input();
    let mut matrix: Vec<[usize; 1000]> = vec![[0usize; 1000]; 1000];
    let mut corner: usize = 0;
    let mut visited: Vec<bool> = vec![false; graph.len()];

    for (i, n) in graph.iter().enumerate() {
        if n.len() == 2 {
            corner = i;
            break;
        }
    }
    assert!(corner != 0);

    matrix[0][0] = corner;
    visited[0] = true;
    visited[corner] = true;
    let mut visited_corner = false;

    let mut size: (usize, usize) = (0, 0);

    'next: for offy in 0..1000 as usize {
        size.0 = max(offy, size.0);
        for offx in 0..1000 as usize {
            size.1 = max(offx+1, size.1);
            match graph[matrix[offy][offx]].len() {
                2 => {
                    if visited_corner {continue 'next;}
                    visited_corner = true;

                    let filling = fill_corner(corner, &graph, &visited);
                    matrix[offy][offx+1] = filling.0;
                    visited[filling.0] = true;
                    matrix[offy+1][offx] = filling.1;
                    visited[filling.1] = true;
                    matrix[offy+1][offx+1] = filling.2;
                    visited[filling.2] = true;
                },
                3 => {
                    let c = matrix[offy][offx];
                    let third = fill_edge(c, &graph, &visited);
                    visited[third] = true;
                    if offx == 0 {
                        matrix[offy+1][offx] = third;
                    } else {
                        matrix[offy][offx+1] = third;
                    }

                    let fourth = fill_three((matrix[offy+1][offx], matrix[offy][offx+1]), &graph, &visited);

                    if fourth == 0 {
                        continue 'next;
                    }
                    visited[fourth] = true;
                    matrix[offy+1][offx+1] = fourth;

                },
                4 => {
                    let fourth = fill_three((matrix[offy+1][offx], matrix[offy][offx+1]), &graph, &visited);

                    if fourth == 0 {
                        continue 'next;
                    }
                    visited[fourth] = true;
                    matrix[offy+1][offx+1] = fourth;
                }
                _ => break 'next
            }
        }
    }
    (matrix, size)
}

pub fn p1() {
    let (matrix, size) = solve();
    println!("{}", matrix[size.0 / 2][size.1 / 2]);
}

pub fn p2() {
    let (matrix, size) = solve();
    
    let transformed_123 = [(47, 30), (29, 59), (56, 35)];
    let tranformed_transitions_123 = [(-18, 29), (27, -24), (-9, -5)];

    let mut local_123t = [(0, 0), (0, 0), (0, 0), (0, 0)];

    for y in 0..size.0 as i32{
        for x in 0..size.1 as i32 {
            match matrix[y as usize][x as usize] {
                1 => local_123t[0] = (y, x),
                2 => local_123t[1] = (y, x),
                3 => local_123t[2] = (y, x),
                2026 => local_123t[3] = (y, x),
                _ => continue
            }
        }
    }
    let mut local_transitions = [
        (local_123t[1].0 - local_123t[0].0, local_123t[1].1 - local_123t[0].1),
        (local_123t[2].0 - local_123t[1].0, local_123t[2].1 - local_123t[1].1),
        (local_123t[0].0 - local_123t[2].0, local_123t[0].1 - local_123t[2].1),
    ];

    //TODO: make general solution

    let offset = (transformed_123[0].0 - local_123t[0].0, transformed_123[0].1 - local_123t[0].1);
    println!("{},{}", local_123t[3].0 + offset.0, local_123t[3].1 + offset.1);
}
