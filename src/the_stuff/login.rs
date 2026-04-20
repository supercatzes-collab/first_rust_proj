use crate::stuff::*;
use crate::data_script::*;
use sqlx::Result;

pub struct User {
    pub username: String,
    pub password: String,
}

pub async  fn login_menu() {
    let input: i32 = get_i32("signup [1] login[2] exit[3]: ");
    
    match input {
        1 => {
            let _ = sign_up().await;
        }
        2 => println!("nya"),
        3 => println!("nya"),
        _ => println!("nya"),
        
    }
}

impl User {
    fn new(fst_string: String, snd_string: String) -> Self {
        Self {
            username: fst_string,
            password: snd_string,
        }
    }
}

async fn sign_up() -> Result<()> {
    let username: String = get_input_string("input username: ");
    let password: String = get_input_string("input password: ");
    let user = User::new(username, password);

    db(user).await?;
    Ok(())
}
