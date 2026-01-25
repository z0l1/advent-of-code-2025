use std::{
    fs::File,
    io::{BufRead, BufReader},
    num::ParseIntError,
};

const DIAL_MIN: i32 = 0;
const DIAL_MAX: i32 = 99;
const DIAL_START: i32 = 50;

// const DIAL_VALUES: i32 = DIAL_MAX - DIAL_MIN + 1;

pub fn run() {
    let file = File::open("../../input.txt").expect("could not read file"); // why does this not break into new line :(
    let reader = BufReader::new(file);

    let mut dial: i32 = DIAL_START;
    let mut dial_zero_cnt: i32 = 0;
    let mut i: i32 = 0;
    for _line in reader.lines() {
        let line = _line.expect("err reading line");
        let rotate_by = parse_line(&line).expect("err parsing line");

        let newdial = rotate_dial_rec(dial, rotate_by.abs(), rotate_by);
        println!("{dial} + {line} => {newdial}");
        dial = newdial;

        if dial == 0 {
            dial_zero_cnt += 1;
            println!("DIAL HIT ZERO");
        }

        i += 1;
    }

    println!("read {i} lines.");
    println!("dial final value: {dial}");
    println!("dial zero count: {dial_zero_cnt}");
}

fn parse_line(line: &str) -> Result<i32, ParseIntError> {
    let dir = &line[0..1];
    let str_num = &line[1..line.len()];

    let mul: i32 = match dir {
        "L" => -1,
        "R" => 1,
        _ => 1,
    };

    let num = str_num.parse::<i32>()?;
    Ok(num * mul)
}

// fn rotate_dial(dial: i32, _rotate_by: i32) -> i32 {
//     let mut res = dial + _rotate_by;
//     res = res.rem_euclid(DIAL_VALUES);

//     // if res > DIAL_MAX {
//     //     return DIAL_MIN + (res - DIAL_MAX - 1);
//     //     // return rotate_dial(res, i)
//     // }

//     // if res < DIAL_MIN {
//     //     let dist = DIAL_MIN - res;
//     //     return DIAL_MAX + 1 - dist.abs();
//     // }

//     return res;
// }

fn rotate_dial_rec(_dial: i32, rotate_by: i32, rotate_dir: i32) -> i32 {
    if rotate_by == 0 {
        return _dial;
    }

    let dial = match _dial {
        d if d > DIAL_MAX => DIAL_MIN,
        d if d < DIAL_MIN => DIAL_MAX,
        _ => _dial,
    };

    match rotate_dir {
        0 => return dial,
        d if d > 0 => return rotate_dial_rec(dial + 1, rotate_by - 1, 1),
        d if d < 0 => return rotate_dial_rec(dial - 1, rotate_by - 1, -1),
        _ => return dial,
    }
}

pub fn part_one() -> i32 {
    let file = File::open("../../input.txt").expect("could not read file"); // why does this not break into new line :(
    let input = BufReader::new(file);

    let mut current = 50;
    let mut counter_over_zeroes = 0;

    for _line in input.lines() {
        let line = _line.unwrap();
        let direction = line.chars().next().unwrap();
        let mut value: i32 = line[1..].parse().unwrap();
        if direction == 'L' {
            value *= -1;
        }
        println!("\n======================");
        println!("CURRENT = {current}");
        current += value;
        println!("CURRENT + {value} = {current}");
        current = current.rem_euclid(100);
        println!("CURRENT % 100 = {current}");
        if current == 0 {
            counter_over_zeroes += 1;
        }
    }
    println!("Final position: {}", current);
    println!("Number of times over 0: {}", counter_over_zeroes);
    counter_over_zeroes
}
