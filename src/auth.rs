//! Logging in and out, and the check that nginx makes for each request to a protected site.

use argon2::password_hash::PasswordVerifier;
use argon2::{Argon2, PasswordHash};
use rocket::http::{Cookie, CookieJar, Header, SameSite, Status};
use rocket::request::{FromRequest, Outcome, Request};
use rocket::serde::json::Json;
use rocket::{Route, State};
use rocket_db_pools::{Connection, sqlx};
use serde::Deserialize;

use crate::db::UsersDb;

/// The name of the encrypted cookie that holds the username.
const SESSION_COOKIE: &str = "session";

/// The domain of the session cookie, such as `.lab.home.arpa`. Every site under it shares the
/// login.
pub struct CookieDomain(pub String);

/// The body of a login request.
#[derive(Deserialize)]
struct Credentials {
    username: String,
    password: String,
}

/// The user who sent the request.
///
/// An endpoint that takes this answers 401 unless the request has a valid session cookie.
pub struct AuthenticatedUser {
    /// The name that the user logged in with.
    pub username: String,
}

#[rocket::async_trait]
impl<'r> FromRequest<'r> for AuthenticatedUser {
    type Error = ();

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        match req.cookies().get_private(SESSION_COOKIE) {
            Some(cookie) => Outcome::Success(AuthenticatedUser {
                username: cookie.value().to_string(),
            }),
            None => Outcome::Error((Status::Unauthorized, ())),
        }
    }
}

/// An empty response with the username in `X-User`, which nginx can pass on to the site.
#[derive(Responder)]
struct VerifiedUser {
    body: (),
    user: Header<'static>,
}

/// Creates a session cookie for every site under the domain.
///
/// Browsers only remove a cookie when its domain and path match the ones it was set with, so
/// logging in and out both use this.
fn session_cookie(username: String, domain: &CookieDomain) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, username))
        .domain(domain.0.clone())
        .path("/")
        .same_site(SameSite::Lax)
        .build()
}

/// Checks the username and password, and sets the session cookie if they're correct.
#[post("/login", data = "<creds>")]
async fn login(
    creds: Json<Credentials>,
    mut db: Connection<UsersDb>,
    cookies: &CookieJar<'_>,
    cookie_domain: &State<CookieDomain>,
) -> Status {
    let row: Option<(String, String)> =
        sqlx::query_as("SELECT username, password_hash FROM users WHERE username = ?")
            .bind(&creds.username)
            .fetch_optional(&mut **db)
            .await
            .unwrap_or(None);

    let (username, password_hash) = match row {
        Some(row) => row,
        None => return Status::Unauthorized,
    };

    let parsed_hash = match PasswordHash::new(&password_hash) {
        Ok(hash) => hash,
        Err(_) => return Status::InternalServerError,
    };

    match Argon2::default().verify_password(creds.password.as_bytes(), &parsed_hash) {
        Ok(()) => {
            cookies.add_private(session_cookie(username, cookie_domain));
            Status::Ok
        }
        Err(_) => Status::Unauthorized,
    }
}

/// Removes the session cookie.
#[post("/logout")]
fn logout(cookies: &CookieJar<'_>, cookie_domain: &State<CookieDomain>) -> Status {
    cookies.remove_private(session_cookie(String::new(), cookie_domain));
    Status::Ok
}

/// Answers nginx's `auth_request`: 200 if the request is logged in, and 401 if not.
#[get("/verify")]
fn verify(user: AuthenticatedUser) -> VerifiedUser {
    VerifiedUser {
        body: (),
        user: Header::new("X-User", user.username),
    }
}

/// Returns the routes to mount at `/api`.
pub fn routes() -> Vec<Route> {
    routes![login, logout, verify]
}
