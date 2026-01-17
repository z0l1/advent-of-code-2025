use std::io;

use rand::Rng;

fn print_chars(s: &str) {
    for (i, c) in s.as_bytes().iter().enumerate() {
        let is_boundary = s.is_char_boundary(i);
        let s = s.chars().nth(i).expect("kakis string out of bounds :(");

        if is_boundary {
            println!("CH {i}: '{s}' '{c}'; {is_boundary}");
        } else {
            println!("CH {i}: {c}; {is_boundary}");
        }
    }
}

pub fn run() {
    let mut guess_inp = String::new();

    // let secret_num = rand::random::<i32>();
    let secret_num = rand::rng().random_range(1..100);
    println!("\nI have though of a secret number, try to guess it.");

    loop {
        guess_inp.clear();

        println!("Take a guess:");
        match io::stdin().read_line(&mut guess_inp) {
            Ok(_) => {}
            Err(errmsg) => {
                println!("KAKA :( {errmsg}");
                return ();
            }
        };

        print_chars(&guess_inp);
        // remove last char
        guess_inp.truncate(guess_inp.len() - 1);
        print_chars(&guess_inp);

        // let guess = guess_inp.parse::<i32>().expect("kakis a fejed");
        let guess = match guess_inp.parse::<i32>() {
            Ok(val) => val,
            Err(err) => {
                // panic!("kakis a fejed: {err}")
                println!("This is not a valid number.. {err}");
                continue;
            }
        };

        guess_inp.clear();

        if secret_num > guess {
            println!("secret number is higher");
        } else if secret_num < guess {
            println!("secret number is lower");
        } else {
            println!("WOO you guessed the secret number !!");
            break;
        }
    }
}
