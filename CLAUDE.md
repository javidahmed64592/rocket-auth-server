# Rocket Auth Server

A login server for a home network. nginx asks it whether each request is logged in before passing the request on to a protected site.
Rust and Rocket backend, with a React login page.

## How a Request Is Checked

1. A request reaches nginx for a protected site, such as `app${AUTH_COOKIE_DOMAIN}`.
2. nginx's `auth_request` calls `/api/verify`, which checks the `session` cookie.
3. If the cookie is valid, nginx passes the request to the site. If not, it redirects to the login page with the original address in `redirect`.

Every site shares one cookie, set for `AUTH_COOKIE_DOMAIN`, so one login covers them all.

## Layout

- `src/lib.rs` - `build()`, which puts the server together, and serves the login page
- `src/main.rs` - Loads `.env` and starts the server
- `src/auth.rs` - `/api/login`, `/api/logout` and `/api/verify`
- `src/db.rs` - The user database, adding users, and a check at startup that it exists
- `src/bin/create_user.rs` - Command to add users, which also creates the database
- `tests/server.rs` - Tests that send requests to the whole server
- `docs/maintenance_guide.md` - Development guide, included in the published documentation
- `frontend/` - Login and error pages (Vite, React, TypeScript and MUI), built into `static/`
- `frontend/src/lib/redirect.ts` - Decides where the login page may send someone afterwards
- `frontend/src/lib/theme.ts` - The neon terminal theme, the same file in `pi-mcp-server` and `rust-base-server`. Change it in all of them
- `nginx/snippets/auth.conf.template` - The login check, included by every protected site
- `nginx/templates/` - One file per site. Only the auth and test sites are committed
- `nginx/examples/` - The template to copy for a new site

## Rules That Are Easy to Break

- **Never commit other sites' templates from `nginx/templates/`.** They're specific to one host, and show up as untracked files.
- **Protected apps must not publish ports.** They join the `authnet` network, so nginx is the only way to reach them. A request sent straight to an app skips the login.
- **Protected locations need `Cache-Control: no-store`,** or browsers show cached pages after logging out.
- **Set the upstream through a variable** (`set $upstream_app container:port;`). nginx then looks the name up for each request, and still starts when the app is down.
- **API calls can't follow the login redirect.** Clients such as MCP servers need their own location without `auth_request`, and their own check.
- **`AUTH_COOKIE_DOMAIN` and `VITE_AUTH_COOKIE_DOMAIN` must match.** The second is built into the login page, which refuses to redirect to any other domain. Rebuild the image after changing it.
- **Check the scheme of a redirect as well as its domain.** `javascript://app.lab.home.arpa/...` is under the domain, and opening it runs a script on the login site.
- **Both Docker stages use the same Debian release.** A newer one for the build can need a C library that the runtime image doesn't have.
- **Changing `ROCKET_SECRET_KEY` logs everyone out.**
- **The server opens the database read-only.** Only `create-user` writes to it.
- **The Docker CI workflow logs in through nginx,** with a certificate, key and user that it makes for the run. It uses the `auth` and `testapp` sites, `create-user` and `.env.example`, so change it with them.
- **The job names in `.github/workflows/` are required checks on GitHub,** and the same in every Rust repository. Renaming one blocks every pull request. The rulesets are in [actions-template-rust](https://github.com/javidahmed64592/actions-template-rust).

## Adding a Site

The README has the full steps. In short: copy the example template, put the app on `authnet` with no published ports, add a DNS record, and run `docker compose up -d --force-recreate nginx`.

A hostname without a template gets the login site instead of an error, so a page loading doesn't prove that the new site works.

A site that takes uploads over 1 MB needs `client_max_body_size` in its `server` block. In the `location` block nginx still answers 413, because the login check keeps the default limit.

## Commands

```sh
docker compose up -d --build                                               # Build and start everything
docker compose run --rm rocket-auth ./create-user db/users.sqlite <name>   # Add a user

cargo fmt --check && cargo clippy --all-targets -- -D warnings             # Formatting and linting
cargo test && cargo deny check                                             # Tests and dependency checks

# Login page, from frontend/
npm ci
npm run quality                                                            # Type checking, linting and formatting
npm run test                                                               # Run tests
npm run build                                                              # Needs VITE_AUTH_COOKIE_DOMAIN to work in a browser
```

## Conventions

- Doc comments on everything, including modules and tests. `missing_docs` is a warning, and CI treats warnings as errors.
- [rust-base-server](https://github.com/javidahmed64592/rust-base-server) is this server's template. Copy changes to shared files across by hand.
- The workflows use the shared actions in [actions-template-rust](https://github.com/javidahmed64592/actions-template-rust) at `@main`, so change what a job does there.
- The version must match in `Cargo.toml` and `Cargo.lock`.
