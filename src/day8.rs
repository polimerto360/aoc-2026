fn input() -> (String, (usize, usize)) {
    let s = super::rl().unwrap().split(' ').nth(1).unwrap().to_owned();
    let start = super::rl()
        .unwrap()
        .split(' ')
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let len = super::rl()
        .unwrap()
        .split(' ')
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap();

    (s, (start, len))
}

fn get_n(sn: usize) -> usize {
    let doubled = (1 + 8 * sn).isqrt();
    doubled.div_ceil(2)
}

fn sum_to(n: usize) -> usize {
    n * (n + 1) / 2
}

fn find(original_len: usize, ind: usize) -> usize {
    if ind < original_len {
        return ind;
    }
    let n = get_n(ind - original_len);
    let l = sum_to(n - 1) + original_len;
    let i = ind - l;
    let inv_i = n - i - 1;
    find(original_len, n - 1 + inv_i)
}

fn solve(s: String, start: usize, len: usize) {
    let original_len = s.chars().count();
    for ind in start..start + len {
        print!("{}", s.chars().nth(find(original_len, ind - 1)).unwrap());
    }
    println!();
}

pub fn p1() {
    let (s, (start, len)) = input();
    solve(s, start, len);
}

pub fn p2() {
    let (s, (mut start, len)) = input();
    start += 100_000_000_000_000;
    solve(s, start, len);
}
