# Dashboard (phase 2)

> **Status:** the server side is covered by tests: sign-in, safe redirects after sign-in, form errors, creating, publishing, flash messages, live search and cross-site protection. The JavaScript parts (Markdown editor, uploading from the editor, unsaved-changes guard) and the visual design **haven't been checked in a real browser yet**.

Open http://localhost:5150/admin and sign in with your account (see [development.md](development.md#your-account)).

## What's there

- **Posts:** a list with Drafts/Published tabs and live title search (results update as you type).
- **Editor:** title, slug, excerpt, Markdown body, tags (comma-separated) and a cover image.
  - The Markdown editor (EasyMDE) has preview and side-by-side modes.
  - The **🖼 Image** toolbar button uploads a picture and inserts it at the cursor.
  - Leaving the slug empty makes one from the title. After the first publish the field is locked.
  - Mistakes show next to the field, and what you typed is kept.
- **Publish / Unpublish / Delete** sit in the side panel. Publishing only marks the post as live: the public site changes when you rebuild and deploy it (phase 4).
- **Preview** opens the post on the site's dev server in a new tab, drafts included, using the last saved version. It only shows when `PREVIEW_TOKEN` and `SITE_DEV_URL` (default `http://localhost:4321`) are set.
- **Unsaved-changes guard:** if you've edited and click Publish, Delete or a link, it asks first, so edits aren't lost.
- **Images page:** upload with alt text, browse thumbnails, click a snippet to copy its Markdown, delete.

## How it works

- **Pages are rendered on the server** with Tera templates in `assets/views/dashboard/`, and **htmx** makes navigation feel instant: `hx-boost` swaps pages without full reloads, and the search box fetches just the table rows.
- **Sign-in uses a session cookie**, separate from the JSON API's JWT tokens. The cookie holds only your user id and is signed so it can't be forged. After sign-in you're sent back to the page you asked for, as long as it's a dashboard page.
- **Cross-site protection:** Loco's `forgery_protection` refuses form posts that come from another website (it checks the browser's `Sec-Fetch-Site` / `Origin` headers), so forms need no hidden tokens.
- **Works offline:** htmx and EasyMDE are saved in `assets/static/vendor/`, and EasyMDE's CDN icons and spell checker are switched off (the toolbar uses text labels instead).

## Files

| File | Role |
|---|---|
| `src/controllers/admin_session.rs` | Sign in and sign out |
| `src/controllers/dashboard.rs` | Every dashboard page and action |
| `assets/views/dashboard/` | Templates: `layout`, `login`, `posts/index`, `posts/_rows` (the htmx search result), `posts/form`, `uploads/index` |
| `assets/static/admin/admin.css`, `admin.js` | Styles and behaviour |
| `src/initializers/view_engine.rs` | Loads the templates |
