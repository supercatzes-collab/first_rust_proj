use std::io::{self, Write};
use rand::Rng;

pub fn raw_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("raw_input failed.");
    input.trim().to_string()
}

pub fn get_input_string(prompt: &str) -> String {
    loop {
        print!("{}", prompt);
        io::stdout().flush().expect("get_input_string failed.");
        let string = raw_input();
        if string.is_empty() {
            println!("String cannot be empty {}", string);
            continue;
        }
        return string;
    }
}

pub fn parser_i32(input: &str) -> Result<i32, std::num::ParseIntError> {
    input.trim().parse::<i32>() 
}

//This function returns an i32 value and expects a string slice as input.
//Then it declares a variable called input which stores the string returned by the function get_input_string. This function also uses the same string reference as a prompt.
//Then it converts the recieved string using the parser_i32 function by transfering the data inside the input variable as a reference
//Match recieves a return value from the function parser_i32, depending on the value recieved, either Ok or Err runs. 
//just realised this function is completely useless but oh well. 

pub fn get_i32(prompt: &str) -> i32 {
    loop {
        let input = get_input_string(prompt);
        match parser_i32(&input) {
            Ok(num) => return num,
            Err(_) => println!("get_i32 err"),
        }
    }
}

pub fn random_num() -> i32 {
    rand::thread_rng().gen_range(1..=100)
}