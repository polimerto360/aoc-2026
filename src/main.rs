use std::io::{self, Write};

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;

static CALLBACKS: &[fn()] = &[
    day1::p1,
    day1::p2,
    day2::p1,
    day2::p2,
    day3::p1,
    day3::p2,
    day4::p1,
    day4::p2,
    day5::p1,
    day5::p2,
    day6::p1,
    day6::p2,
    day7::p1,
    day7::p2,
    day8::p1,
    day8::p2,
];

pub fn rl() -> Option<String> {
    let mut buf: String = String::new();
    io::stdin().read_line(&mut buf).ok()?;
    let line = buf.trim();
    if line.is_empty() {
        None
    } else {
        Some(line.to_owned())
    }
}

fn main() {
    let day: i32;
    let part: bool;
    loop {
        print!("Day: ");
        io::stdout().flush().unwrap();
        let Some(s) = rl() else {
            continue;
        };

        day = match s.parse() {
            Ok(n) => n,
            _ => continue,
        };

        break;
    }

    loop {
        print!("Part: ");
        io::stdout().flush().unwrap();
        let Some(s) = rl() else {
            continue;
        };

        part = match s.parse::<i32>() {
            Ok(n) => n == 2,
            _ => continue,
        };

        break;
    }

    CALLBACKS[((day - 1) * 2 + part as i32) as usize]();
}
