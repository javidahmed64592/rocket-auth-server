# Rocket Auth Server

A login server for a home network. nginx asks it whether each request is logged in before passing the request on to a protected site.
Rust and Rocket backend, with a React login page.

## How a Request Is Checked

1. A request reaches nginx for a protected site, such as `app${AUTH_COOKIE_DOMAIN}`.
2. nginx's `auth_request` calls `/api/verify`, which checks the `session` cookie.
3. If the cookie is valid, nginx passes the request to the site. If not, it redirects to the login page with the original address in `redirect`.

Every site shares one cookie, set for `AUTH_COOKIE_DOMAIN`, so one login covers them all.

## Layout

- `src/main.rs` - Starts Rocket, and serves the API and the login page
- `src/auth.rs` - `/api/login`, `/api/logout` and `/api/verify`
- `src/db.rs` - The user database, and a check at startup that it exists
- `src/bin/create_user.rs` - Command to add users, which also creates the database
- `frontend/` - Login and error pages (Vite, React, TypeScript and MUI), built into `static/`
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
- **Changing `ROCKET_SECRET_KEY` logs everyone out.**
- **The server opens the database read-only.** Only `create-user` writes to it.

## Adding a Site

The README has the full steps. In short: copy the example template, put the app on `authnet` with no published ports, add a DNS record, and run `docker compose up -d --force-recreate nginx`.

A hostname without a template gets the login site instead of an error, so a page loading doesn't prove that the new site works.

## Commands

```sh
docker compose up -d --build                                               # Build and start everything
docker compose run --rm rocket-auth ./create-user db/users.sqlite <name>   # Add a user

cargo fmt --check && cargo clippy -- -D warnings                           # Formatting and linting
cargo test && cargo deny check                                             # Tests and dependency checks

# Login page, from frontend/
npm ci
npm run lint:check && npm run format:check                                 # Check only; lint and format make changes
npm run build                                                              # Needs VITE_AUTH_COOKIE_DOMAIN to work in a browser
```
