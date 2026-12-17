//! The user database, which the server only reads.

use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, SaltString, rand_core::OsRng};
use rocket::figment::Figment;
use rocket_db_pools::{Database, sqlx};
use sqlx::SqlitePool;

/// The users who can log in. Only the `create-user` command writes to it, and it can be shared
/// between servers.
#[derive(Database)]
#[database("users_db")]
pub struct UsersDb(SqlitePool);

/// Stops the program with an explanation if the user database doesn't exist.
///
/// The server opens it read-only, so it can't create it.
pub fn ensure_users_db_exists(figment: &Figment) {
    let url: String = figment
        .extract_inner("databases.users_db.url")
        .expect("set ROCKET_DATABASES in .env");

    let path = url
        .trim_start_matches("file:")
        .split('?')
        .next()
        .unwrap_or(&url);

    if !std::path::Path::new(path).exists() {
        eprintln!(
            "Users database not found at '{}'.\nRun the create-user tool first to create it.",
            path
        );
        std::process::exit(1);
    }
}

/// Adds a user, and creates the table if it's the first one.
///
/// Returns `false`, and changes nothing, if the username is taken.
pub async fn create_user(
    pool: &SqlitePool,
    username: &str,
    password: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL
        )",
    )
    .execute(pool)
    .await?;

    let password_hash = Argon2::default()
        .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
        .expect("hashing failed")
        .to_string();

    let result = sqlx::query(
        "INSERT INTO users (username, password_hash) VALUES (?, ?)
         ON CONFLICT (username) DO NOTHING",
    )
    .bind(username)
    .bind(&password_hash)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() == 1)
}
