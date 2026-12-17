//! Starts the server.

use rocket_auth_server::{auth::CookieDomain, build, db};

/// Loads `.env`, checks that there is a user database, and starts the server.
#[rocket::launch]
fn rocket() -> _ {
    dotenvy::dotenv().ok();
    let cookie_domain =
        CookieDomain(std::env::var("AUTH_COOKIE_DOMAIN").expect("set AUTH_COOKIE_DOMAIN in .env"));
    let figment = rocket::Config::figment();
    db::ensure_users_db_exists(&figment);
    build(figment, cookie_domain)
}
