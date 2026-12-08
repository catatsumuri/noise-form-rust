# NOISE / FORM (Laravel for Rust)

The top page of [noise-form](https://github.com/catatsumuri/noise-form) ported to
[Laravel for Rust](https://github.com/laravel/rust) 0.2, for performance testing `/`.

Only `/` is ported. There is no login, admin or article page, and the inquiry form
does not submit anywhere.

## Development

Only Docker is required. Open the folder in a dev container, or use Compose:

```sh
cp .env.example .env
docker compose up -d --build
docker compose exec app npm ci
docker compose exec app cargo run -- key:generate
docker compose exec app cargo run -- migrate
docker compose exec app cargo run -- db:seed
docker compose exec app npm run dev
```

Open <http://localhost:8000>. Inside a dev container, run the commands without the
`docker compose exec app` prefix.

Set `APP_PORT` or `VITE_PORT` to publish different host ports. Changing them also
requires matching `APP_URL` and the Vite `origin` in `vite.config.ts`.

Tests: `docker compose exec app cargo test`
