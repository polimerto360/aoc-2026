use std::io;

fn input() -> Vec<String> {
    let mut buf: String = String::new();
    let mut line: &str;
    let mut out: Vec<String> = Vec::new();

    loop {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();
        line = buf.trim();
        if line.is_empty() {
            break;
        }

        out.push(line.to_owned());
    }
    out
}
pub fn p1() {
    let input = input();
    let mut result = 0;
    'tloop: for t in input {
        'kloop: for k in 1..t.chars().count() {
            let mut chars: Vec<char> = vec!['0'; k];
            for (i, c) in t.chars().enumerate() {
                if c == '?' || chars[i % k] == c {
                    continue;
                }
                if chars[i % k] != '0' {
                    continue 'kloop;
                }
                chars[i % k] = c;
            }
            result += k;
            continue 'tloop;
        }
        result += t.chars().count();
    }
    println!("{}", result);
}

pub fn p2() {
    let input = input();

    let mut combined = String::new();

    for l in input {
        combined.push_str(&l);
    }

    'kloop: for k in 1..combined.chars().count() {
        let mut chars: Vec<char> = vec!['0'; k];
        for (i, c) in combined.chars().enumerate() {
            if c == '?' || chars[i % k] == c {
                continue;
            }
            if chars[i % k] != '0' {
                continue 'kloop;
            }
            chars[i % k] = c;
        }
        println!("{}", k);
        return;
    }
    println!("{}", combined.chars().count());
}
