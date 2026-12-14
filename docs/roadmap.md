# Roadmap

## Phase 2: finish the dashboard
- [x] Request tests for the dashboard (sign-in, safe redirects, form errors, create, publish, flash, live search, cross-site refusal)
- [ ] Walk through it in a browser: look and feel, the Markdown editor, uploading images from the editor, the unsaved-changes guard
- [ ] Fix whatever that turns up

## Phase 3: static site (Astro, in `site/`)
- [ ] Home page (paginated), post pages, tag pages, RSS feed, sitemap, 404, SEO tags
- [ ] Minimal design to start
- [ ] Copy `storage/media/` into the site at build time
- [ ] Preview drafts from the dashboard via Astro's dev server
- [ ] Runs as a `site` container in `compose.yaml`

## Phase 4: deploy (one command)
- [ ] Back up the database (`pg_dump` into `backups/`, git-ignored)
- [ ] Build the site from the public API
- [ ] Refuse to deploy if the API is down, no posts were fetched, or the HTML mentions `localhost`
- [ ] Upload to Cloudflare Pages with `wrangler` (needs your Cloudflare account and an API token in a git-ignored `.env`)

## Later, maybe
- A "Deploy" button in the dashboard
- Comments via Giscus (stored in GitHub Discussions)
- Redirects for renamed posts
- `git init` the repo
