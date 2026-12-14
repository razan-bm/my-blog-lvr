# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

@AGENTS.md

**Project notes stay in this repo.** Add findings and decisions here (or in `docs/`), not in `~/Documents/claude-docs`. This overrides the global claude-docs rule for this project.

**Keep `docs/` current.** It's the human-readable record (status, how things work, decisions). Update the matching page and the status table in `docs/README.md` whenever a feature lands or a decision changes.

## What this is

A blog backend in Rust using [Loco](https://loco.rs) 1.4 (Axum + SeaORM), started from the SaaS starter with JWT auth. **It only ever runs locally**, as a personal CMS. The public site is a separate static frontend: it's built from this API on the local machine, and only the build output is deployed to Cloudflare. Nothing here is hosted, so there is no production deployment to design for.

## Everything runs in Docker

No Rust toolchain is installed on the host. Run every `cargo` command inside the `app` container.

```bash
docker compose up -d                        # app (auto-reloads on save), Postgres, Mailpit, Adminer
docker compose logs -f app                  # server and worker output
docker compose exec app cargo loco generate scaffold post title:string! ...   # generators
docker compose exec app cargo loco db migrate
docker compose exec app cargo test                     # full suite
docker compose exec app cargo test some_test_name      # single test (name filter)
docker compose exec app cargo fmt --all
docker compose exec app cargo clippy --all-targets -- -D warnings
```

| URL | What |
|---|---|
| http://localhost:5150 | API (see below) |
| http://localhost:8025 | Mailpit, which catches all outgoing mail |
| http://localhost:8080 | Adminer DB GUI (server `pgsql`, user/pass `loco`/`loco`) |
| localhost:5432 | Postgres, for host GUI tools |

Opening the folder with VS Code's "Reopen in Container" (`.devcontainer/`) runs rust-analyzer inside `app`. Without that, the editor has no Rust support.

## Setup details that matter

- **Two databases.** `my_blog_development` (`DATABASE_URL`) and `my_blog_test` (`TEST_DATABASE_URL`, created by `docker/pgsql/create-test-db.sql` on first volume init). `config/test.yaml` was changed to read `TEST_DATABASE_URL` because the test config truncates its DB on every run. Never point the two at the same database.
- **Background jobs use the Postgres queue** (`pg_loco_queue` table), so they only run if a worker is running. The app container runs `loco start --server-and-worker`. Don't switch it to `--all` until a `scheduler:` job exists, or startup fails with `Scheduler(Empty)`.
- **Migrations run automatically on server start** in development (`auto_migrate: true`).
- **Build output lives in Docker volumes.** `CARGO_TARGET_DIR=/target` plus the cargo registry and git caches are named volumes, because builds on a macOS bind mount are very slow. A clean first build takes about 6 minutes. `docker compose down -v` deletes these caches *and* the database.
- **Auth is JWT bearer tokens.** `POST /api/auth/login` returns `token`, which goes in `Authorization: Bearer ...`. The JWT secrets in `config/*.yaml` are dev-only.
- **Registration is off in development** (`settings.allow_registration`, so `/api/auth/register` returns 404). It's on in `test.yaml` because the starter tests register users. Create your account with `cargo loco task user_create`.
- **Ports are bound to 127.0.0.1** in `compose.yaml`. Keep it that way: Adminer, Mailpit and an open API would otherwise be reachable from the LAN.

## API

| Surface | Routes | Auth |
|---|---|---|
| Public (used by the static build) | `GET /api/public/posts?tag=&page=`, `/api/public/posts/{slug}`, `/api/public/tags` | none, **published posts only** |
| Dashboard | `/api/admin/posts[/{pid}[/publish\|/unpublish]]`, `/api/admin/tags`, `/api/admin/uploads[/{pid}]` | JWT |
| Preview (Astro dev server only) | `GET /api/preview/posts[/{pid}]` | `x-preview-token` header = `settings.preview_token`; 404 when unset |
| Media | `GET /media/{file}` | none |

- Admin URLs use `pid` (UUID) and public ones use `slug`. Numeric ids never leave the API. Lists use the `Page<T>` envelope from `src/dtos/common.rs`.
- **Post rules live in `src/models/posts.rs`:** new posts are drafts; a slug derived from the title gets `-2`, `-3`… if taken; `published_at` is set on the first publish only; the slug is **locked once a post has ever been published** (`published_at` is set), because changing it would break links.
- **Uploads** (`src/models/uploads.rs`): images only, checked by magic bytes (not the client's Content-Type), 10 MB max (`limit_payload` is 12mb for the multipart overhead). Files go through `ctx.storage` (`storage:` block in config) into `./storage/media/`, which git ignores. Markdown references them as site-relative `/media/<pid>.<ext>`, so the static build must copy that folder.

## Static site (`site/`)

Astro 7 in the `site` container (node:24, http://localhost:4321). Details in `docs/site.md`.

```bash
docker compose run --rm -T --no-deps site npm run check   # astro check
docker compose run --rm -T --no-deps site npm run build   # into site/dist/, needs the app running
```

- Reads only `/api/public/*` at build time (`site/src/lib/api.ts`); any API failure must fail the build.
- `/media` is proxied to the app in dev and `storage/media/` is copied into `dist/media/` after a build (integrations in `astro.config.mjs`).
- `/preview/[pid]/` exists only under `astro dev`: it's added with `injectRoute` (a page exporting `getStaticPaths` stays static even in dev). The dashboard's Preview button links there via `settings.site_url`.
- The dev server caches `getStaticPaths` until restart, so published changes need `docker compose restart site`.
- zsh globs `[slug].astro` in shell paths: quote them.

## Loco 1.4 gotchas found here

- **`generate model` / `scaffold` applies its migration immediately.** To change a just-generated migration: `cargo loco db down 1`, edit, `cargo loco db migrate`. Otherwise your edit never runs.
- **Validation errors from `before_save` come back as 500s** unless they're mapped: Loco packs them into `DbErr::Custom` and never unpacks them. Map save errors through `models::save_error` (validation → 400, unique violation → 409). `models::field_error` builds a single-field 400.
- `generate controller` takes no `--htmx`/`--html`; no generator writes Tera views. Server-rendered pages are hand-written (`TeraView`, sessions and CSRF are in the prelude).
- In zsh, quote generator args containing `?` (`'upload:references?:cover_id'`), and don't pass a name plus its flags as one variable: `uploads --auth` became a controller called `uploads_auth`.
- Model names are plural and get pluralized naively (`media` became `medias`), so pick a word that pluralizes cleanly.
- A new table needs a line in `App::truncate` (`src/app.rs`) or test data leaks between runs.
- Tera is built without its optional filters (`urlencode` etc.); an unknown filter in any template fails app boot, and with it every test. Pre-compute in Rust.
- Session-dependent request tests need `request.save_cookies()` after `sign_in`, or flash/session updates are lost between requests.
