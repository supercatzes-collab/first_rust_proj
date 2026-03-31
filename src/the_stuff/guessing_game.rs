use crate::stuff::*;
use std::cmp::Ordering;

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