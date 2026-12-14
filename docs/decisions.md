# Decisions and lessons

## Choices

| Decision | Why |
|---|---|
| **Rust + Loco** instead of Laravel | You wanted to learn Rust. Loco gives the Laravel/Rails experience: generators, migrations, ORM, auth, jobs, mailers |
| **Local-only CMS, static public site** | Free hosting (only static files go online), nothing exposed to attack, fast pages |
| **Everything in Docker** | Nothing installed on the Mac; one command starts it all; easy to wipe |
| **Postgres** | You wanted to try it. It also gives proper unique constraints and case-insensitive search (`ILIKE`) |
| **Postgres job queue** (not Redis) | One less service; emails still go out in the background |
| **htmx dashboard inside Loco** (not a React app) | A single app, all Rust, no second frontend build to maintain |
| **Session cookie for the dashboard**, JWT for the JSON API | Sessions suit server-rendered pages; JWT suits scripts and the build |
| **Slugs lock on first publish** | Changing a URL after sharing it breaks links |
| **Markdown in the database, rendered by Astro** | One renderer, so the dashboard preview (via Astro, in phase 3) matches the live site exactly |
| **Images checked by contents** | A renamed text or SVG file can't sneak in as a "PNG" |
| **Registration off** | One author; create the account with a task |

## Loco 1.4 quirks we hit

- **`generate model` / `scaffold` runs its migration immediately.** To change a just-generated migration: `cargo loco db down 1`, edit, `cargo loco db migrate`.
- **Validation errors came back as 500s.** Loco hides them inside a database error and never unpacks them. `save_error` in `src/models/mod.rs` turns them back into 400s, and duplicate slugs into 409s.
- **No htmx/HTML generator any more** in 1.4: dashboard templates are hand-written.
- **Names are pluralized naively:** `media` became `medias`, which is why the table is called `uploads`.
- **zsh vs generators:** quote arguments containing `?`, and pass flags separately. `uploads --auth` in one variable created a controller called `uploads_auth`.
- **`--all` start mode** fails with `Scheduler(Empty)` until a scheduled job exists.
- **Test config truncates its database every run**, so tests get their own database (`TEST_DATABASE_URL`).
- **Tera comes without its optional filters** (no `urlencode`, for example). One unknown filter in any template stops the whole app from starting. Encode values in Rust and pass them in instead.
- **The test client drops response cookies by default.** Tests that rely on the session changing (flash messages) call `request.save_cookies()` after `sign_in`.
