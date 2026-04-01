use crate::stuff::*;
use std::cmp::Ordering;
use rand::Rng;

pub fn gamble() {
    println!("Guess the number fella! If you guess right you become jello!");
    let rand_num = random_num();
    loop {
        let guess = get_i32("What's your guess, fella?: ");
        match guess.cmp(&rand_num) {
            Ordering::Less => println!("you guessed snall! fella!: {guess}"),
            Ordering::Greater => println!("you guessed big! fella!: {guess}"),
            Ordering::Equal => {
                println!("Damn! Fella you guessed correct!: {guess} || {rand_num}");
                break;
            }
        }
    }
}

pub fn random_num() -> i32 {
    rand::thread_rng().gen_range(1..=100)
}