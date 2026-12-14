# API

Three surfaces. Admin URLs use a post's `pid` (a UUID); public URLs use its `slug`. Numeric database ids are never exposed.

## Public: used by the static site build (no auth)

| Request | Returns |
|---|---|
| `GET /api/public/posts?page=1&page_size=25&tag=rust` | Published posts, newest first, without the body |
| `GET /api/public/posts/{slug}` | One published post, with its Markdown body. Drafts return 404 |
| `GET /api/public/tags` | Tags used by published posts, with counts |
| `GET /media/{file}` | An uploaded image |

Lists come in this envelope:

```json
{ "items": [ ... ], "page": 1, "page_size": 25, "total_pages": 1, "total_items": 3 }
```

## Dashboard JSON API (JWT)

Get a token from `POST /api/auth/login` (`{"email", "password"}`), then send `Authorization: Bearer <token>`.

| Request | Does |
|---|---|
| `GET /api/admin/posts?status=draft&q=rust` | All posts, drafts included; `q` searches titles (case-insensitive) |
| `POST /api/admin/posts` | Create a draft |
| `GET / PUT / DELETE /api/admin/posts/{pid}` | Read, edit, delete |
| `POST /api/admin/posts/{pid}/publish` and `/unpublish` | Change status |
| `GET /api/admin/tags` | Every tag |
| `GET / POST /api/admin/uploads`, `DELETE /api/admin/uploads/{pid}` | Images (upload is multipart: `file`, optional `alt`) |

Create and edit take:

```json
{ "title": "Hello", "slug": null, "excerpt": "Short summary", "body_md": "# Hi",
  "cover": "<upload pid or null>", "tags": ["Rust", "Web"] }
```

## Draft preview (shared token)

Used only by the Astro dev server's preview page. The request must carry the header `x-preview-token` matching `settings.preview_token` (from `PREVIEW_TOKEN` in `compose.yaml`).

| Request | Does |
|---|---|
| `GET /api/preview/posts` | Every post, drafts included: `pid`, `slug`, `title`, `status` |
| `GET /api/preview/posts/{pid}` | One post, in the same shape as the public post endpoint |

With no token configured these routes answer 404; with a wrong or missing token, 401.

## The rules posts follow

- New posts are always **drafts**.
- **Slug:** leave it out and one is made from the title. If that's taken, it becomes `-2`, `-3`… A slug you type yourself that's already in use gives **409**. A malformed slug gives **400**.
- **Slugs lock on first publish.** After a post has ever been published, its slug can't change, because that would break links people have shared.
- **Publish date** is set the first time a post is published. Unpublishing and republishing keeps the original date.
- **Tags** are created on the fly and de-duplicated: "Rust" and "rust " are the same tag.
- **Images:** PNG, JPEG, GIF, WebP or AVIF, up to 10 MB. The type is checked from the file's contents, not its name. Images are referenced in Markdown as `/media/<pid>.<ext>`.

## Errors

| Status | Meaning |
|---|---|
| 400 | Invalid input, with per-field messages: `{"errors": {"slug": [{"code": "...", "message": "..."}]}}` |
| 401 | Missing or bad token |
| 404 | No such thing (or a draft, on the public API) |
| 409 | Slug already taken |
