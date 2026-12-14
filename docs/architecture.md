# Architecture

## The idea

```
Your Mac (Docker)                                          Cloudflare Pages
┌───────────────────────────────────────────┐
│ Dashboard  localhost:5150/admin           │
│     │ write · edit · publish              │
│     ▼                                     │
│ Loco app ──► Postgres  (+ images in       │
│     │        ./storage/media)             │
│     │ public JSON API (published only)    │
│     ▼                                     │
│ Astro site build  → dist/ (plain HTML)    │──wrangler──►  your-blog.pages.dev
└───────────────────────────────────────────┘
```

- **The API is never hosted.** It's a CMS for one person, on one machine. That keeps hosting free and removes a whole class of security worries.
- **So the site has to be built on your Mac.** Cloudflare's own Git-connected builds can't reach a local API. Deploys are always "build locally, upload `dist/`".
- **Drafts can't leak.** The site build only uses `/api/public/*`, which returns published posts and nothing else. Draft preview runs only on the local Astro dev server (see [site.md](site.md)).

## Inside the Loco app

Loco is "Rails for Rust", built on Axum (web) and SeaORM (database).

| Folder | What lives there |
|---|---|
| `src/models/` | All the rules: creating drafts, slugs, publishing, tags, uploads. `_entities/` is generated from the database; never edit it by hand |
| `src/controllers/` | Thin handlers: parse the request, call a model, render the answer |
| `src/dtos/` | The JSON shapes sent to clients (database rows never go out directly) |
| `assets/views/dashboard/` | Dashboard HTML templates (Tera) |
| `assets/static/` | Dashboard CSS and JS, including vendored htmx and EasyMDE |
| `migration/src/` | Database schema changes |
| `config/*.yaml` | All settings (dev, test, production) |
| `tests/` | Request and model tests |

## Data model

| Table | Holds | Notes |
|---|---|---|
| `users` | You (the author) | From Loco's starter |
| `posts` | Title, slug, excerpt, Markdown body, status, publish date, author, cover | Slug is unique |
| `tags` + `post_tags` | Tags, and which posts have them | Each (post, tag) pair at most once |
| `uploads` | Image records | The files themselves are in `./storage/media/` |

Deleting a post removes its tag links. Deleting an image clears it as a cover from any post using it.
