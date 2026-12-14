# Roadmap

## Phase 2: finish the dashboard
- [x] Request tests for the dashboard (sign-in, safe redirects, form errors, create, publish, flash, live search, cross-site refusal)
- [ ] Walk through it in a browser: look and feel, the Markdown editor, uploading images from the editor, the unsaved-changes guard
- [ ] Fix whatever that turns up

## Phase 3: static site (Astro, in `site/`)
- [x] Home page (paginated), post pages, tag pages, RSS feed, sitemap, 404, SEO tags
- [x] Minimal design to start
- [x] Copy `storage/media/` into the site at build time (and proxy `/media` in dev)
- [x] Preview drafts from the dashboard via Astro's dev server
- [x] Runs as a `site` container in `compose.yaml`
- [ ] Look it over in a browser (with some real posts, code blocks and images) and adjust the design
- [ ] Pick the real site name and description (`site/src/config.ts`)

## Phase 4: deploy (one command)
- [ ] Back up the database (`pg_dump` into `backups/`, git-ignored)
- [ ] Build the site from the public API, with `SITE_URL` set to the real address
- [ ] Refuse to deploy if the API is down, no posts were fetched, or the HTML mentions `localhost`
- [ ] Upload to Cloudflare Pages with `wrangler` (needs your Cloudflare account and an API token in a git-ignored `.env`)

## Later, maybe
- A "Deploy" button in the dashboard
- Comments via Giscus (stored in GitHub Discussions)
- Redirects for renamed posts
- `git init` the repo
