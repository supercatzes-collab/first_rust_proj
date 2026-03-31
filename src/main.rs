mod stuff;
use stuff::*;
mod the_stuff;
use the_stuff::*;



fn main() {
    let input = get_i32("Options: gamble[1] option[2] option[3]: ");
    match input {
        1 => gamble(),
        2 => println!("Nya {input}"),
        3 => println!("Nya {input}"),
        _ => println!("nya {input}"),
    }
}
