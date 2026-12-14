# Static site (phase 3)

> **Status:** built and checked: `astro check` shows 0 errors, and `astro build` produces every page from the dev API. The design is a minimal first pass that **hasn't been looked over in a real browser yet**.

The public website is an [Astro](https://astro.build) project in `site/`. It reads published posts from the Loco app's public API and turns them into plain HTML files in `site/dist/`. That folder is all that will ever be uploaded to Cloudflare Pages (phase 4).

## Running it

The `site` container starts with everything else (`docker compose up -d`):

| Open | What |
|---|---|
| http://localhost:4321 | The site, live from the CMS |
| http://localhost:4321/preview/&lt;pid&gt;/ | Any post, drafts included (the dashboard's **Preview** button opens this) |

```bash
docker compose logs -f site                                       # dev server output
docker compose restart site                                       # pick up new or changed posts (see below)
docker compose run --rm -T --no-deps site npm run check           # type-check
docker compose run --rm -T --no-deps site npm run build           # build into site/dist/
docker compose run --rm -T --no-deps site npm install <package>   # add a package
```

**The dev server doesn't see new posts until it restarts.** Astro works out the list of pages once, when the server starts, and keeps it. So a post you publish or edit won't show on the home page, tag pages or its own page until `docker compose restart site`. The **preview page is always fresh**, so use it while writing.

## Pages

| URL | Page |
|---|---|
| `/` and `/page/2/`… | Newest posts, 10 per page |
| `/posts/<slug>/` | One post: cover, tags, rendered Markdown |
| `/tags/` and `/tags/<slug>/` | All tags with counts, and each tag's posts |
| `/rss.xml` | RSS feed |
| `/sitemap-index.xml` | Sitemap for search engines (404 left out) |
| `/404.html` | Not-found page (Cloudflare Pages serves it automatically) |

Every page has a title, description, canonical link and Open Graph tags; a post's cover becomes its share image. URLs always end in `/`.

## How it works

- **API client** (`src/lib/api.ts`): fetches every published post once per build and shares the result between pages. If the API is down or answers with an error, **the build fails loudly**, so a half-empty site can't be produced by accident.
- **Markdown** (`src/lib/markdown.ts`): rendered with Astro's own pipeline: GitHub-flavoured Markdown, plus code highlighting that follows light/dark mode.
- **Design** (`src/styles/global.css`): one narrow column, serif body text and system-font headings. Light and dark follow the system setting.
- **Images:** posts point at `/media/<file>`.
  - In dev, the site passes those requests on to the Loco app.
  - In a build, `storage/media/` is copied into `dist/media/`.
  - The copy includes every upload, even ones only used by drafts. Their names are random ids, so they can't be guessed, but they are online.
- **Preview** (`src/preview/PreviewPost.astro`):
  - Only added when running `astro dev`, so a build never contains a preview page.
  - It reads drafts from `/api/preview/*` with the shared `PREVIEW_TOKEN`, which is set in `compose.yaml`.

## Settings

| Variable | Default | Used for |
|---|---|---|
| `API_URL` | `http://localhost:5150` (the container uses `http://app:5150`) | Where posts come from |
| `SITE_URL` | `https://my-blog.pages.dev` | Canonical links, RSS, sitemap. **Set it to the real address once the Cloudflare project exists** |
| `PREVIEW_TOKEN` | none | Preview page only |
| `MEDIA_DIR` | `../storage/media` | Uploads to copy into the build |

The site's name and description are in `src/config.ts`.

## Files

| File | Role |
|---|---|
| `site/astro.config.mjs` | Site URL, sitemap, media proxy and copy, dev-only preview route |
| `site/src/lib/` | API client, Markdown, date formatting, preview fetch |
| `site/src/layouts/Base.astro` | HTML shell, SEO tags, header and footer |
| `site/src/components/` | Post list, pager, post body |
| `site/src/pages/` | The pages in the table above |
