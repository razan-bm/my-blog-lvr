# my-blog docs

A personal blog in two halves:

1. **A local CMS** written in Rust with [Loco](https://loco.rs). It runs only on your Mac (in Docker): you write and publish posts in a dashboard.
2. **A static website** built from that CMS and uploaded to Cloudflare Pages (free `*.pages.dev`). Only the static files are ever hosted.

## Where things stand (14 Dec 2026)

| Phase | What | Status |
|---|---|---|
| 1 | Backend: posts, tags, images, public + dashboard JSON API | ✅ Done |
| 2 | Dashboard at `/admin` (htmx, sign-in, editor, image library) | 🟡 Works and is covered by tests (46 in total pass); **not yet looked over in a real browser** |
| 3 | Static site (Astro) built from the public API, plus draft preview | 🟡 Builds cleanly from the dev API; **design not yet looked over in a real browser** |
| 4 | Deploy script: backup → build → safety checks → Cloudflare | ⏳ Not started |

What's left on phases 2 and 3 is a hands-on pass in a browser:

- Dashboard: the look, the Markdown editor, and image upload from the editor (that part is JavaScript, which the tests don't run).
- Site: the look at http://localhost:4321, and the dashboard's Preview button.

## Read in this order

1. [architecture.md](architecture.md): the big picture, and why it's built this way
2. [development.md](development.md): running it, everyday commands, troubleshooting
3. [api.md](api.md): every endpoint and the rules posts follow
4. [dashboard.md](dashboard.md): how the admin dashboard works
5. [site.md](site.md): the static Astro site and draft preview
6. [decisions.md](decisions.md): choices made along the way, and Loco/Astro quirks we hit
7. [roadmap.md](roadmap.md): what's left, in order
