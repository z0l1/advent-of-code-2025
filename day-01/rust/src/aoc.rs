use std::{
    fs::File,
    io::{BufRead, BufReader},
    num::ParseIntError,
};

const DIAL_MIN: i32 = 0;
const DIAL_MAX: i32 = 100;
const DIAL_START: i32 = 50;

pub fn run() {
    let file = File::open("../../input.txt").expect("could not read file"); // why does this not break into new line :(
    let reader = BufReader::new(file);

    let mut dial: i32 = DIAL_START;
    let mut dial_zero_cnt: i32 = 0;
    let mut i: i32 = 0;
    for _line in reader.lines() {
        let line = _line.expect("err reading line");
        let rotate_by = parse_line(&line).expect("err parsing line");

        let newdial = rotate_dial(dial, rotate_by);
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

fn rotate_dial(dial: i32, rotate_by: i32) -> i32 {
    let res = dial + rotate_by;

    if res > DIAL_MAX {
        return res - DIAL_MAX;
    }

    if res - DIAL_MIN < 0 {
        return DIAL_MIN + (res * -1);
    }

    return res;
}
