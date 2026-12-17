//! A login server for a home network, which nginx asks whether each request is logged in.
//!
//! [`build`] puts the server together. See the [`maintenance_guide`] for how to set up a
//! development environment.

#[macro_use]
extern crate rocket;

pub mod auth;
pub mod db;

#[cfg(doc)]
#[doc = include_str!("../docs/maintenance_guide.md")]
pub mod maintenance_guide {}

use rocket::figment::Figment;
use rocket::fs::{FileServer, NamedFile, Options};
use rocket::{Build, Rocket};
use rocket_db_pools::Database;
use std::path::PathBuf;

use auth::CookieDomain;

/// Returns the folder that holds the built frontend.
///
/// Debug builds use `static/` in the repository. Release builds use `static/` next to the
/// executable.
pub fn static_dir() -> PathBuf {
    if cfg!(debug_assertions) {
        PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/static"))
    } else {
        std::env::current_exe()
            .expect("failed to get current exe path")
            .parent()
            .expect("exe has no parent dir")
            .join("static")
    }
}

/// Reports that the server is running.
#[get("/health")]
fn health() -> &'static str {
    "OK"
}

/// Serves the frontend for any address that isn't a file, so that its own router can handle it.
#[get("/<_..>", rank = 20)]
async fn spa_fallback() -> Option<NamedFile> {
    NamedFile::open(static_dir().join("index.html")).await.ok()
}

/// Answers unknown API addresses with 404 instead of the frontend.
#[get("/<_..>", rank = 15)]
fn unknown_api_route() -> Option<()> {
    None
}

/// Builds the server from the given configuration.
///
/// Every site under the cookie's domain shares the same login. The API still works when the
/// frontend hasn't been built.
pub fn build(figment: Figment, cookie_domain: CookieDomain) -> Rocket<Build> {
    rocket::custom(figment)
        .manage(cookie_domain)
        .attach(db::UsersDb::init())
        .mount("/api", routes![health, unknown_api_route])
        .mount("/api", auth::routes())
        .mount(
            "/",
            FileServer::new(static_dir(), Options::Index | Options::Missing).rank(10),
        )
        .mount("/", routes![spa_fallback])
}
