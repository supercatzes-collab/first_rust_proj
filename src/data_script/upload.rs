use sqlx::sqlite::SqlitePool;
use sqlx::Result;
use crate::the_stuff::*;

pub async fn db(user: User) -> Result<()> {
    let pool = SqlitePool::connect("sqlite://users.db").await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY,
            username TEXT NOT NULL,
            password TEXT NOT NULL
        )"
    )
    .execute(&pool).await?;
    create_user(&pool, &user.username, &user.password).await?;
    Ok(())
}

async fn create_user(
    pool: &SqlitePool,
    username: &str,
    password: &str,

) -> Result<()> {
    sqlx::query(
        "INSERT INTO users (username, password) VALUES (?, ?)"
    )

    .bind(username)
    .bind(password)
    .execute(pool)
    .await?;

    Ok(())
}