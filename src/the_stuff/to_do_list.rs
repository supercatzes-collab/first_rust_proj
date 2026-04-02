use crate::stuff::*;

struct Content {
    state: bool,
    label: String,
}

pub fn list_menu() {
    let mut contents: Vec<Content> = Vec::new();
    loop {
        let input = get_i32("ADD[1] DEL[2] VEW[3] EXT[4]:  ");
        
        match input {
            1 => add(&mut contents),
            2 => println!("hello"),//del(&mut contents),
            3 => view(&contents),
            4 => break,
            _ => println!("?"),
        }
    }
}

fn add(contents: &mut Vec<Content>) {
    let label = get_input_string("Add item: ");
    contents.push(Content {
    state: false, label: label,
    });
}

fn view(contents: &Vec<Content>) {
    for (i, items) in contents.iter().enumerate() {
        println!("{}: {} | state -> {}", i, items.label, items.state);
    }
}
//
//fn del(contents: &mut Vec<Content>) {
//
//}

