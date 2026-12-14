# Development

Everything runs in Docker. There is **no Rust installed on the Mac itself**, so every `cargo` command goes through the `app` container.

## Start and stop

```bash
docker compose up -d          # app + site + Postgres + Mailpit + Adminer
docker compose logs -f app    # watch the server (it rebuilds on every save)
docker compose stop           # stop everything, keep the data
```

The first build after a fresh start or `cargo clean` takes **about 6 minutes**; after that, rebuilds are incremental.

| Open | What |
|---|---|
| http://localhost:5150/admin | The dashboard |
| http://localhost:4321 | The static site's dev server (see [site.md](site.md)) |
| http://localhost:5150/api/public/posts | Public API |
| http://localhost:8025 | Mailpit: every email the app sends lands here |
| http://localhost:8080 | Adminer database browser (server `pgsql`, user and password `loco`) |

All ports listen on `127.0.0.1` only, so nobody else on your Wi-Fi can reach them.

**Editor support:** in VS Code, run "Reopen in Container" (`.devcontainer/`). Rust autocomplete only works inside the container.

## Your account

Public registration is turned off. Create your login once:

```bash
docker compose exec app cargo loco task user_create email:you@example.com name:You password:choose-one
```

The dev database still has a test account from development (`test@example.com` / `secret123`) and a few sample posts. Delete them whenever you like.

## Everyday commands

```bash
docker compose exec app cargo test                    # all tests (uses a separate test database)
docker compose exec app cargo test slug_can_change    # one test, by name
docker compose exec app cargo fmt --all               # format
docker compose exec app cargo clippy --all-targets -- -D warnings   # lint
docker compose exec app cargo loco routes             # list every route
docker compose exec app cargo loco db migrate         # apply migrations (also automatic on start)
```

## Data safety

- Your posts live **only** in the Postgres Docker volume, plus images in `./storage/media/`.
- ⚠️ `docker compose down -v` and `docker volume prune` **delete the database**. Plain `docker compose down` or `stop` is safe.
- Tests use their own database (`my_blog_test`) and wipe it on every run; they never touch your dev data.
- The deploy script in phase 4 will back up the database before every deploy.

## Troubleshooting

- **Disk full:** Rust build output is large and lives inside Docker's disk image. Free it with `docker compose exec app cargo clean` (the next build takes about 6 minutes) and `docker builder prune`. Docker hands the space back to macOS gradually; restarting Docker Desktop helps. If the disk fills completely, Docker can crash; reopen Docker Desktop.
- **Emails not arriving in Mailpit:** the queue worker runs inside the app (`--server-and-worker`). Check `docker compose logs app`.
- **"Scheduler(Empty)" on start:** someone switched the start command to `--all`. That needs at least one scheduled job; use `--server-and-worker`.
