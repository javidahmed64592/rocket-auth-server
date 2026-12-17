//! Tests that send requests to the whole server, with a user database in a temporary folder.

use rocket::figment::providers::Serialized;
use rocket::http::{ContentType, Cookie, SameSite, Status};
use rocket::local::asynchronous::Client;
use rocket_auth_server::{auth::CookieDomain, build, db};
use rocket_db_pools::sqlx::sqlite::SqlitePoolOptions;
use tempfile::TempDir;

/// The domain that the protected sites share.
const DOMAIN: &str = ".lab.home.arpa";

/// A running server with one user, `alice`, whose password is `secret`.
struct TestServer {
    client: Client,
    /// Deletes the database when the test ends.
    _folder: TempDir,
}

impl TestServer {
    /// Creates the database and starts the server.
    async fn start() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let users_db = folder.path().join("users.sqlite");

        let pool = SqlitePoolOptions::new()
            .connect(&format!("sqlite://{}?mode=rwc", users_db.display()))
            .await
            .unwrap();
        assert!(db::create_user(&pool, "alice", "secret").await.unwrap());
        assert!(!db::create_user(&pool, "alice", "other").await.unwrap());
        pool.close().await;

        let figment = rocket::Config::figment()
            .merge(Serialized::global(
                "databases.users_db.url",
                format!("file:{}?mode=ro", users_db.display()),
            ))
            .merge(("log_level", "off"));
        let server = build(figment, CookieDomain(DOMAIN.to_string()));

        Self {
            client: Client::tracked(server).await.unwrap(),
            _folder: folder,
        }
    }

    /// Sends a GET request and returns the status.
    async fn get(&self, path: &str) -> Status {
        self.client.get(path.to_string()).dispatch().await.status()
    }

    /// Logs in, and returns the status and the session cookie if one was set.
    async fn login(&self, username: &str, password: &str) -> (Status, Option<Cookie<'static>>) {
        let response = self
            .client
            .post("/api/login")
            .header(ContentType::JSON)
            .body(format!(
                r#"{{"username": "{username}", "password": "{password}"}}"#
            ))
            .dispatch()
            .await;
        let cookie = response.cookies().get("session").cloned();
        (response.status(), cookie)
    }

    /// Asks whether the request is logged in, as nginx does. Returns the status and `X-User`.
    async fn verify(&self) -> (Status, Option<String>) {
        let response = self.client.get("/api/verify").dispatch().await;
        let user = response.headers().get_one("X-User").map(str::to_string);
        (response.status(), user)
    }
}

/// The health check works without a login.
#[rocket::async_test]
async fn health_needs_no_login() {
    let server = TestServer::start().await;
    assert_eq!(server.get("/api/health").await, Status::Ok);
}

/// Logging in makes nginx's check pass with the username, and logging out makes it fail again.
#[rocket::async_test]
async fn login_and_logout_control_access() {
    let server = TestServer::start().await;
    assert_eq!(server.verify().await, (Status::Unauthorized, None));

    assert_eq!(server.login("alice", "secret").await.0, Status::Ok);
    assert_eq!(
        server.verify().await,
        (Status::Ok, Some("alice".to_string()))
    );

    server.client.post("/api/logout").dispatch().await;
    assert_eq!(server.verify().await, (Status::Unauthorized, None));
}

/// Every site under the domain gets the cookie, scripts can't read it, and it doesn't hold the
/// username in plain text.
#[rocket::async_test]
async fn session_cookie_covers_every_site() {
    let server = TestServer::start().await;
    let cookie = server.login("alice", "secret").await.1.unwrap();
    // A leading dot means the same as none, and the cookie library leaves it out.
    assert_eq!(cookie.domain(), Some(DOMAIN.trim_start_matches('.')));
    assert_eq!(cookie.path(), Some("/"));
    assert_eq!(cookie.same_site(), Some(SameSite::Lax));
    assert_eq!(cookie.http_only(), Some(true));
    assert!(!cookie.value().contains("alice"));
}

/// Logging out names the domain and path that the cookie was set with, or browsers would keep it.
#[rocket::async_test]
async fn logout_removes_the_shared_cookie() {
    let server = TestServer::start().await;
    server.login("alice", "secret").await;
    let response = server.client.post("/api/logout").dispatch().await;
    let header = response.headers().get_one("Set-Cookie").unwrap();
    assert!(header.starts_with("session=;"), "{header}");
    assert!(header.contains("Max-Age=0"), "{header}");
    assert!(header.contains("Path=/"), "{header}");
    assert!(header.contains("Domain=lab.home.arpa"), "{header}");
}

/// A wrong password, or an unknown user, is refused. A second user with a taken name doesn't
/// change the first one's password.
#[rocket::async_test]
async fn wrong_credentials_are_refused() {
    let server = TestServer::start().await;
    for (username, password) in [("alice", "wrong"), ("alice", "other"), ("bob", "secret")] {
        assert_eq!(
            server.login(username, password).await,
            (Status::Unauthorized, None),
            "{username}/{password}"
        );
    }
    assert_eq!(server.verify().await, (Status::Unauthorized, None));
}

/// A session cookie that the server didn't encrypt is refused.
#[rocket::async_test]
async fn forged_cookie_is_refused() {
    let server = TestServer::start().await;
    let response = server
        .client
        .get("/api/verify")
        .cookie(("session", "alice"))
        .dispatch()
        .await;
    assert_eq!(response.status(), Status::Unauthorized);
    assert_eq!(response.headers().get_one("X-User"), None);
}

/// An unknown API address is a 404, not the frontend.
#[rocket::async_test]
async fn unknown_api_address_is_not_found() {
    let server = TestServer::start().await;
    assert_eq!(server.get("/api/missing").await, Status::NotFound);
}
