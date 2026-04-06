use crate::stuff::*;

struct Content {
    state: bool,
    label: String,
}

pub fn list_menu() {
    let mut contents: Vec<Content> = Vec::new();
    loop {
        let input = get_i32("ADD[1] DEL[2] VEW[3] EXT[4] UPD[5]:  ");
        
        match input {
            1 => add(&mut contents),
            2 => del(&mut contents),
            3 => view(&contents),
            4 => break,
            5 => upd(&mut contents),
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
   if contents.is_empty() {
        println!("list is empty!");
   } else {
        for (i, items) in contents.iter().enumerate() {
            println!("{}: {} | state -> {}", i, items.label, items.state);
        }
    }
}

fn del(contents: &mut Vec<Content>) {
    view(&contents);
    let input = get_i32("select index to remove: ");
    let index = input as usize;

    if index < contents.len() {
        contents.remove(index);
    } else {
        println!("invalid index");
    }
}

fn upd(contents: &mut Vec<Content>) {
    view(&contents);
    let input = get_i32("select index to update or exit by pressing -1: "); 
    let index = input as usize;

    if index < contents.len() {
        let con = input_bool();
        contents[index].state = con;
    } else {
        println!("invalid index: {input}");
    }
}

fn input_bool() -> bool {
    loop {
        let input = get_i32("1|0: ");
        match input {
            0 => break false,
            1 => break true,
            _=> println!("invalid input: {input}"),
        }
    }
}