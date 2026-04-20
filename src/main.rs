mod stuff;
use stuff::*;

mod the_stuff;
use the_stuff::*;

mod data_script;
#[tokio::main]

async fn main() {
    let input = get_i32("Options: exit[0] gamble[1] list[2] login[3]: ");
    match input {
        0 => return,
        1 => gamble(),
        2 => list_menu(),
        3 => {
            let _ = login_menu().await;
        }
        _ => println!("nya {input}"),
    }
}
