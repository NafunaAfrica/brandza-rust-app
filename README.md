# BrandZa Communications

Landing site for **BrandZa Communications** — led by Nonkululeko Zandile Ndlovu
("Zaza, the African Queen"): master of ceremonies, corporate communications,
documentary production and cultural & wildlife advocacy.

A single self-contained Rust binary — Axum web server, an **embedded** SurrealDB
(no separate database service), and Maud server-rendered HTML with HTMX + Alpine
for modals and the booking form. Styled with Tailwind.

## Stack

| Layer     | Choice                                             |
| --------- | -------------------------------------------------- |
| Web       | [Axum](https://github.com/tokio-rs/axum) 0.8       |
| Templates | [Maud](https://maud.lambda.xyz) (type-checked HTML)|
| Interactivity | HTMX + Alpine.js (vendored, no CDN)            |
| Styling   | Tailwind CSS (standalone CLI, no Node)             |
| Database  | [SurrealDB](https://surrealdb.com) embedded (SurrealKV, in-process) |
| Agents    | [rig](https://github.com/0xPlaygrounds/rig) — planned |

## Project layout

```
src/
  main.rs      Axum router, handlers, form validation
  views.rs     Maud templates (layout, sections, modals, form)
  content.rs   Site copy + modal content (easy to move to a CMS later)
  db.rs        Embedded SurrealDB init + contact persistence
static/
  css/app.css  Tailwind output (generated)
  vendor/      htmx.min.js, alpine.min.js
  img/         logo + brand imagery
assets-src/    Tailwind input.css + source brand documents (not shipped)
```

## Local development

Requires Rust and the Tailwind standalone CLI (`tailwindcss.exe` is git-ignored —
download it from the [Tailwind releases](https://github.com/tailwindlabs/tailwindcss/releases)).

Build the stylesheet (re-run after changing classes; `--watch` for live rebuild):

```bash
./tailwindcss.exe -i assets-src/input.css -o static/css/app.css --minify
```

Run the server:

```bash
cargo run
```

Then open http://localhost:8080.

> **Note on memory:** SurrealDB's core crate is very large. `profile.dev` disables
> debug info and the build uses `-j 2` to avoid the linker running out of memory.
> If a local build still OOMs, lower parallelism further with `cargo build -j 1`.

## Configuration

| Env var         | Default            | Purpose                       |
| --------------- | ------------------ | ----------------------------- |
| `PORT`          | `8080`             | HTTP listen port              |
| `BRANDZA_DATA`  | `data/brandza.db`  | Embedded SurrealDB directory  |

## Docker

The image builds the CSS and the release binary itself, then ships a slim runtime:

```bash
docker build -t brandza .
docker run -p 8080:8080 -v brandza-data:/data brandza
```

## Deployment (precompiled on GitHub → Coolify)

The image is **built on GitHub, not on the server**. `.github/workflows/build.yml`
builds the Docker image on every push and pushes it to the GitHub Container
Registry (`ghcr.io/nafunaafrica/brandza-rust-app`) on `main`. Coolify then just
pulls that prebuilt image — the host never compiles Rust.

### Coolify steps

1. **Make the image reachable.** The image lives at
   `ghcr.io/nafunaafrica/brandza-rust-app`. Either make the GHCR *package* public
   (GitHub → repo → Packages → package → Settings → change visibility to Public),
   or add a GHCR registry credential in Coolify (username `NafunaAfrica`, a PAT
   with `read:packages`).
2. **Create the resource.** Coolify → *New Resource* → **Docker Compose** → connect
   this GitHub repo. Coolify reads [`docker-compose.yaml`](docker-compose.yaml).
3. **Set the domain.** Assign `https://brandza.africa` to the `brandza` service on
   port `8080` (Coolify → the resource → *Domains*). Point the `brandza.africa`
   DNS A record at the server first; Coolify then provisions Let's Encrypt TLS.
4. **Health check (optional).** Point Coolify's HTTP health check at `/health`.
5. **Deploy.** The persistent `brandza-data` volume keeps CTA submissions across
   redeploys. Pushing to `main` rebuilds the image; redeploy in Coolify to roll it out.

### Or run the image directly on any host

```bash
docker run -d -p 8080:8080 -v brandza-data:/data ghcr.io/nafunaafrica/brandza-rust-app:latest
```

## Roadmap

- [ ] Wire up **rig** agents (e.g. an enquiry assistant / content helper).
- [ ] Admin view over submitted enquiries stored in SurrealDB.
- [ ] Self-host display fonts for a fully offline, single-container build.
