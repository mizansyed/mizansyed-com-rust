# mizansyed.com

Personal link-up page for Mizan Syed, rebuilt with [Laravel for Rust](https://laravel.com/rust/docs) (`laravel-rust` 0.2). It is a single server-rendered page with no React on the front end.

## What's in it

- **One page** at `/`: a Jinja view (`resources/views/home.html`) styled with Tailwind CSS 4 and the Figtree font.
- **Profile links** (GitHub, LinkedIn, Twitter, Bluesky, dev-null) are defined in one place, `src/http/handlers/home.rs`, and passed to the view.
- **AI and SEO friendly:** JSON-LD (`ProfilePage` / `Person`), Open Graph and Twitter card tags, a canonical URL, and `rel="me"` on profile links.
- **Static files** in `public/`: `llms.txt`, `robots.txt`, `sitemap.xml`, and the social preview image `og.png` (1200×630).
- **SQLite** database, created on first connect. The page itself doesn't use it, but the framework's session, cache and queue drivers do.

## Requirements

- Rust (edition 2024; see `rust-version` in `Cargo.toml`)
- Node.js and npm
- The `laravel` CLI (optional): `cargo run -- <command>` works as a substitute

## Getting started

```sh
npm install
cp .env.example .env     # skip if .env already exists
```

Point `.env` at SQLite:

```dotenv
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

Then create the tables and start everything:

```sh
laravel migrate          # or: cargo run -- migrate
npm run dev
```

`npm run dev` runs the Rust server, the queue worker and Vite together. The site is at <http://localhost:8000>. Edits to templates and CSS hot-reload.

## Commands

| Task | Command |
| --- | --- |
| Run tests | `cargo test` |
| Lint Rust | `cargo clippy --all-targets` |
| Format Rust | `cargo fmt` |
| Typecheck frontend | `npm run types:check` |
| Lint/format frontend | `npm run check` / `npm run check:fix` |
| Build assets | `npm run build` |

## Project layout

| Path | Purpose |
| --- | --- |
| `src/app.rs` | Application setup: migrations, auth, routing, middleware |
| `src/routes/web.rs` | Routes (`/` and the 404 fallback) |
| `src/http/handlers/home.rs` | Home page handler and profile URLs |
| `resources/views/home.html` | The page template, including SEO metadata |
| `resources/css/app.css` | Tailwind entry, theme and animation |
| `public/` | Static files served as-is (`llms.txt`, `robots.txt`, `sitemap.xml`, `og.png`) |
| `tests/home.rs` | Test for the home page |

## Editing the page

- **Change a profile link:** edit the URL in `src/http/handlers/home.rs`. Also update `public/llms.txt`, which lists the same profiles.
- **Change the tagline:** edit `resources/views/home.html`. The tagline also appears in the Open Graph and Twitter meta tags, the JSON-LD description, `public/llms.txt` and `public/og.png`, so update those too.
- **Regenerate `og.png`:** render a 1200×630 screenshot of the design and save it to `public/og.png`.

## Deploying

1. Run `npm run build` to generate `public/build/`, which is git-ignored.
2. Build the Rust binary with `cargo build --release`.
3. Set production values in `.env` (`APP_ENV`, `APP_KEY`, `APP_URL`, `DATABASE_URL`) and run `migrate`. Generate a production key with `<binary> key:generate --show`, where `<binary>` is `target/release/mizansyed-com-rust`.

The canonical URL, sitemap, Open Graph image and JSON-LD all use `https://www.mizansyed.com/`. Update them if the site moves to another domain.

See the framework's [deployment guide](https://laravel.com/rust/docs/deployment) for details.

## License

See [LICENSE.md](LICENSE.md).
